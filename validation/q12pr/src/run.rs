use crate::{atomic_write, number, root, sha, Result};
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

pub const GMSH: &str = "/workspace/fan-third-engine/opt/gmsh-4.15.2-Linux64/bin/gmsh";
pub const GETDP: &str = "/workspace/fan-third-engine/opt/getdp-3.5.0-Linux64/bin/getdp";
pub const MU: f64 = 1.8e-4;
pub const H: f64 = 0.1143;
pub const MU_LO: f64 = 1.598e-4;
pub const MU_HI: f64 = 2.155e-4;
const RHO: f64 = 4.465e-5;
const V: f64 = 12000.;
pub const LEVELS: [(&str, f64); 3] = [("f1", 1.), ("f0p5", 0.5), ("f0p25", 0.25)];
pub const INPUTS: [(&str, &str, f64, f64, f64); 4] = [
    ("mu", "mu_ion", MU, MU_LO, MU_HI),
    ("v", "V0", V, V * 0.95, V * 1.05),
    ("rho", "rho_a", RHO, RHO * 0.95, RHO * 1.05),
    ("h", "H", H, H - 0.001, H + 0.001),
];

pub fn runs() -> PathBuf {
    root().join("validation/runs")
}

pub fn lock(dir: &Path, shared: bool) -> Result<File> {
    let path = dir.join(".case.lock");
    let file = if shared {
        let file = File::open(path)?;
        file.try_lock_shared()?;
        file
    } else {
        fs::create_dir_all(dir)?;
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        file.try_lock()?;
        file
    };
    Ok(file)
}

fn command(
    dir: &Path,
    binary: &str,
    args: &[&str],
    params: &[(&str, f64)],
    log: &str,
) -> Result<()> {
    verify_tool(binary)?;
    let file = File::create(dir.join(log))?;
    let arguments = arguments(args, params);
    let mut process = Command::new("nice");
    process
        .args(["-n", "10", binary])
        .args(arguments)
        .current_dir(dir)
        .envs([
            ("OMP_NUM_THREADS", "3"),
            ("OPENBLAS_NUM_THREADS", "3"),
            ("MKL_NUM_THREADS", "3"),
        ])
        .stdout(file.try_clone()?)
        .stderr(file);
    if !process.status()?.success() {
        return Err(format!("solver failed, see {}", dir.join(log).display()).into());
    }
    Ok(())
}

fn arguments(args: &[&str], params: &[(&str, f64)]) -> Vec<String> {
    let mut arguments: Vec<_> = args.iter().map(|arg| arg.to_string()).collect();
    for (key, value) in params {
        arguments.extend(["-setnumber".into(), (*key).into(), value.to_string()]);
    }
    arguments
}

pub struct Solve {
    pub validation: bool,
    pub factor: f64,
    pub gap: f64,
    pub radius: f64,
    pub voltage: f64,
    pub rho: f64,
    pub mu: f64,
    pub steps: usize,
}

impl Default for Solve {
    fn default() -> Self {
        Self {
            validation: false,
            factor: 1.,
            gap: H,
            radius: 1.,
            voltage: V,
            rho: RHO,
            mu: MU,
            steps: 600,
        }
    }
}

fn q12() -> PathBuf {
    root().join("engines/getdp-e01/q12")
}

fn geo(setup: &Solve) -> PathBuf {
    if setup.validation {
        root().join("validation/vmb13/wirecyl.geo")
    } else {
        q12().join("freefan.geo")
    }
}

fn mesh_params(setup: &Solve) -> Vec<(&'static str, f64)> {
    let mut params = vec![("lc_factor", setup.factor)];
    if setup.validation {
        params.extend([("d", setup.gap), ("R_out", setup.radius)]);
    } else {
        params.push(("H", setup.gap));
    }
    params
}

fn mesh_args(geo: &str) -> [&str; 8] {
    ["-nt", "1", "-2", "-format", "msh2", geo, "-o", "case.msh"]
}

const LAPLACE: &[&str] = &[
    "case.pro",
    "-msh",
    "case.msh",
    "-solve",
    "Laplace",
    "-pos",
    "LaplaceMap",
];
const UNIPOLAR: &[&str] = &[
    "case.pro", "-msh", "case.msh", "-solve", "Unipolar", "-pos", "Map", "Force",
];

