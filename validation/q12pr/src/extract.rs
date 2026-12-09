// The pinned PDF is rendered with pdftocairo's absolute M/L/C/Z path syntax.
use crate::{output, root, sha, Result};
use std::{fmt::Write, fs, process::Command};

type Point = [f64; 2];
const BLACK: &str = "rgb(0%, 0%, 0%)";
const RED: &str = "rgb(100%, 0%, 0%)";
const INK: &str = "rgb(13.725281%, 12.156677%, 12.548828%)";
const VOLT: &str = "rgb(92.941284%, 12.548828%, 14.117432%)";

struct Path<'a> {
    color: &'a str,
    commands: &'a str,
    points: Vec<Point>,
}

fn attribute<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    tag.split_once(&format!(" {key}=\""))?
        .1
        .split_once('"')
        .map(|(v, _)| v)
}

fn path(tag: &str) -> Result<Option<Path<'_>>> {
    let (Some(color), Some(commands), Some(transform)) = (
        attribute(tag, "stroke"),
        attribute(tag, "d"),
        attribute(tag, "transform"),
    ) else {
        return Ok(None);
    };
    let Some(matrix) = transform
        .strip_prefix("matrix(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return Err("unexpected SVG transform".into());
    };
    let m = matrix
        .split(',')
        .map(|s| s.trim().parse())
        .collect::<std::result::Result<Vec<f64>, _>>()?;
    let mut points = Vec::new();
    let mut parts = commands.split_whitespace();
    while let Some(part) = parts.next() {
        let pairs = match part {
            "M" | "L" => 1,
            "C" => 3,
            "Z" => 0,
            _ => return Ok(None), // unrelated PDF drawing paths
        };
        for _ in 0..pairs {
            let x: f64 = parts.next().ok_or("missing x")?.parse()?;
            let y: f64 = parts.next().ok_or("missing y")?.parse()?;
            points.push([m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]);
        }
    }
    Ok(Some(Path {
        color,
        commands,
        points,
    }))
}

struct Axis {
    ticks: Vec<(f64, f64)>,
    offset: f64,
    scale: f64,
}
impl Axis {
    fn get(&self, position: f64) -> f64 {
        self.offset + self.scale * position
    }
    fn describe(&self) -> String {
        let residual = self
            .ticks
            .iter()
            .map(|&(p, v)| (self.get(p) - v).abs())
            .fold(0., f64::max);
        format!("{:?} (max residual {residual:.6})", self.ticks)
    }
}

// Axis and tick-label locations identify the panel, long ticks, and label sequence.
fn axis(
    paths: &[Path],
    color: &str,
    dim: usize,
    edge: f64,
    length: f64,
    positions: &[f64],
    values: &[f64],
) -> Result<Axis> {
    let cross = 1 - dim;
    let mut ticks = Vec::new();
    for (&position, &value) in positions.iter().zip(values) {
        let tick = paths
            .iter()
            .filter_map(|p| {
                let [a, b] = *p.points.as_slice() else {
                    return None;
                };
                (p.color == color
                    && (a[cross] - edge).abs() < 0.15
                    && (a[dim] - b[dim]).abs() < 0.02
                    && ((a[cross] - b[cross]).abs() - length).abs() < 0.15
                    && (a[dim] - position).abs() < 0.5)
                    .then_some(a[dim])
            })
            .next()
            .ok_or_else(|| format!("missing tick at {position} on edge {edge}"))?;
        ticks.push((tick, value));
    }
    let line = crate::math::line(&ticks).ok_or("degenerate calibration")?;
    Ok(Axis {
        ticks,
        offset: line.intercept,
        scale: line.slope,
    })
}

