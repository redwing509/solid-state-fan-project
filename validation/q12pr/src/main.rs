mod extract;
mod math;
mod run;
mod score;

use std::{error::Error, fs, path::PathBuf, process::Command};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn output(command: &mut Command) -> Result<String> {
    let result = command.output()?;
    if !result.status.success() {
        return Err(format!("{command:?}: {}", String::from_utf8_lossy(&result.stderr)).into());
    }
    Ok(String::from_utf8(if result.stdout.is_empty() {
        result.stderr
    } else {
        result.stdout
    })?
    .trim()
    .into())
}

fn sha(path: &std::path::Path) -> Result<String> {
    Ok(output(Command::new("sha256sum").arg(path))?
        .split_whitespace()
        .next()
        .ok_or("missing checksum")?
        .into())
}

fn atomic_write(path: &std::path::Path, body: &str) -> Result<()> {
    use std::io::Write;
    let tmp = path.with_extension(format!(
        "{}.{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or(""),
        std::process::id()
    ));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(body.as_bytes())?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    Ok(result?)
}

fn number(json: &str, key: &str) -> Result<f64> {
    let (_, tail) = json
        .split_once(&format!("\"{key}\""))
        .ok_or_else(|| format!("missing {key}"))?;
    let (_, value) = tail.split_once(':').ok_or("missing JSON value")?;
    let value: f64 = value
        .trim_start()
        .split([',', '}', '\n'])
        .next()
        .unwrap()
        .trim()
        .parse()?;
    if !value.is_finite() {
        return Err(format!("nonfinite {key}").into());
    }
    Ok(value)
}

#[cfg(test)]
fn with_test_dir(test: impl FnOnce(&std::path::Path) -> Result<()>) -> Result<()> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("q12pr-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = test(&dir);
    fs::remove_dir_all(&dir)?;
    result
}

fn versions() -> Result<()> {
    use std::io::{BufRead, BufReader};
    // Path of an OpenFOAM field file whose header names the version; override with Q12_OPENFOAM_FIELD.
    let field = std::env::var("Q12_OPENFOAM_FIELD")
        .unwrap_or_else(|_| "/workspace/fan-q12/case/40000/V".to_owned());
    let header = BufReader::new(fs::File::open(field)?);
    let foam = header
        .lines()
        .take(10)
        .collect::<std::io::Result<Vec<_>>>()?
        .into_iter()
        .find_map(|line| {
            line.split_once("Version:")
                .and_then(|(_, tail)| tail.split_whitespace().next())
                .map(str::to_owned)
        })
        .ok_or("OpenFOAM header missing version")?;
    let mut report = format!("# Q-12 validation versions\n\n- OpenFOAM v{foam}\n");
    for (name, path) in [("Gmsh", run::GMSH), ("GetDP", run::GETDP)] {
        let hash = run::verify_tool(path)?;
        let version = output(Command::new(path).arg("--version"))?;
        report += &format!("- {name} {version} (SHA-256 `{hash}`)\n");
    }
    report += &format!(
        "- {}\n",
        output(Command::new("pdftocairo").arg("-v"))?
            .lines()
            .next()
            .ok_or("missing Poppler version")?
    );
    for name in ["rustc", "cargo"] {
        report += &format!("- {}\n", output(Command::new(name).arg("--version"))?);
    }
    report += &format!(
        "- Git HEAD at generation `{}`\n",
        output(
            Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(root())
        )?
    );
    for name in [
        "masuyama_barrett2013_fenix.pdf",
        "masuyama_barrett2013_ESM.pdf",
    ] {
        report += &format!(
            "- {name} (SHA-256 `{}`)\n",
            sha(&root().join("validation/sources").join(name))?
        );
    }
    fs::write(root().join("validation/VERSIONS.md"), report)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "extract" => extract::extract(),
        [cmd] if cmd == "fit" => math::fit(),
        [cmd, rest @ ..] if cmd == "run-vmb13" => run::vmb13(rest),
        [cmd] if cmd == "run-uq" => run::uq(),
        [cmd] if cmd == "score-vmb13" => score::vmb13(),
        [cmd] if cmd == "score-uq" => score::uq(),
        [cmd] if cmd == "versions" => versions(),
        [cmd] if cmd == "smoke" => run::smoke(),
        [cmd] if cmd == "estimate" => run::estimate(),
        _ => Err("usage: q12pr extract|fit|run-vmb13 --d 9|15 [--mesh f1|f0p5|f0p25] [--R radius]|run-uq|score-vmb13|score-uq|versions|smoke|estimate".into()),
    }
}