fn solver_params(setup: &Solve) -> Vec<(&'static str, f64)> {
    let gap_key = if setup.validation { "d" } else { "H" };
    let mut params = vec![
        ("lc_factor", setup.factor),
        (gap_key, setup.gap),
        ("V0", setup.voltage),
        ("rho_a", setup.rho),
        ("mu_ion", setup.mu),
    ];
    if setup.validation {
        params.push(("R_out", setup.radius));
    }
    params
}

fn mesh(dir: &Path, setup: &Solve) -> Result<usize> {
    command(
        dir,
        GMSH,
        &mesh_args("case.geo"),
        &mesh_params(setup),
        "gmsh.log",
    )?;
    let mesh = fs::read_to_string(dir.join("case.msh"))?;
    Ok(mesh
        .split_once("$Nodes\n")
        .ok_or("no nodes in mesh")?
        .1
        .lines()
        .next()
        .ok_or("missing node count")?
        .parse()?)
}

fn decks(validation: bool) -> Result<[(&'static str, String); 3]> {
    let source = if validation {
        root().join("validation/vmb13/wirecyl.pro")
    } else {
        q12().join("freefan.pro")
    };
    let input = fs::read_to_string(source)?;
    let input = input
        .replace("../../engines/getdp-e01/q12/force.pro", "force.pro")
        .replace("../../engines/getdp-e01/unipolar.pro", "unipolar.pro")
        .replace("../unipolar.pro", "unipolar.pro");
    Ok([
        ("case.pro", input),
        (
            "unipolar.pro",
            fs::read_to_string(q12().join("../unipolar.pro"))?,
        ),
        ("force.pro", fs::read_to_string(q12().join("force.pro"))?),
    ])
}

fn stage(dir: &Path, validation: bool) -> Result<()> {
    for (name, input) in decks(validation)? {
        fs::write(dir.join(name), input)?;
    }
    Ok(())
}

fn table(path: &Path, width: usize) -> Result<Vec<Vec<f64>>> {
    fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|row| {
            let cells = row
                .split_whitespace()
                .map(str::parse)
                .collect::<std::result::Result<Vec<f64>, _>>()?;
            if cells.len() != width + 1 || cells.iter().any(|x| !x.is_finite()) {
                return Err(format!("invalid GetDP table {}", path.display()).into());
            }
            Ok(cells[1..].to_vec())
        })
        .collect()
}
fn final_row(dir: &Path, name: &str, width: usize) -> Result<Vec<f64>> {
    let rows = table(&dir.join(name), width)?;
    if rows.len() != 1 {
        return Err(format!("expected one row in {name}").into());
    }
    Ok(rows.into_iter().next().unwrap())
}

fn settle(dir: &Path, name: &str, steps: usize) -> Result<f64> {
    let rows = table(&dir.join(name), 1)?;
    if rows.len() != steps {
        return Err(format!(
            "expected {steps} observations in {name}, got {}",
            rows.len()
        )
        .into());
    }
    let tail = &rows[steps - steps / 10 - 1..];
    let (lo, hi) = tail
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), r| {
            (l.min(r[0]), h.max(r[0]))
        });
    let last = tail.last().unwrap()[0].abs();
    if last == 0. {
        return Err(format!("zero final value in {name}").into());
    }
    Ok((hi - lo) / last)
}

#[derive(Clone, Copy)]
pub struct Sample {
    pub fx: f64,
    pub fy: f64,
    pub current: f64,
    pub settle_i: f64,
    pub settle_q: f64,
}
impl Sample {
    pub fn settled(self) -> bool {
        self.settle_i <= 0.005 && self.settle_q <= 0.005
    }
    pub fn statistic(self) -> f64 {
        self.fy / self.current
    }
}

// Frozen SHA-256 pins from validation/VERSIONS.md.
const TOOLS: [(&str, &str); 2] = [
    (
        GMSH,
        "9dccade5dd1374b28c18af9085d7ce63216cf7ac39d3cefbc0adbfabafba2c7f",
    ),
    (
        GETDP,
        "a357510b6dc45786a96deddac4f93b7c147f95cf2a6809d6a01dd5c154c42fcd",
    ),
];

pub fn verify_tool(binary: &str) -> Result<String> {
    let (_, pin) = TOOLS
        .iter()
        .find(|(path, _)| *path == binary)
        .ok_or("unpinned solver")?;
    let actual = sha(binary.as_ref())?;
    if actual != *pin {
        return Err(format!("solver SHA-256 differs from frozen pin: {binary}").into());
    }
    Ok(actual)
}

