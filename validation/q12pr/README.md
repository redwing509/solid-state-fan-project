# Q-12 peer-review runner

Run from the checkout root. The runner uses Rust 1.89 or later, Poppler
`pdftocairo`, `sha256sum`, and the pinned Gmsh and GetDP binaries. Cargo
builds with the standard library only.

```sh
export RUSTUP_TOOLCHAIN=1.89.0
cargo build --offline --release --manifest-path validation/q12pr/Cargo.toml
q12pr=validation/q12pr/target/release/q12pr
"$q12pr" extract
"$q12pr" fit
"$q12pr" versions
"$q12pr" estimate
"$q12pr" smoke
```

The estimate command generates meshes only and scales runtimes from Q-12
run-r1. Smoke runs stop after 20 steps and live under `validation/runs/smoke`.
The following commands start the full campaign.

```sh
"$q12pr" run-vmb13 --d 9
"$q12pr" run-vmb13 --d 9 --mesh f0p5 --R 0.6
"$q12pr" run-vmb13 --d 15
"$q12pr" run-vmb13 --d 15 --mesh f0p5 --R 0.6
"$q12pr" run-uq
"$q12pr" score-vmb13
"$q12pr" score-uq
```

A full nominal V-MB13 invocation runs all three meshes and the two voltage
sensitivity solves. Each gap directory has one lock and one coarse charge
calibration shared by all its meshes. Each UQ run holds one lock for the nine
cases. Completed solves are skipped on rerun. A solve that misses settling
restarts once at 1,200 steps. An exhausted calibration leaves its trials and
current residual in the case directory for an inconclusive score.

The frozen rules leave the voltage sensitivity method unspecified. The runner
uses ±3% voltage at fixed calibrated charge on the medium mesh and treats the
central half-change as a standard uncertainty. V-MB13 scores undefined
GCI as inconclusive. UQ applies run-r1 relative force GCI to each baseline
quantity, combines standard deviations in quadrature, and widens each
empirical percentile endpoint by twice the absolute numerical uncertainty.
The UQ report shows the frozen inverse-mobility test for K. The equation for K
instead implies constant K when force is constant and current is proportional
to mobility.

The Fig. 9a glyphs are extracted in the plotted units of mN and mA. Their ratio
is numerically N/A. The Fig. 8a point at 9 cm gives 10 mN divided by about
0.020 mA, or about 497 N/A. The expected 0.4–0.5 scale corresponds to N/mA.
