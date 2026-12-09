use crate::{
    math::grid,
    number, root,
    run::{self, Sample, H, INPUTS, LEVELS, MU, MU_HI, MU_LO},
    Result,
};
use std::{fmt::Write, fs, path::Path};

const LIMIT: f64 = 0.1;

fn write_summary(name: &str, verdict: &str, entries: &[String], markdown: &str) -> Result<()> {
    let base = root().join(format!("validation/{name}_SUMMARY"));
    fs::write(
        base.with_extension("json"),
        format!(
            "{{\n  \"verdict\": \"{verdict}\",\n  \"results\": [{}]\n}}\n",
            entries.join(",\n")
        ),
    )?;
    let report = format!("# {name} — {verdict}\n\n{markdown}");
    fs::write(base.with_extension("md"), &report)?;
    print!("{report}");
    Ok(())
}

fn u_mu() -> f64 {
    let mean = (MU_HI / MU_LO).ln() / (MU_HI - MU_LO);
    MU * (1. / (MU_LO * MU_HI) - mean.powi(2)).sqrt()
}

fn current_met(sample: Sample, target: f64) -> bool {
    (sample.current / target - 1.).abs() <= LIMIT
}

fn validation_case(d: u32, case: &Path) -> Result<(String, String, &'static str)> {
    let (measured, u_d, voltage) = run::measured(d)?;
    let target = 0.010 / measured / 0.40;
    let levels = LEVELS.map(|(tag, _)| run::read(&case.join(tag)));
    let [coarse, medium, fine] = levels;
    let [coarse, medium, fine] = [coarse?, medium?, fine?];
    let radius = run::read(&case.join("R0.6/f0p5"))?;
    let lo = run::read(&case.join("v_lo"))?;
    let hi = run::read(&case.join("v_hi"))?;
    let medium_s = medium.statistic();
    let samples = [coarse, medium, fine, radius, lo, hi];
    if samples
        .iter()
        .any(|s| !(s.statistic().is_finite() && s.statistic() > 0.))
    {
        return Err("invalid force-to-current statistic".into());
    }
    let values = [coarse, medium, fine].map(Sample::statistic);
    let (richardson, gci, change) = grid(values);
    let s = richardson.unwrap_or(values[2]);
    let u_r = ((radius.statistic() / medium_s) - 1.).abs() / 3_f64.sqrt();
    let u_v = ((hi.statistic() - lo.statistic()) / (2. * medium_s)).abs();
    let u_input = u_mu().hypot(u_r).hypot(u_v);
    let e = s / measured - 1.;
    let u_val = gci.map(|n| n.hypot(u_input).hypot(u_d));
    let interval = u_val.map(|u| [e - 2. * u, e + 2. * u]);
    let settled = samples.into_iter().all(Sample::settled);
    let current_ok = [coarse, medium, fine]
        .into_iter()
        .all(|sample| current_met(sample, target));
    let verdict = match u_val {
        Some(u) if settled && current_ok && change <= 0.02 => {
            if e.abs() <= 2. * u {
                "PASS"
            } else {
                "FAIL"
            }
        }
        _ => "INCONCLUSIVE",
    };
    fn nullable(value: Option<f64>) -> String {
        value.map_or("null".into(), |v| v.to_string())
    }
    let interval_json = interval.map_or("null".into(), |v| format!("{v:?}"));
    let entry=format!("{{\"d_cm\": {d}, \"verdict\": \"{verdict}\", \"D\": {measured}, \"V\": {voltage}, \"I_target\": {target}, \"S\": {s}, \"S_meshes\": {values:?}, \"richardson\": {}, \"fine_change\": {change}, \"u_num\": {}, \"u_mu\": {}, \"u_V\": {u_v}, \"u_R\": {u_r}, \"u_input\": {u_input}, \"u_D\": {u_d}, \"u_val\": {}, \"E\": {e}, \"delta_model\": {interval_json}, \"settled\": {settled}, \"current_met\": {current_ok}}}",
        nullable(richardson),nullable(gci),u_mu(),nullable(u_val));
    let row=format!("| {d} | {verdict} | {measured:.5} | {s:.5} | {e:.5} | {} | {interval_json} | {settled} | {current_ok} |\n",nullable(u_val));
    Ok((entry, row, verdict))
}

pub fn vmb13() -> Result<()> {
    let mut rows=String::from("| Gap cm | Verdict | D N/A | S N/A | E | u_val | Model error interval | Settled | Current met |\n|---:|---|---:|---:|---:|---:|---|---|---|\n");
    let mut entries = Vec::new();
    let mut verdict = "PASS";
    for d in [9, 15] {
        let case = run::runs().join(format!("vmb13/d{d}"));
        let result = run::lock(&case, true).and_then(|_lock| validation_case(d, &case));
        let (entry, row, decision) = match result {
            Ok(r) => r,
            Err(error) => {
                eprintln!("d={d}: {error}");
                (format!("{{\"d_cm\": {d}, \"verdict\": \"INCONCLUSIVE\", \"reason\": \"missing, busy, or invalid inputs\"}}"),
                  format!("| {d} | INCONCLUSIVE | | | | | | | |\n"),"INCONCLUSIVE")
            }
        };
        if decision == "FAIL" || (decision == "INCONCLUSIVE" && verdict == "PASS") {
            verdict = decision;
        }
        entries.push(entry);
        rows += &row;
    }
    rows+="\nVoltage sensitivity uses the central difference on the medium mesh at ±3% voltage and fixed calibrated charge. Radius sensitivity uses a rectangular distribution. Undefined GCI makes a case inconclusive. The gate treats inconclusive as fail.\n";
    write_summary("VMB13", verdict, &entries, &rows)
}