const MANIFEST: &str = include_str!("../../ACCEPTED-ARTIFACTS.md");
const OUTPUTS: &[&str] = &["F_vol.dat", "I_vol.dat", "monitor_I.dat", "monitor_Q.dat"];
const STAGED: &[&str] = &["case.pro", "unipolar.pro", "force.pro"];
const SOLVE_INPUTS: &[&str] = &[
    "case.msh",
    "v_init.pos",
    "gmsh.log",
    "laplace.log",
    "getdp.log",
];

fn accepted_hash(key: &str) -> Option<&'static str> {
    MANIFEST
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .find_map(|line| {
            let (name, hash) = line.split_once("` | `")?;
            let (hash, _) = hash.split_once("` |")?;
            (name == key).then_some(hash)
        })
}

fn verify_manifest(dir: &Path, names: &[&str], required: bool) -> Result<()> {
    let path = dir.canonicalize()?;
    let repo = root();
    let relative = path.strip_prefix(&repo)?;
    for name in names {
        let key = relative.join(name);
        let expected = accepted_hash(key.to_str().ok_or("invalid artifact path")?);
        let file = dir.join(name);
        match expected {
            Some(expected) if sha(&file)? != expected => {
                return Err(format!("accepted artifact hash mismatch: {}", key.display()).into());
            }
            None if required => {
                return Err(format!(
                    "artifact is absent from acceptance manifest: {}",
                    key.display()
                )
                .into());
            }
            None if !file.is_file() => {
                return Err(format!("missing legacy artifact: {}", key.display()).into());
            }
            _ => (),
        }
    }
    Ok(())
}

fn fingerprints(dir: &Path, setup: &Solve, staged_geo: bool) -> Result<String> {
    let source = geo(setup);
    let geometry = if staged_geo {
        dir.join("case.geo")
    } else {
        source.clone()
    };
    let geometry_hash = sha(&geometry)?;
    if staged_geo && geometry_hash != sha(&source)? {
        return Err("staged geometry differs from expected deck".into());
    }
    let mut hashes = vec![geometry_hash];
    for (name, expected) in decks(setup.validation)? {
        let path = dir.join(name);
        if fs::read_to_string(&path)? != expected {
            return Err(format!("staged deck differs: {}", path.display()).into());
        }
        hashes.push(sha(&path)?);
    }
    for (binary, _) in TOOLS {
        hashes.push(verify_tool(binary)?);
    }
    Ok(hashes.join(":"))
}

fn artifact_fingerprint(dir: &Path) -> Result<String> {
    Ok(SOLVE_INPUTS
        .iter()
        .chain(OUTPUTS)
        .map(|name| sha(&dir.join(name)))
        .collect::<Result<Vec<_>>>()?
        .join(":"))
}

fn marker_string<'a>(marker: &'a str, key: &str) -> Result<Option<&'a str>> {
    marker
        .split_once(&format!("\"{key}\""))
        .map(|(_, tail)| {
            tail.split_once(':')
                .and_then(|(_, value)| value.trim_start().strip_prefix('"'))
                .and_then(|value| value.split_once('"'))
                .map(|(value, _)| value)
                .ok_or_else(|| format!("invalid marker field {key}").into())
        })
        .transpose()
}

fn check_log(
    dir: &Path,
    log: &str,
    binary: &str,
    args: &[&str],
    params: &[(&str, f64)],
    tool: &str,
) -> Result<()> {
    let log = dir.join(log);
    let content = fs::read_to_string(&log)?;
    let expected = format!(
        "Info    : Running '{binary} {}' [{tool},",
        arguments(args, params).join(" ")
    );
    if !content
        .lines()
        .next()
        .is_some_and(|line| line.starts_with(&expected))
        || !content
            .lines()
            .last()
            .is_some_and(|line| line.starts_with("Info    : Stopped"))
    {
        return Err(format!(
            "unexpected solver command or incomplete log: {}",
            log.display()
        )
        .into());
    }
    Ok(())
}

