use crate::{root, Result};
use std::{fmt::Write, fs, path::Path};

pub struct Line {
    pub slope: f64,
    pub intercept: f64,
    pub ssr: f64,
    pub se: f64,
}

pub fn line(points: &[(f64, f64)]) -> Option<Line> {
    let n = points.len() as f64;
    let x = points.iter().map(|p| p.0).sum::<f64>() / n;
    let y = points.iter().map(|p| p.1).sum::<f64>() / n;
    let xx = points.iter().map(|p| (p.0 - x).powi(2)).sum::<f64>();
    if n < 3. || xx <= 0. {
        return None;
    }
    let slope = points.iter().map(|p| (p.0 - x) * (p.1 - y)).sum::<f64>() / xx;
    let intercept = y - slope * x;
    let ssr = points
        .iter()
        .map(|p| (p.1 - slope * p.0 - intercept).powi(2))
        .sum::<f64>();
    Some(Line {
        slope,
        intercept,
        ssr,
        se: (ssr / (n - 2.) / xx).sqrt(),
    })
}

fn bilinear(points: &[(f64, f64)]) -> Option<(usize, Line, Line)> {
    (3..points.len().saturating_sub(2))
        .filter_map(|i| {
            if points[i - 1].0 >= points[i].0 {
                return None;
            }
            Some((i, line(&points[..i])?, line(&points[i..])?))
        })
        .min_by(|a, b| (a.1.ssr + a.2.ssr).total_cmp(&(b.1.ssr + b.2.ssr)))
}

fn csv(path: &Path) -> Result<Vec<[f64; 3]>> {
    fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let parts = line
                .split(',')
                .map(str::parse)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            parts
                .try_into()
                .map_err(|_| "expected three CSV columns".into())
        })
        .collect()
}

pub fn fit() -> Result<()> {
    let data = root().join("validation/data");
    let points = csv(&data.join("masuyama2013_fig9a.csv"))?;
    let volts = csv(&data.join("fig8a_positive.csv"))?;
    let mut entries = Vec::new();
    for d in [4, 9, 15] {
        let mut series: Vec<_> = points
            .iter()
            .filter(|p| p[0] == d as f64)
            .map(|p| (p[1] * 1e-3, p[2] * 1e-3))
            .collect();
        series.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (split, first, second) = bilinear(&series).ok_or("missing bilinear split")?;
        let u_d = (first.se / first.slope).hypot(0.125);
        let v = volts
            .iter()
            .find(|p| (p[0] - d as f64).abs() < 0.05)
            .ok_or("missing operating voltage")?[2]
            * 1000.;
        let mut entry = String::new();
        write!(entry,"  \"d{d}\": {{\"D\": {}, \"slope_se\": {}, \"u_D\": {u_d}, \"V\": {v}, \"split_index\": {split}, \"SSR_N2\": {}}}",first.slope,first.se,first.ssr+second.ssr)?;
        println!("{}", entry.trim());
        entries.push(entry);
    }
    fs::write(
        data.join("vmb13_measured.json"),
        format!("{{\n{}\n}}\n", entries.join(",\n")),
    )?;
    Ok(())
}

pub fn grid([coarse, medium, fine]: [f64; 3]) -> (Option<f64>, Option<f64>, f64, Option<f64>) {
    let first = medium - coarse;
    let second = fine - medium;
    let change = (second / fine).abs();
    if first == 0. && second == 0. {
        return (None, Some(0.), change, None);
    }
    if first * second <= 0. {
        return (None, None, change, None);
    }
    let ratio = first / second;
    let p = ratio.log2();
    let gci = (ratio != 1.).then(|| 1.25 * change / (ratio - 1.).abs());
    let richardson = (p > 0.5).then(|| fine + second / (ratio - 1.));
    (richardson, gci, change, Some(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_free_intercepts() {
        let (k, a, b) = bilinear(&[
            (0., 2.),
            (1., 4.),
            (2., 6.),
            (3., 11.),
            (4., 12.),
            (5., 13.),
            (6., 14.),
            (7., 15.),
        ])
        .unwrap();
        assert_eq!(
            (k, a.slope, a.intercept, b.slope, b.intercept, a.se),
            (3, 2., 2., 1., 8., 0.)
        );
    }
    #[test]
    fn gci_negative_and_singular() {
        assert_eq!(
            grid([1.01171875, 1.0078125, 1.]),
            (None, Some(0.01953125), 0.0078125, Some(-1.))
        );
        assert_eq!(grid([3., 2., 1.]).1, None);
        assert_eq!(grid([1., 2., 1.]).1, None);
    }
    #[test]
    fn extrapolate() {
        let (r, g, _, _) = grid([1.0625, 1.015625, 1.00390625]);
        assert_eq!(r, Some(1.));
        assert!((g.unwrap() - 1.25 / 257.).abs() < 1e-12);
    }
}
