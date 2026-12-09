use crate::{number, root, Result};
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
    fs::create_dir_all(dir)?;
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(".case.lock"))?;
    if shared {
        file.try_lock_shared()?;
    } else {
        file.try_lock()?;
    }
    Ok(file)
}

fn command(
    dir: &Path,
    binary: &str,
    args: &[&str],
    params: &[(&str, f64)],
    log: &str,
) -> Result<()> {
    let file = File::create(dir.join(log))?;
    let mut process = Command::new("nice");
    process
        .args(["-n", "10", binary])
        .args(args)
        .current_dir(dir)
        .envs([
            ("OMP_NUM_THREADS", "3"),
            ("OPENBLAS_NUM_THREADS", "3"),
            ("MKL_NUM_THREADS", "3"),
        ])
        .stdout(file.try_clone()?)
        .stderr(file);
    for (key, value) in params {
        process.args(["-setnumber", key, &value.to_string()]);
    }
    if !process.status()?.success() {
        return Err(format!("solver failed, see {}", dir.join(log).display()).into());
    }
    Ok(())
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

fn mesh(dir: &Path, setup: &Solve) -> Result<usize> {
    let (geo, params) = if setup.validation {
        (
            root().join("validation/vmb13/wirecyl.geo"),
            vec![
                ("lc_factor", setup.factor),
                ("d", setup.gap),
                ("R_out", setup.radius),
            ],
        )
    } else {
        (
            q12().join("freefan.geo"),
            vec![("lc_factor", setup.factor), ("H", setup.gap)],
        )
    };
    command(
        dir,
        GMSH,
        &[
            "-nt",
            "1",
            "-2",
            "-format",
            "msh2",
            geo.to_str().ok_or("invalid deck path")?,
            "-o",
            "case.msh",
        ],
        &params,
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

fn stage(dir: &Path, validation: bool) -> Result<()> {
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
    fs::write(dir.join("case.pro"), input)?;
    fs::copy(q12().join("../unipolar.pro"), dir.join("unipolar.pro"))?;
    fs::copy(q12().join("force.pro"), dir.join("force.pro"))?;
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

pub fn read(dir: &Path) -> Result<Sample> {
    let marker = fs::read_to_string(dir.join("run_complete"))?;
    let steps = number(&marker, "steps")? as usize;
    read_sample(dir, steps)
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

fn complete(dir: &Path, setup: &Solve, steps: usize, nodes: usize, wall: f64) -> Result<()> {
    let path = dir.join("run_complete");
    let tmp = path.with_extension("tmp");
    let (rho, gap, radius, voltage, mu, factor) = (
        setup.rho,
        setup.gap,
        setup.radius,
        setup.voltage,
        setup.mu,
        setup.factor,
    );
    fs::write(&tmp,format!("{{\"steps\": {steps}, \"nodes\": {nodes}, \"wall_s\": {wall}, \"rho_w\": {rho}, \"d\": {gap}, \"R\": {radius}, \"V\": {voltage}, \"mu\": {mu}, \"factor\": {factor}}}\n"))?;
    fs::rename(tmp, path)?;
    Ok(())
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
    clear(dir, &["run_complete", "v_init.pos", "case.res"])?;
    let start = Instant::now();
    stage(dir, setup.validation)?;
    let nodes = mesh(dir, setup)?;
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
    command(
        dir,
        GETDP,
        &[
            "case.pro",
            "-msh",
            "case.msh",
            "-solve",
            "Laplace",
            "-pos",
            "LaplaceMap",
        ],
        &params,
        "laplace.log",
    )?;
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
        command(
            dir,
            GETDP,
            &[
                "case.pro", "-msh", "case.msh", "-solve", "Unipolar", "-pos", "Map", "Force",
            ],
            &params,
            "getdp.log",
        )?;
        params.pop();
        let sample = read_sample(dir, steps)?;
        if setup.steps == 600 && steps == 600 && !sample.settled() {
            fs::rename(dir.join("getdp.log"), dir.join("getdp_600.log"))?;
            steps *= 2;
            continue;
        }
        let wall = start.elapsed().as_secs_f64();
        complete(dir, setup, steps, nodes, wall)?;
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

fn tune(case: &Path, setup: &mut Solve, target: f64) -> Result<bool> {
    let calibration = case.join("rho_w.json");
    if calibration.exists() {
        let text = fs::read_to_string(calibration)?;
        setup.rho = number(&text, "rho_w")?;
        return Ok(number(&text, "target_met")? == 1.);
    }
    let mut previous: Option<(f64, f64)> = None;
    for trial in 1..=4 {
        let dir = case.join(format!("secant/{trial}"));
        let sample = if dir.join("run_complete").exists() {
            read(&dir)?
        } else {
            solve(&dir, setup)?
        };
        let residual = sample.current - target;
        let met = (residual / target).abs() <= 0.10;
        if met || trial == 4 {
            let tmp = calibration.with_extension("tmp");
            fs::write(&tmp,format!("{{\"rho_w\": {}, \"target_met\": {}, \"I_target\": {target}, \"I_achieved\": {}, \"evaluations\": {trial}}}\n",setup.rho,u8::from(met),sample.current))?;
            fs::rename(tmp, &calibration)?;
            return Ok(met);
        }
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
    let mut setup = Solve {
        validation: true,
        gap: d as f64 / 100.,
        voltage,
        ..Solve::default()
    };
    let target = 0.010 / d_measured / 0.40;
    if !tune(&case, &mut setup, target)? {
        eprintln!("d={d}: emitter current missed tolerance after four evaluations");
        return Ok(());
    }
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
        if dir.join("run_complete").exists() {
            continue;
        }
        setup.factor = factor;
        // Reuse the accepted coarse solve at the same geometry.
        if name == "f1" && radius == 1. {
            let config = fs::read_to_string(case.join("rho_w.json"))?;
            let trial = number(&config, "evaluations")? as usize;
            let source = case.join(format!("secant/{trial}"));
            if !dir.exists() {
                std::os::unix::fs::symlink(format!("secant/{trial}"), &dir)?;
                read(&source)?;
                continue;
            }
        }
        solve(&dir, &setup)?;
    }
    // Section A specifies a voltage uncertainty without a response coefficient.
    // Use symmetric medium-grid voltage perturbations with calibrated charge held fixed.
    if radius == 1. && mesh.is_none() {
        setup.factor = 0.5;
        for (tag, scale) in [("v_lo", 0.97), ("v_hi", 1.03)] {
            let dir = case.join(tag);
            if dir.join("run_complete").exists() {
                continue;
            }
            setup.voltage = voltage * scale;
            solve(&dir, &setup)?;
        }
    }
    Ok(())
}

pub fn uq() -> Result<()> {
    let base = runs().join("uq");
    let _lock = lock(&base, false)?;
    let baseline = base.join("baseline");
    if !baseline.join("run_complete").exists() {
        solve(&baseline, &Solve::default())?;
    }
    for (name, key, _, lo, hi) in INPUTS {
        for (suffix, value) in [("lo", lo), ("hi", hi)] {
            let dir = base.join(format!("{name}_{suffix}"));
            if dir.join("run_complete").exists() {
                continue;
            }
            let mut setup = Solve::default();
            match key {
                "mu_ion" => setup.mu = value,
                "V0" => setup.voltage = value,
                "rho_a" => setup.rho = value,
                "H" => setup.gap = value,
                _ => unreachable!(),
            }
            solve(&dir, &setup)?;
        }
    }
    Ok(())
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
            let nodes = mesh(
                &dir,
                &Solve {
                    validation: true,
                    gap: d,
                    factor,
                    ..Solve::default()
                },
            )?;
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
    fn getdp_force_matches_direct_triangle_quadrature() -> Result<()> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "q12pr-force-fixture-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&dir)?;
        let result = triangle_fixture(&dir);
        fs::remove_dir_all(&dir)?;
        result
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