#[derive(Clone, Copy, Debug)]
struct Quadratic {
    linear: f64,
    square: f64,
}

impl Quadratic {
    fn fit(lo: f64, hi: f64, y_lo: f64, y_hi: f64) -> Self {
        let square = (y_hi / hi - y_lo / lo) / (hi - lo);
        Self {
            linear: y_lo / lo - square * lo,
            square,
        }
    }
    fn at(self, x: f64) -> f64 {
        x * (self.linear + self.square * x)
    }
}

const SEED: u64 = 0x7612_c3fd_82e4_b91a;
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d049bb133111eb);
        bits ^= bits >> 31;
        ((bits >> 11) as f64 + 0.5) * (1. / (1u64 << 53) as f64)
    }
    fn normal_pair(&mut self) -> [f64; 2] {
        let radius = (-2. * self.unit().ln()).sqrt();
        let angle = std::f64::consts::TAU * self.unit();
        [radius * angle.cos(), radius * angle.sin()]
    }
    fn inputs(&mut self) -> [f64; 4] {
        let [v, rho] = self.normal_pair();
        [
            (MU_LO + (MU_HI - MU_LO) * self.unit()) / MU - 1.,
            0.03 * v,
            0.125 * rho,
            (2. * self.unit() - 1.) * 0.001 / H,
        ]
    }
}

const DRAW_COUNT: usize = 200_000;
struct Propagation {
    mean: f64,
    sd: f64,
    rss: f64,
    interval: [f64; 2],
    discrepancy: f64,
    u_num: f64,
}

fn propagate(base: f64, response: [Quadratic; 4], gci: f64) -> Propagation {
    let sd_inputs = [
        (MU_HI - MU_LO) / (MU * 12_f64.sqrt()),
        0.03,
        0.125,
        0.001 / (H * 3_f64.sqrt()),
    ];
    let rss_variance = response
        .into_iter()
        .zip(sd_inputs)
        .map(|(q, sd)| (q.linear * sd).powi(2))
        .sum::<f64>();
    let mut rng = Rng(SEED);
    let mut draws = Vec::with_capacity(DRAW_COUNT);
    for _ in 0..DRAW_COUNT {
        draws.push(
            base + response
                .into_iter()
                .zip(rng.inputs())
                .map(|(q, x)| q.at(x))
                .sum::<f64>(),
        );
    }
    let mean = draws.iter().sum::<f64>() / DRAW_COUNT as f64;
    let mc_variance =
        draws.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / (DRAW_COUNT - 1) as f64;
    let u_num = gci * base.abs();
    let sd = mc_variance.sqrt().hypot(u_num);
    let rss = rss_variance.sqrt().hypot(u_num);
    draws.sort_unstable_by(f64::total_cmp);
    let quantile = |p: f64| {
        let index = p * (DRAW_COUNT - 1) as f64;
        let i = index.floor() as usize;
        draws[i] + index.fract() * (draws[i + 1] - draws[i])
    };
    let discrepancy = if rss == 0. {
        if sd == 0. {
            0.
        } else {
            1.
        }
    } else {
        (sd / rss - 1.).abs()
    };
    Propagation {
        mean,
        sd,
        rss,
        interval: [quantile(0.025) - 2. * u_num, quantile(0.975) + 2. * u_num],
        discrepancy,
        u_num,
    }
}

fn quantities(sample: Sample, mu: f64, h: f64) -> [f64; 3] {
    [
        sample.fy,
        sample.current,
        sample.fy * mu / (sample.current * h),
    ]
}

pub fn uq() -> Result<()> {
    let dir = run::runs().join("uq");
    let result = run::lock(&dir, true).and_then(|_lock| uq_case(&dir));
    match result {
        Ok((entries, report, verdict)) => write_summary("UQ", verdict, &entries, &report),
        Err(error) => {
            eprintln!("{error}");
            write_summary(
                "UQ",
                "INCONCLUSIVE",
                &[],
                "Run inputs are missing, busy, unsettled, or invalid.\n",
            )
        }
    }
}