pub fn read(dir: &Path, setup: &Solve) -> Result<Sample> {
    let marker = fs::read_to_string(dir.join("run_complete"))?;
    let checked = (|| -> Result<Sample> {
        for (key, expected) in [
            ("rho_w", setup.rho),
            ("d", setup.gap),
            ("R", setup.radius),
            ("V", setup.voltage),
            ("mu", setup.mu),
            ("factor", setup.factor),
        ] {
            require_number(&marker, key, expected)?;
        }
        let recorded = number(&marker, "steps")?;
        let steps = if recorded == setup.steps as f64 {
            setup.steps
        } else if setup.steps == 600 && recorded == 1200. {
            1200
        } else {
            return Err("unexpected step count".into());
        };
        let recorded_deck = marker_string(&marker, "fingerprints")?;
        let artifacts = marker_string(&marker, "artifact_fingerprints")?;
        let hashes = fingerprints(dir, setup, artifacts.is_some())?;
        if recorded_deck.is_some_and(|value| value != hashes) {
            return Err("deck or tool fingerprint mismatch".into());
        }
        if let Some(artifacts) = artifacts {
            if recorded_deck.is_none() || artifact_fingerprint(dir)? != artifacts {
                return Err("solve artifact fingerprint mismatch".into());
            }
        } else {
            let campaign = if setup.validation { "vmb13" } else { "uq" };
            if accepted_hash(campaign) != Some(hashes.as_str()) {
                return Err("legacy campaign deck fingerprint mismatch".into());
            }
            check_legacy_logs(dir, setup, steps)?;
            // Markerless results require a complete audit. Round-one markers
            // carry the historical deck/tool hashes and may finish after the audit.
            for names in [STAGED, SOLVE_INPUTS, OUTPUTS, &["run_complete"]] {
                verify_manifest(dir, names, recorded_deck.is_none())?;
            }
        }
        read_sample(dir, steps)
    })();
    checked.map_err(|e| format!("{}: {e}", dir.display()).into())
}

fn check_legacy_logs(dir: &Path, setup: &Solve, steps: usize) -> Result<()> {
    let geometry = geo(setup);
    check_log(
        dir,
        "gmsh.log",
        GMSH,
        &mesh_args(geometry.to_str().ok_or("invalid deck path")?),
        &mesh_params(setup),
        "Gmsh 4.15.2",
    )?;
    let mut params = solver_params(setup);
    check_log(dir, "laplace.log", GETDP, LAPLACE, &params, "GetDP 3.5.0")?;
    params.extend([("use_v_init", 1.), ("n_steps", steps as f64)]);
    check_log(dir, "getdp.log", GETDP, UNIPOLAR, &params, "GetDP 3.5.0")
}

fn require_number(text: &str, key: &str, expected: f64) -> Result<()> {
    let actual = number(text, key)?;
    if actual != expected {
        return Err(format!("{key}: expected {expected}, found {actual}").into());
    }
    Ok(())
}

fn read_sample(dir: &Path, steps: usize) -> Result<Sample> {
    let force = final_row(dir, "F_vol.dat", 3)?;
    let current = final_row(dir, "I_vol.dat", 1)?[0];
    Ok(Sample {
        fx: force[0],
        fy: force[1],
        current,
        settle_i: settle(dir, "monitor_I.dat", steps)?,
        settle_q: settle(dir, "monitor_Q.dat", steps)?,
    })
}

fn complete(
    dir: &Path,
    setup: &Solve,
    steps: usize,
    nodes: usize,
    wall: f64,
    hashes: &str,
    artifacts: &str,
) -> Result<()> {
    let Solve {
        rho,
        gap,
        radius,
        voltage,
        mu,
        factor,
        ..
    } = setup;
    atomic_write(&dir.join("run_complete"), &format!(
        "{{\"steps\": {steps}, \"nodes\": {nodes}, \"wall_s\": {wall}, \"rho_w\": {rho}, \"d\": {gap}, \"R\": {radius}, \"V\": {voltage}, \"mu\": {mu}, \"factor\": {factor}, \"fingerprints\": \"{hashes}\", \"artifact_fingerprints\": \"{artifacts}\"}}\n"
    ))
}

