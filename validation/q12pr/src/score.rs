use crate::{
    atomic_write,
    math::grid,
    root,
    run::{self, Sample, H, INPUTS, LEVELS, MU, MU_HI, MU_LO},
    Result,
};
use std::{fmt::Write, fs::File, path::Path, time::SystemTime};

const LIMIT: f64 = 0.1;

fn write_summary(name: &str, verdict: &str, entries: &[String], markdown: &str) -> Result<()> {
    let base = root().join(format!("validation/{name}_SUMMARY"));
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(base.with_extension("lock"))?;
    lock.lock()?;
    let generation = format!(
        "{}-{}",
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_nanos(),
        std::process::id()
    );
    let gate = gate(verdict);
    let (metadata, note) = if name == "UQ" {
        (format!("  \"seed\": \"{SEED:#x}\",\n  \"draw_count\": {DRAW_COUNT},\n  \"mobility_erratum\": \"{MOBILITY_ERRATUM}\",\n"),
         format!("\n{DRAW_COUNT} draws, seed `{SEED:#x}`. {MOBILITY_ERRATUM}\n"))
    } else {
        (String::new(), String::new())
    };
    atomic_write(
        &base.with_extension("json"),
        &format!(
            "{{\n  \"generation_id\": \"{generation}\",\n  \"gate\": \"{gate}\",\n  \"verdict\": \"{verdict}\",\n{metadata}  \"results\": [{}]\n}}\n",
            entries.join(",\n")
        ),
    )?;
    let report = format!(
        "# {name} — {verdict}\n\nGate **{gate}**. Generation `{generation}`.\n\n{markdown}{note}"
    );
    atomic_write(&base.with_extension("md"), &report)?;
    print!("{report}");
    if gate != "PASS" {
        return Err(format!("{name} gate {gate} ({verdict})").into());
    }
    Ok(())
}

fn gate(verdict: &str) -> &'static str {
    if verdict == "PASS" {
        "PASS"
    } else {
        "FAIL"
    }
}