fn uq_case(dir: &Path) -> Result<(Vec<String>, String, &'static str)> {
    let baseline = run::read(&dir.join("baseline"))?;
    let base = quantities(baseline, MU, H);
    let q12 = root().join("engines/getdp-e01/q12/results/run-r1");
    let summary = fs::read_to_string(q12.join("Q12_SUMMARY.json"))?;
    let gci = number(&summary, "gci_fine")?;
    let tolerance = 1e-6;
    for (file, value, index) in [
        ("F_vol.dat", baseline.fy, 2),
        ("I_vol.dat", baseline.current, 1),
    ] {
        let table = fs::read_to_string(q12.join("ff_f1").join(file))?;
        let reference: f64 = table
            .split_whitespace()
            .nth(index)
            .ok_or("missing run-r1 value")?
            .parse()?;
        if (value / reference - 1.).abs() > tolerance {
            return Err(format!(
                "baseline differs from run-r1 in {file} by more than {tolerance} relative"
            )
            .into());
        }
    }
    let mut response = [[Quadratic {
        linear: 0.,
        square: 0.,
    }; 4]; 3];
    let mut identity = [0_f64; 3];
    if !baseline.settled() {
        return Err("unsettled UQ baseline".into());
    }
    for (j, (name, _, nominal, lo, hi)) in INPUTS.into_iter().enumerate() {
        let lower = run::read(&dir.join(format!("{name}_lo")))?;
        let upper = run::read(&dir.join(format!("{name}_hi")))?;
        if !lower.settled() || !upper.settled() {
            return Err(format!("unsettled UQ input {name}").into());
        }
        let output = |sample, value| {
            quantities(
                sample,
                if name == "mu" { value } else { MU },
                if name == "h" { value } else { H },
            )
        };
        let a = output(lower, lo);
        let b = output(upper, hi);
        if a.into_iter().chain(b).any(|v| !v.is_finite()) {
            return Err("nonfinite UQ response".into());
        }
        for k in 0..3 {
            response[k][j] = Quadratic::fit(
                lo / nominal - 1.,
                hi / nominal - 1.,
                a[k] - base[k],
                b[k] - base[k],
            );
        }
        if name == "mu" {
            for (input, values) in [(lo, a), (hi, b)] {
                let expected = [base[0], base[1] * input / MU, base[2] * MU / input];
                for k in 0..3 {
                    identity[k] = identity[k].max((values[k] / expected[k] - 1.).abs());
                }
            }
        }
    }
    let mut entries = Vec::new();
    let mut report=String::from("| Quantity | Verdict | Mean | SD incl. GCI | RSS SD incl. GCI | Widened 95% interval | Mobility identity deviation |\n|---|---|---:|---:|---:|---|---:|\n");
    let mut verdict = "PASS";
    for (k, name) in ["Fy", "I_wire", "K"].into_iter().enumerate() {
        let m = propagate(base[k], response[k], gci);
        let finding = identity[k] > 0.005;
        let line = if m.discrepancy > 0.2 { "FAIL" } else { "PASS" };
        if line == "FAIL" {
            verdict = "FAIL";
        }
        let (mean, sd, rss, interval, discrepancy, u_num) =
            (m.mean, m.sd, m.rss, m.interval, m.discrepancy, m.u_num);
        writeln!(
            report,
            "| {name} | {line} | {mean:.7e} | {sd:.7e} | {rss:.7e} | [{:.7e}, {:.7e}] | {:.3}%{} |",
            interval[0],
            interval[1],
            100. * identity[k],
            if finding { " (finding)" } else { "" }
        )?;
        entries.push(format!("{{\"quantity\": \"{name}\", \"verdict\": \"{line}\", \"mean\": {mean}, \"sd\": {sd}, \"rss_sd\": {rss}, \"rss_discrepancy\": {discrepancy}, \"interval_95\": {interval:?}, \"u_num\": {u_num}, \"mobility_identity_deviation\": {}, \"mobility_identity_finding\": {finding}}}",identity[k]));
    }
    report+=&format!("\n{DRAW_COUNT} samples, seed `{SEED:#x}`. Additive quadratic responses neglect interactions. The mobility check applies the frozen inverse-mobility expectation for K. The definition of K gives constant K if force is constant and current is proportional to mobility at fixed H.\n");
    Ok((entries, report, verdict))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asymmetric_quadratic() {
        let q = Quadratic::fit(-0.1, 0.2, -0.17, 0.52);
        assert!((q.linear - 2.).abs() < 1e-12);
        assert!((q.square - 3.).abs() < 1e-12);
    }
    #[test]
    fn linear_normal_propagation() {
        let mut q = [Quadratic {
            linear: 0.,
            square: 0.,
        }; 4];
        q[1].linear = 20.;
        let p = propagate(100., q, 0.01);
        assert!((p.mean - 100.).abs() < 0.01);
        assert!((p.rss - 1_f64.hypot(0.6)).abs() < 1e-12);
        assert!(p.discrepancy < 0.01);
        assert!((p.interval[0] - (98. - 1.96 * 0.6)).abs() < 0.03);
    }
    #[test]
    fn inverse_mobility_has_expected_variance() {
        assert!((0.07..0.09).contains(&u_mu()));
    }
}