fn markers(paths: &[Path], color: &str, bounds: [f64; 4], shape: &str) -> Vec<Point> {
    let mut points = Vec::<Point>::new();
    for p in paths.iter().filter(|p| p.color == color) {
        let mut bounds_svg = [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        for [x, y] in &p.points {
            bounds_svg = [
                bounds_svg[0].min(*x),
                bounds_svg[1].max(*x),
                bounds_svg[2].min(*y),
                bounds_svg[3].max(*y),
            ];
        }
        let [l, r, t, b] = bounds_svg;
        let point = [(l + r) / 2., (t + b) / 2.];
        if point[0] < bounds[0]
            || point[0] > bounds[1]
            || point[1] < bounds[2]
            || point[1] > bounds[3]
        {
            continue;
        }
        let (w, h) = (r - l, b - t);
        let glyph = match shape {
            "circle" => {
                p.commands.contains(" C ") && (5.3..5.7).contains(&w) && (w - h).abs() < 0.05
            }
            "polygon" => {
                p.commands.contains(" Z ") && (4.2..5.7).contains(&w) && (4.2..7.3).contains(&h)
            }
            "cross" => p.points.len() == 2 && (3.7..3.95).contains(&w) && (w - h).abs() < 0.05,
            "plus" => p.points.len() == 2 && (5.3..5.7).contains(&w) && h < 0.02,
            _ => false,
        };
        if glyph
            && !points
                .iter()
                .any(|q| (q[0] - point[0]).hypot(q[1] - point[1]) < 0.015)
        {
            points.push(point);
        }
    }
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    points
}

pub fn extract() -> Result<()> {
    let validation = root().join("validation");
    let pdf = validation.join("sources/masuyama_barrett2013_fenix.pdf");
    extract_into(&pdf, &validation.join("runs/svg"), &validation.join("data"))
}

fn extract_into(
    pdf: &std::path::Path,
    svg_dir: &std::path::Path,
    data: &std::path::Path,
) -> Result<()> {
    let hash = sha(pdf)?;
    if hash != "9c4cb27e92e85c29d0d21960e281cc5335ca76f75807f2b42092d1804ff058a8" {
        return Err("unexpected PDF checksum".into());
    }
    fs::create_dir_all(svg_dir)?;
    fs::create_dir_all(data)?;
    for page in ["11", "10"] {
        let svg = svg_dir.join(format!("p{page}.svg"));
        output(
            Command::new("pdftocairo")
                .args(["-svg", "-f", page, "-l", page])
                .arg(pdf)
                .arg(&svg),
        )?;
        let body = fs::read_to_string(svg)?;
        let paths = body
            .split("<path ")
            .skip(1)
            .map(|tag| path(tag.split('>').next().unwrap()))
            .collect::<Result<Vec<_>>>()?;
        let paths: Vec<_> = paths.into_iter().flatten().collect();
        let mut csv = format!("# DOI 10.1098/rspa.2012.0623, PDF page {page}, sha256 {hash}\n");
        if page == "11" {
            let x = axis(
                &paths,
                BLACK,
                0,
                206.72,
                3.06,
                &[85.88, 109.28, 132.75, 156.22, 179.69, 203.16, 226.63],
                &[0., 0.1, 0.2, 0.3, 0.4, 0.5, 0.6],
            )?;
            let y = axis(
                &paths,
                BLACK,
                1,
                85.88,
                3.13,
                &[
                    206.72, 187.23, 167.81, 148.39, 128.97, 109.55, 90.13, 70.71, 51.30,
                ],
                &[0., 50., 100., 150., 200., 250., 300., 350., 400.],
            )?;
            writeln!(
                csv,
                "# x current mA {}; y thrust mN {}",
                x.describe(),
                y.describe()
            )?;
            println!("Fig 9a x {}; y {}", x.describe(), y.describe());
            csv += "series_d_cm,current_mA,thrust_mN\n";
            for (d, color, shape) in [
                (1, BLACK, "circle"),
                (4, RED, "cross"),
                (9, "rgb(50.196838%, 100%, 0%)", "plus"),
                (15, "rgb(0%, 100%, 100%)", "polygon"),
                (21, "rgb(50.196838%, 0%, 100%)", "polygon"),
            ] {
                let points = markers(&paths, color, [85.4, 238.5, 50.8, 207.], shape);
                let points: Vec<_> = points
                    .into_iter()
                    .filter(|p| !(p[0] >= 166.8 && p[0] <= 234. && (55.8..104.3).contains(&p[1])))
                    .collect();
                println!("d={d}: {} markers", points.len());
                if points.is_empty() {
                    return Err(format!("missing d={d} markers").into());
                }
                for [px, py] in points {
                    let (i, f) = (x.get(px), y.get(py));
                    writeln!(csv, "{d},{i:.9},{f:.9}")?;
                    if d == 9 && (0.015..0.05).contains(&i) {
                        println!("d=9 low-current F/I {:.3} N/A at {i:.4} mA", f / i);
                    }
                }
            }
            fs::write(data.join("masuyama2013_fig9a.csv"), csv)?;
        } else {
            fig8(&paths, &mut csv)?;
            fs::write(data.join("fig8a_positive.csv"), csv)?;
        }
    }
    Ok(())
}

fn fig8(paths: &[Path], csv: &mut String) -> Result<()> {
    let x = axis(
        paths,
        INK,
        0,
        462.75,
        3.05,
        &[90.02, 136.35, 182.68, 229.09],
        &[0., 10., 20., 30.],
    )?;
    let i = axis(
        paths,
        INK,
        1,
        90.02,
        3.13,
        &[462.75, 436.88, 411., 385.13, 359.25, 333.38, 307.50],
        &[0., 0.05, 0.1, 0.15, 0.2, 0.25, 0.3],
    )?;
    let v = axis(
        paths,
        VOLT,
        1,
        229.09,
        3.05,
        &[462.75, 423.90, 385.13, 346.28, 307.58],
        &[10., 15., 20., 25., 30.],
    )?;
    writeln!(
        csv,
        "# x gap cm {}; left current mA {}; right voltage kV {}",
        x.describe(),
        i.describe(),
        v.describe()
    )?;
    println!(
        "Fig 8a x {}; left {}; right {}",
        x.describe(),
        i.describe(),
        v.describe()
    );
    *csv += "gap_cm,current_mA,voltage_kV\n";
    let bounds = [90., 229.2, 307., 463.5];
    let current = markers(paths, INK, bounds, "circle");
    let voltage = markers(paths, VOLT, bounds, "circle");
    println!(
        "Fig 8a positive: {} current and {} voltage markers",
        current.len(),
        voltage.len()
    );
    if current.len() != 12 || voltage.len() != 12 {
        return Err("unexpected Fig 8a marker count".into());
    }
    for (a, b) in current.into_iter().zip(voltage) {
        if (a[0] - b[0]).abs() > 0.05 {
            return Err("unpaired Fig 8a markers".into());
        }
        writeln!(
            csv,
            "{:.9},{:.9},{:.9}",
            x.get(b[0]),
            i.get(a[1]),
            v.get(b[1])
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_pdf_reproduces_scored_series() -> Result<()> {
        crate::with_test_dir(|dir| {
            let validation = root().join("validation");
            extract_into(
                &validation.join("sources/masuyama_barrett2013_fenix.pdf"),
                &dir.join("svg"),
                dir,
            )?;
            for name in ["masuyama2013_fig9a.csv", "fig8a_positive.csv"] {
                let expected = fs::read_to_string(validation.join("data").join(name))?;
                let actual = fs::read_to_string(dir.join(name))?;
                let rows = |csv: &str| {
                    csv.lines()
                        .filter(|line| {
                            !line.starts_with('#')
                                && (name == "fig8a_positive.csv"
                                    || line.starts_with("9,")
                                    || line.starts_with("15,"))
                        })
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                };
                let expected = rows(&expected);
                assert!(!expected.is_empty());
                assert_eq!(rows(&actual), expected);
            }
            Ok(())
        })
    }

    #[test]
    fn extracts_transformed_cross_once_and_rejects_line() {
        let tags = [
            r#"<path stroke="red" d="M 0 0 L 3.82 3.82 " transform="matrix(1, 0, 0, -1, 10, 20)"/>"#,
            r#"<path stroke="red" d="M 3.82 0 L 0 3.82 " transform="matrix(1, 0, 0, -1, 10, 20)"/>"#,
            r#"<path stroke="red" d="M 0 0 L 20 20 " transform="matrix(1, 0, 0, -1, 10, 20)"/>"#,
        ];
        let paths: Vec<_> = tags.iter().map(|tag| path(tag).unwrap().unwrap()).collect();
        assert_eq!(
            markers(&paths, "red", [0., 50., 0., 50.], "cross"),
            vec![[11.91, 18.09]]
        );
    }
}