fn validation_verdict(gaps: [&'static str; 2]) -> &'static str {
    if gaps.contains(&"FAIL") {
        "FAIL"
    } else if gaps == ["PASS"; 2] {
        "PASS"
    } else {
        "INCONCLUSIVE"
    }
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
    let mut setup = run::validation_setup(d, voltage);
    if run::calibrate(case, &mut setup, target, false)?.is_none() {
        return Ok((
            format!("{{\"d_cm\": {d}, \"verdict\": \"INCONCLUSIVE\", \"reason\": \"calibration inconclusive\"}}"),
            format!("| {d} | INCONCLUSIVE | | | | | | | | | Calibration inconclusive |\n"),
            "INCONCLUSIVE",
        ));
    }
    let [coarse, medium, fine] = LEVELS.map(|(tag, factor)| {
        setup.factor = factor;
        run::read(&case.join(tag), &setup)
    });
    let [coarse, medium, fine] = [coarse?, medium?, fine?];
    setup.factor = 0.5;
    setup.radius = 0.6;
    let radius = run::read(&case.join("R0.6/f0p5"), &setup)?;
    setup.radius = 1.;
    setup.voltage = voltage * 0.97;
    let lo = run::read(&case.join("v_lo"), &setup)?;
    setup.voltage = voltage * 1.03;
    let hi = run::read(&case.join("v_hi"), &setup)?;
    let medium_s = medium.statistic();
    let samples = [coarse, medium, fine, radius, lo, hi];
    if samples
        .iter()
        .any(|s| !(s.statistic().is_finite() && s.statistic() > 0.))
    {
        return Err("invalid force-to-current statistic".into());
    }
    let values = [coarse, medium, fine].map(Sample::statistic);
    let (richardson, gci, change, order) = grid(values);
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
    let negative_order = order.is_some_and(|p| p < 0.);
    let mut findings = Vec::new();
    if !settled {
        findings.push("Unsettled solve");
    }
    if !current_ok {
        findings.push("Current outside target tolerance");
    }
    if change > 0.02 {
        findings.push("Fine mesh change exceeds 2%");
    }
    if gci.is_none() {
        findings.push("Undefined GCI");
    }
    if negative_order {
        findings.push("Negative apparent order");
    }
    let findings = findings.join(", ");
    let entry=format!("{{\"d_cm\": {d}, \"verdict\": \"{verdict}\", \"D\": {measured}, \"V\": {voltage}, \"I_target\": {target}, \"S\": {s}, \"S_meshes\": {values:?}, \"richardson\": {}, \"fine_change\": {change}, \"p\": {}, \"reason\": \"{findings}\", \"negative_order_finding\": {negative_order}, \"gci_defined\": {}, \"u_num\": {}, \"u_mu\": {}, \"u_V\": {u_v}, \"u_R\": {u_r}, \"u_input\": {u_input}, \"u_D\": {u_d}, \"u_val\": {}, \"E\": {e}, \"delta_model\": {interval_json}, \"settled\": {settled}, \"current_met\": {current_ok}}}",
        nullable(richardson),nullable(order),gci.is_some(),nullable(gci),u_mu(),nullable(u_val));
    let row=format!("| {d} | {verdict} | {measured:.5} | {s:.5} | {e:.5} | {} | {interval_json} | {settled} | {current_ok} | {} | {findings} |\n",nullable(u_val),nullable(order));
    Ok((entry, row, verdict))
}

pub fn vmb13() -> Result<()> {
    let mut rows=String::from("| Gap cm | Verdict | D N/A | S N/A | E | u_val | Model error interval | Settled | Current met | Order | Convergence findings |\n|---:|---|---:|---:|---:|---:|---|---|---|---:|---|\n");
    let mut entries = Vec::new();
    let mut decisions = ["INCONCLUSIVE"; 2];
    for (d, verdict) in [9, 15].into_iter().zip(&mut decisions) {
        let case = run::runs().join(format!("vmb13/d{d}"));
        let result = run::lock(&case, true).and_then(|_lock| validation_case(d, &case));
        let (entry, row, decision) = match result {
            Ok(r) => r,
            Err(error) => {
                eprintln!("d={d}: {error}");
                (format!("{{\"d_cm\": {d}, \"verdict\": \"INCONCLUSIVE\", \"reason\": \"missing, busy, or invalid inputs\"}}"),
                  format!("| {d} | INCONCLUSIVE | | | | | | | | | Inputs missing, busy, or invalid |\n"),"INCONCLUSIVE")
            }
        };
        *verdict = decision;
        entries.push(entry);
        rows += &row;
    }
    rows+="\nVoltage sensitivity uses the central difference on the medium mesh at ±3% voltage and fixed calibrated charge. Radius sensitivity uses a rectangular distribution. Undefined GCI makes a case inconclusive. The gate treats inconclusive as fail.\n";
    write_summary("VMB13", validation_verdict(decisions), &entries, &rows)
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
const MOBILITY_ERRATUM: &str =
    "Preregistration mobility erratum. At fixed H, Fy/I_wire scales as 1/mu and K is constant.";

struct Propagation {
    mean: f64,
    sd: f64,
    rss: f64,
    sd_input: f64,
    rss_input: f64,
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
    let sd_input = mc_variance.sqrt();
    let rss_input = rss_variance.sqrt();
    let sd = sd_input.hypot(u_num);
    let rss = rss_input.hypot(u_num);
    draws.sort_unstable_by(f64::total_cmp);
    let quantile = |p: f64| {
        let index = p * (DRAW_COUNT - 1) as f64;
        let i = index.floor() as usize;
        draws[i] + index.fract() * (draws[i + 1] - draws[i])
    };
    let discrepancy = sd_discrepancy(sd_input, rss_input);
    Propagation {
        mean,
        sd,
        rss,
        sd_input,
        rss_input,
        interval: [quantile(0.025) - 2. * u_num, quantile(0.975) + 2. * u_num],
        discrepancy,
        u_num,
    }
}

fn sd_discrepancy(mc: f64, rss: f64) -> f64 {
    if rss == 0. {
        if mc == 0. {
            0.
        } else {
            1.
        }
    } else {
        (mc / rss - 1.).abs()
    }
}

fn uq_verdict(discrepancy: f64) -> &'static str {
    if discrepancy > 0.2 {
        "FAIL"
    } else {
        "PASS"
    }
}

fn mobility_deviations(base: [f64; 3], values: [f64; 3], mu: f64) -> [f64; 4] {
    let scale = mu / MU;
    let expected = [base[0], base[1] * scale, base[2], base[0] / base[1] / scale];
    let actual = [values[0], values[1], values[2], values[0] / values[1]];
    std::array::from_fn(|i| (actual[i] / expected[i] - 1.).abs())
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
    let baseline = run::read(&dir.join("baseline"), &run::Solve::default())?;
    let base = quantities(baseline, MU, H);
    if base
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.)
    {
        return Err("invalid UQ baseline quantities".into());
    }
    let snapshot = run::q12_snapshot()?;
    let (_, gci, _, order) = grid(snapshot.map(|sample| sample.fy));
    let gci = gci.ok_or("undefined Q-12 force GCI")?;
    let tolerance = 1e-6;
    for (name, value, reference) in [
        ("Fy", baseline.fy, snapshot[0].fy),
        ("I_wire", baseline.current, snapshot[0].current),
    ] {
        if (value / reference - 1.).abs() > tolerance {
            return Err(format!(
                "baseline differs from run-r1 in {name} by more than {tolerance} relative"
            )
            .into());
        }
    }
    let mut response = [[Quadratic {
        linear: 0.,
        square: 0.,
    }; 4]; 3];
    let mut identity = [0_f64; 4];
    if !baseline.settled() {
        return Err("unsettled UQ baseline".into());
    }
    for (j, (name, key, nominal, lo, hi)) in INPUTS.into_iter().enumerate() {
        let lower = run::read(&dir.join(format!("{name}_lo")), &run::uq_setup(key, lo))?;
        let upper = run::read(&dir.join(format!("{name}_hi")), &run::uq_setup(key, hi))?;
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
        if a.into_iter().chain(b).any(|v| !v.is_finite() || v <= 0.) {
            return Err("invalid UQ response quantity".into());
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
                for (max, deviation) in identity
                    .iter_mut()
                    .zip(mobility_deviations(base, values, input))
                {
                    *max = max.max(deviation);
                }
            }
        }
    }
    let mut entries = Vec::new();
    let mut report=String::from("| Quantity | Verdict | Mean | MC input SD | RSS input SD | MC/RSS discrepancy | SD incl. GCI | RSS SD incl. GCI | Widened 95% interval | Mobility identity deviation |\n|---|---|---:|---:|---:|---:|---:|---:|---|---:|\n");
    let mut verdict = "PASS";
    for (k, name) in ["Fy", "I_wire", "K"].into_iter().enumerate() {
        let m = propagate(base[k], response[k], gci);
        let finding = identity[k] > 0.005;
        let line = uq_verdict(m.discrepancy);
        if line == "FAIL" {
            verdict = "FAIL";
        }
        let (mean, sd, rss, interval, discrepancy, u_num) =
            (m.mean, m.sd, m.rss, m.interval, m.discrepancy, m.u_num);
        let Propagation {
            sd_input,
            rss_input,
            ..
        } = m;
        writeln!(
            report,
            "| {name} | {line} | {mean:.7e} | {sd_input:.7e} | {rss_input:.7e} | {:.3}% | {sd:.7e} | {rss:.7e} | [{:.7e}, {:.7e}] | {:.3}%{} |",
            100. * discrepancy,
            interval[0],
            interval[1],
            100. * identity[k],
            if finding { " (finding)" } else { "" }
        )?;
        entries.push(format!("{{\"quantity\": \"{name}\", \"verdict\": \"{line}\", \"mean\": {mean}, \"sd\": {sd}, \"rss_sd\": {rss}, \"sd_input\": {sd_input}, \"rss_sd_input\": {rss_input}, \"rss_discrepancy\": {discrepancy}, \"interval_95\": {interval:?}, \"u_num\": {u_num}, \"mobility_identity_deviation\": {}, \"mobility_identity_finding\": {finding}}}",identity[k]));
    }
    let inverse = identity[3];
    let finding = inverse > 0.005;
    let negative_order = order.is_some_and(|p| p < 0.);
    let order = order.map_or("null".into(), |p| p.to_string());
    entries.push(format!("{{\"quantity\": \"Fy/I_wire\", \"mobility_identity_deviation\": {inverse}, \"mobility_identity_finding\": {finding}}}"));
    writeln!(
        report,
        "\nInverse-mobility Fy/I_wire deviation {:.3}%{}.",
        100. * inverse,
        if finding { " (finding)" } else { "" }
    )?;
    writeln!(
        report,
        "\nRun-r1 force GCI {gci:.5}, apparent order {order}{}.",
        if negative_order {
            " (negative-order finding)"
        } else {
            ""
        }
    )?;
    report += "\nAdditive quadratic responses neglect interactions. The MC/RSS gate compares the input-only standard deviations.\n";
    Ok((entries, report, verdict))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_gaps_must_pass_the_gate() {
        for left in ["PASS", "INCONCLUSIVE", "FAIL"] {
            for right in ["PASS", "INCONCLUSIVE", "FAIL"] {
                let expected = match (left, right) {
                    ("PASS", "PASS") => "PASS",
                    ("FAIL", _) | (_, "FAIL") => "FAIL",
                    _ => "INCONCLUSIVE",
                };
                let verdict = validation_verdict([left, right]);
                assert_eq!(verdict, expected);
                assert_eq!(
                    gate(verdict),
                    if expected == "PASS" { "PASS" } else { "FAIL" }
                );
            }
        }
    }

    #[test]
    fn constant_k_and_inverse_force_to_current_pass_mobility_check() {
        let nominal = Sample {
            fx: 0.,
            fy: 2.,
            current: 0.5,
            settle_i: 0.,
            settle_q: 0.,
        };
        let base = quantities(nominal, MU, H);
        for mu in [MU_LO, MU_HI] {
            let sample = Sample {
                current: nominal.current * mu / MU,
                ..nominal
            };
            let values = quantities(sample, mu, H);
            assert!(mobility_deviations(base, values, mu)
                .into_iter()
                .all(|d| d < 1e-12));
            let incorrect = [values[0], values[1], base[2] * MU / mu];
            assert!(mobility_deviations(base, incorrect, mu)[2] > 0.005);
        }
    }

    #[test]
    fn numerical_uncertainty_cannot_mask_failed_sd_gate() {
        let mut response = [Quadratic {
            linear: 0.,
            square: 0.,
        }; 4];
        response[1] = Quadratic {
            linear: 1. / 0.03,
            square: 650.,
        };
        let input = propagate(100., response, 0.);
        let widened = propagate(100., response, 0.02);
        assert!(sd_discrepancy(widened.sd, widened.rss) < 0.2);
        assert_eq!(widened.discrepancy, input.discrepancy);
        assert_eq!(uq_verdict(widened.discrepancy), "FAIL");
        assert_eq!(uq_verdict(0.2), "PASS");
        assert_eq!(
            widened.interval,
            [input.interval[0] - 4., input.interval[1] + 4.]
        );
    }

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