fn clear(dir: &Path, names: &[&str]) -> Result<()> {
    for name in names {
        match fs::remove_file(dir.join(name)) {
            Ok(()) => (),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

fn solve(dir: &Path, setup: &Solve) -> Result<Sample> {
    fs::create_dir_all(dir)?;
    clear(dir, &["run_complete", "case.msh", "v_init.pos", "case.res"])?;
    let start = Instant::now();
    stage(dir, setup.validation)?;
    fs::copy(geo(setup), dir.join("case.geo"))?;
    let hashes = fingerprints(dir, setup, true)?;
    let nodes = mesh(dir, setup)?;
    let mut params = solver_params(setup);
    command(dir, GETDP, LAPLACE, &params, "laplace.log")?;
    if fs::metadata(dir.join("v_init.pos"))?.len() == 0 {
        return Err("empty Laplace field".into());
    }
    params.push(("use_v_init", 1.));
    let mut steps = setup.steps;
    loop {
        clear(
            dir,
            &[
                "monitor_I.dat",
                "monitor_Q.dat",
                "F_vol.dat",
                "I_vol.dat",
                "case.res",
            ],
        )?;
        params.push(("n_steps", steps as f64));
        command(dir, GETDP, UNIPOLAR, &params, "getdp.log")?;
        params.pop();
        let sample = read_sample(dir, steps)?;
        if setup.steps == 600 && steps == 600 && !sample.settled() {
            fs::rename(dir.join("getdp.log"), dir.join("getdp_600.log"))?;
            steps *= 2;
            continue;
        }
        let wall = start.elapsed().as_secs_f64();
        if fingerprints(dir, setup, true)? != hashes {
            return Err("deck or tools changed during solve".into());
        }
        complete(
            dir,
            setup,
            steps,
            nodes,
            wall,
            &hashes,
            &artifact_fingerprint(dir)?,
        )?;
        println!("{}: {nodes} nodes, {steps} steps, {wall:.1}s, F=({:.8e},{:.8e}), I={:.8e}, settle I/Q={:.3e}/{:.3e}",
                 dir.display(),sample.fx,sample.fy,sample.current,sample.settle_i,sample.settle_q);
        return Ok(sample);
    }
}

pub fn measured(d: u32) -> Result<(f64, f64, f64)> {
    let json = fs::read_to_string(root().join("validation/data/vmb13_measured.json"))?;
    let (_, tail) = json
        .split_once(&format!("\"d{d}\""))
        .ok_or("missing measured gap")?;
    let (entry, _) = tail.split_once('}').ok_or("unterminated measured gap")?;
    Ok((
        number(entry, "D")?,
        number(entry, "u_D")?,
        number(entry, "V")?,
    ))
}

fn resume(dir: &Path, setup: &Solve) -> Result<Sample> {
    if dir.join("run_complete").try_exists()? {
        read(dir, setup)
    } else {
        solve(dir, setup)
    }
}

pub fn validation_setup(d: u32, voltage: f64) -> Solve {
    Solve {
        validation: true,
        gap: d as f64 / 100.,
        voltage,
        ..Solve::default()
    }
}

fn trial_residual(sample: Sample, target: f64) -> Option<f64> {
    sample.settled().then_some(sample.current - target)
}

pub fn calibrate(
    case: &Path,
    setup: &mut Solve,
    target: f64,
    execute: bool,
) -> Result<Option<usize>> {
    let calibration = case.join("rho_w.json");
    let cached = match fs::read_to_string(&calibration) {
        Ok(text) => {
            require_number(&text, "I_target", target)?;
            if text.contains("\"V\"") {
                require_number(&text, "V", setup.voltage)?;
            }
            Some(text)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let mut previous: Option<(f64, f64)> = None;
    for trial in 1..=4 {
        let dir = case.join(format!("secant/{trial}"));
        // Replay the complete chain from the prescribed initial charge.
        let sample = if execute && cached.is_none() {
            resume(&dir, setup)?
        } else {
            read(&dir, setup)?
        };
        let residual = trial_residual(sample, target);
        let met = residual.is_some_and(|r| (r / target).abs() <= 0.10);
        if met || residual.is_none() || trial == 4 {
            let reason = if met {
                "accepted"
            } else if residual.is_none() {
                "unsettled trial"
            } else {
                "current outside tolerance"
            };
            if let Some(text) = &cached {
                // An old calibration may have consumed this unsettled trial.
                // Record the earliest disqualifying trial instead.
                if residual.is_some() || text.contains("\"V\"") {
                    for (key, expected) in [
                        ("rho_w", setup.rho),
                        ("target_met", u8::from(met) as f64),
                        ("I_achieved", sample.current),
                        ("evaluations", trial as f64),
                    ] {
                        require_number(text, key, expected)?;
                    }
                }
            }
            if execute {
                let status = if met { "ACCEPTED" } else { "INCONCLUSIVE" };
                atomic_write(&calibration, &format!(
                    "{{\"rho_w\": {}, \"V\": {}, \"target_met\": {}, \"I_target\": {target}, \"I_achieved\": {}, \"evaluations\": {trial}, \"status\": \"{status}\", \"reason\": \"{reason}\"}}\n",
                    setup.rho, setup.voltage, u8::from(met), sample.current
                ))?;
            }
            return Ok(met.then_some(trial));
        }
        let residual = residual.unwrap();
        let next = match previous {
            None => setup.rho * (target / sample.current).clamp(0.2, 5.),
            Some((old_rho, old_residual)) => {
                setup.rho - residual * (setup.rho - old_rho) / (residual - old_residual)
            }
        };
        if !next.is_finite() || next <= 0. {
            return Err("secant produced an invalid emitter charge".into());
        }
        previous = Some((setup.rho, residual));
        setup.rho = next;
    }
    unreachable!()
}

pub fn vmb13(args: &[String]) -> Result<()> {
    let (mut d, mut mesh, mut radius) = (None, None, 1.);
    let mut pairs = args.chunks_exact(2);
    for pair in &mut pairs {
        match pair[0].as_str() {
            "--d" => d = Some(pair[1].parse::<u32>()?),
            "--mesh" => mesh = Some(pair[1].as_str()),
            "--R" => radius = pair[1].parse::<f64>()?,
            _ => return Err(format!("unknown option {}", pair[0]).into()),
        }
    }
    if !pairs.remainder().is_empty() {
        return Err("option missing argument".into());
    }
    let d = d
        .filter(|d| [9, 15].contains(d))
        .ok_or("--d must be 9 or 15")?;
    if !radius.is_finite() || radius <= d as f64 / 100. + 0.00635 {
        return Err("outer circle must enclose tube".into());
    }
    if let Some(name) = mesh {
        if !LEVELS.iter().any(|l| l.0 == name) {
            return Err("unknown mesh level".into());
        }
    }
    let (d_measured, _, voltage) = measured(d)?;
    let case = runs().join(format!("vmb13/d{d}"));
    let _lock = lock(&case, false)?;
    let mut setup = validation_setup(d, voltage);
    let target = 0.010 / d_measured / 0.40;
    let Some(trial) = calibrate(&case, &mut setup, target, true)? else {
        eprintln!("d={d}: calibration inconclusive, see rho_w.json");
        return Ok(());
    };
    setup.radius = radius;
    let base = if radius == 1. {
        case.clone()
    } else {
        case.join(format!("R{radius}"))
    };
    for (name, factor) in LEVELS {
        if mesh.is_some_and(|m| m != name) {
            continue;
        }
        let dir = base.join(name);
        setup.factor = factor;
        // Reuse the accepted coarse solve at the same geometry.
        if name == "f1" && radius == 1. {
            match fs::symlink_metadata(&dir) {
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    std::os::unix::fs::symlink(format!("secant/{trial}"), &dir)?;
                }
                result => {
                    result?;
                }
            }
            read(&dir, &setup)?;
        } else {
            resume(&dir, &setup)?;
        }
    }
    // Section A specifies a voltage uncertainty without a response coefficient.
    // Use symmetric medium-grid voltage perturbations with calibrated charge held fixed.
    if radius == 1. && mesh.is_none() {
        setup.factor = 0.5;
        for (tag, scale) in [("v_lo", 0.97), ("v_hi", 1.03)] {
            let dir = case.join(tag);
            setup.voltage = voltage * scale;
            resume(&dir, &setup)?;
        }
    }
    Ok(())
}

pub fn uq_setup(key: &str, value: f64) -> Solve {
    let mut setup = Solve::default();
    match key {
        "mu_ion" => setup.mu = value,
        "V0" => setup.voltage = value,
        "rho_a" => setup.rho = value,
        "H" => setup.gap = value,
        _ => unreachable!(),
    }
    setup
}

pub fn uq() -> Result<()> {
    let base = runs().join("uq");
    let _lock = lock(&base, false)?;
    resume(&base.join("baseline"), &Solve::default())?;
    for (name, key, _, lo, hi) in INPUTS {
        for (suffix, value) in [("lo", lo), ("hi", hi)] {
            resume(
                &base.join(format!("{name}_{suffix}")),
                &uq_setup(key, value),
            )?;
        }
    }
    Ok(())
}

pub fn q12_snapshot() -> Result<[Sample; 3]> {
    for (binary, _) in TOOLS {
        verify_tool(binary)?;
    }
    let base = q12().join("results/run-r1");
    let _snapshot = File::open(base.join(".snapshot.lock"))?;
    _snapshot.try_lock_shared()?;
    let paths = LEVELS.map(|(tag, _)| base.join(format!("ff_{tag}")));
    let mut mesh_locks = Vec::new();
    for dir in &paths {
        let file = File::open(dir.join(".run.lock"))?;
        file.try_lock_shared()?;
        mesh_locks.push(file);
    }
    let mut samples = Vec::new();
    for dir in paths {
        for names in [STAGED, SOLVE_INPUTS, OUTPUTS, &["run_complete"]] {
            verify_manifest(&dir, names, true)?;
        }
        let runtime: f64 = fs::read_to_string(dir.join("run_complete"))?
            .trim()
            .parse()?;
        if !runtime.is_finite() || runtime < 0. {
            return Err("invalid Q-12 run completion marker".into());
        }
        let sample = read_sample(&dir, 600)?;
        if !sample.settled() || sample.fy <= 0. || sample.current <= 0. {
            return Err(format!("invalid or unsettled Q-12 mesh {}", dir.display()).into());
        }
        samples.push(sample);
    }
    Ok(samples.try_into().ok().unwrap())
}

pub fn smoke() -> Result<()> {
    let base = runs().join("smoke");
    let _lock = lock(&base, false)?;
    solve(
        &base.join("vmb13_d9"),
        &Solve {
            validation: true,
            gap: 0.09,
            voltage: measured(9)?.2,
            steps: 20,
            ..Solve::default()
        },
    )?;
    solve(
        &base.join("freefan"),
        &Solve {
            steps: 20,
            ..Solve::default()
        },
    )?;
    Ok(())
}

pub fn estimate() -> Result<()> {
    let base = runs().join("smoke/estimate");
    let _lock = lock(&base, false)?;
    let q12_nodes = [6318., 23510., 90562.];
    let q12_seconds = [212., 1082., 6776.];
    for d in [0.09, 0.15] {
        for (index, (level, factor)) in LEVELS.into_iter().enumerate() {
            let dir = base.join(format!("d{d}_{level}"));
            fs::create_dir_all(&dir)?;
            let setup = Solve {
                validation: true,
                gap: d,
                factor,
                ..Solve::default()
            };
            fs::copy(geo(&setup), dir.join("case.geo"))?;
            let nodes = mesh(&dir, &setup)?;
            let estimate = q12_seconds[index] * (nodes as f64 / q12_nodes[index]).powf(1.3);
            println!(
                "d={d} {level}: {nodes} nodes, ~{estimate:.0}s per 600-step solve (Q-12 scaling)"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_log_checks_the_recorded_solver_setup() -> Result<()> {
        crate::with_test_dir(|dir| {
            let mut setup = validation_setup(9, 23238.);
            let geometry = geo(&setup);
            let mesh = mesh_args(geometry.to_str().unwrap());
            let mut solver = solver_params(&setup);
            for (name, tool, version, args, params) in [
                (
                    "gmsh.log",
                    GMSH,
                    "Gmsh 4.15.2",
                    mesh.as_slice(),
                    mesh_params(&setup),
                ),
                ("laplace.log", GETDP, "GetDP 3.5.0", LAPLACE, solver.clone()),
                ("getdp.log", GETDP, "GetDP 3.5.0", UNIPOLAR, {
                    solver.extend([("use_v_init", 1.), ("n_steps", 600.)]);
                    solver
                }),
            ] {
                fs::write(
                    dir.join(name),
                    format!(
                        "Info    : Running '{tool} {}' [{version}, 1 node]\nInfo    : Stopped\n",
                        arguments(args, &params).join(" ")
                    ),
                )?;
            }
            check_legacy_logs(dir, &setup, 600)?;
            setup.rho *= 1.01;
            assert!(check_legacy_logs(dir, &setup, 600).is_err());
            Ok(())
        })
    }

    #[test]
    fn unsettled_secant_trial_cannot_set_charge_or_validate_cached_calibration() -> Result<()> {
        crate::with_test_dir(|case| {
            let mut setup = validation_setup(9, 23238.);
            let trial = case.join("secant/1");
            fs::create_dir_all(&trial)?;
            stage(&trial, true)?;
            fs::write(trial.join("F_vol.dat"), "0 0 1 0\n")?;
            fs::write(trial.join("I_vol.dat"), "0 1\n")?;
            fs::write(trial.join("monitor_Q.dat"), "0 1\n".repeat(1200))?;
            fs::write(trial.join("monitor_I.dat"), "0 1\n0 2\n".repeat(600))?;
            fs::copy(geo(&setup), trial.join("case.geo"))?;
            for name in SOLVE_INPUTS {
                fs::write(trial.join(name), "synthetic solve input")?;
            }
            complete(
                &trial,
                &setup,
                1200,
                3,
                0.,
                &fingerprints(&trial, &setup, true)?,
                &artifact_fingerprint(&trial)?,
            )?;
            // Old runners could accept the first trial solely on its current.
            fs::write(case.join("rho_w.json"), format!(
                "{{\"rho_w\": {}, \"target_met\": 1, \"I_target\": 1, \"I_achieved\": 1, \"evaluations\": 1}}",
                setup.rho
            ))?;
            assert!(calibrate(case, &mut setup, 1., false)?.is_none());
            assert!(calibrate(case, &mut setup, 1., true)?.is_none());
            assert!(fs::read_to_string(case.join("rho_w.json"))?.contains("unsettled trial"));
            assert_eq!(setup.rho, RHO);
            assert!(!case.join("secant/2").exists());
            setup.voltage += 1.;
            assert!(calibrate(case, &mut setup, 1., false).is_err());
            assert!(read(&trial, &setup).is_err());
            setup.voltage -= 1.;
            fs::write(trial.join("F_vol.dat"), "0 0 2 0\n")?;
            assert!(read(&trial, &setup)
                .err()
                .unwrap()
                .to_string()
                .contains("solve artifact fingerprint mismatch"));
            Ok(())
        })
    }

    #[test]
    fn getdp_force_matches_direct_triangle_quadrature() -> Result<()> {
        crate::with_test_dir(triangle_fixture)
    }

    fn triangle_fixture(dir: &Path) -> Result<()> {
        // One triangle, with a slanted grounded side and a charged emitter
        // vertex. Its linear charge and constant field give an exact check.
        stage(dir, false)?;
        fs::write(
            dir.join("case.msh"),
            r"$MeshFormat
2.2 0 8
$EndMeshFormat
$Nodes
3
1 0 0 0
2 0.1 0 0
3 0 0.1 0
$EndNodes
$Elements
3
1 15 2 1 1 1
2 1 2 2 2 2 3
3 2 2 6 6 1 2 3
$EndElements
",
        )?;
        let params = [("n_steps", 2.)];
        command(
            dir,
            GETDP,
            &[
                "case.pro", "-msh", "case.msh", "-solve", "Unipolar", "-pos", "Force",
            ],
            &params,
            "getdp.log",
        )?;
        let triangle = |name: &str, width: usize| -> Result<Vec<f64>> {
            let text = fs::read_to_string(dir.join(name))?;
            let row = text
                .split_whitespace()
                .map(str::parse)
                .collect::<std::result::Result<Vec<f64>, _>>()?;
            assert_eq!(row.len(), 14 + 3 * width);
            assert_eq!(&row[..2], &[2., 3.]);
            Ok(row)
        };
        let field = triangle("force_field.dat", 3)?;
        let charge = triangle("force_charge.dat", 1)?;
        let xy = |a: usize| [field[2 + 3 * a], field[3 + 3 * a]];
        let ([x0, y0], [x1, y1], [x2, y2]) = (xy(0), xy(1), xy(2));
        let area = 0.5 * ((x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)).abs();
        let mean_charge = charge[14..].iter().sum::<f64>() / 3.;
        let exported = final_row(dir, "F_vol.dat", 3)?;
        assert!(exported[0].abs() > 1e-7 && exported[1].abs() > 1e-7);
        for axis in 0..3 {
            let direct = area * mean_charge * field[14 + axis];
            assert!(
                (direct - exported[axis]).abs() <= 1e-10 * exported[axis].abs() + 1e-16,
                "axis {axis}: {direct} vs {}",
                exported[axis]
            );
        }
        Ok(())
    }
}
