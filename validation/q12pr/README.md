# Q-12 peer-review runner

Run from the checkout root. The runner uses Rust 1.89 or later, Poppler
`pdftocairo`, `sha256sum`, and the pinned Gmsh and GetDP binaries. Cargo
builds with the standard library only.

Pinned paths: Gmsh 4.15.2 and GetDP 3.5.0 are expected at the absolute paths
in `GMSH` and `GETDP` (`src/run.rs`), and their SHA-256 values are frozen in
`TOOLS` and `validation/VERSIONS.md`. To run elsewhere, install those exact
versions, edit the two paths, and keep the hashes (a different binary is
refused). `q12pr versions` also reads an OpenFOAM field header (default
`/workspace/fan-q12/case/40000/V`, override with `Q12_OPENFOAM_FIELD`).

```sh
export RUSTUP_TOOLCHAIN=1.89.0
export CARGO_TARGET_DIR="$PWD/validation/q12pr/target"
cargo build --offline --release --manifest-path validation/q12pr/Cargo.toml
q12pr="$CARGO_TARGET_DIR/release/q12pr"
"$q12pr" extract
"$q12pr" fit
"$q12pr" versions
"$q12pr" estimate
"$q12pr" smoke
```

For a clean checkout, put the hash-pinned paper in `validation/sources` before
running `extract` or `cargo test`. The extraction regression uses Poppler's
`pdftocairo` against both scored Fig. 9a series and the Fig. 8a data.

```sh
mkdir -p validation/sources
curl -fL https://fenix.tecnico.ulisboa.pt/downloadFile/3779579675493/hydrodynamicpinetrees.pdf \
  -o validation/sources/masuyama_barrett2013_fenix.pdf
echo '9c4cb27e92e85c29d0d21960e281cc5335ca76f75807f2b42092d1804ff058a8  validation/sources/masuyama_barrett2013_fenix.pdf' | sha256sum -c -
cargo test --offline --manifest-path validation/q12pr/Cargo.toml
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
cases. Resume reuses completed solves after checking setup and fingerprints.
For legacy solves it checks the staged GetDP decks, solver command logs and
the reviewed geometry and tool hashes. An incompatible completion marker
stops resume with a diagnostic and preserves the existing outputs. A solve
that misses settling restarts once at 1,200 steps. Only settled calibration
trials contribute residuals. Resume and scoring replay the calibration chain
to verify the selected charge. An unsettled trial or exhausted calibration
gives an inconclusive result.

The frozen rules leave the voltage sensitivity method unspecified. The runner
uses ±3% voltage at fixed calibrated charge on the medium mesh and treats the
central half-change as a standard uncertainty. V-MB13 scores undefined
GCI as inconclusive and reports negative apparent order as a convergence
finding. UQ recomputes relative force GCI from the three locked run-r1 meshes,
combines it with each baseline quantity's propagated standard deviations in
quadrature, and widens each empirical percentile endpoint by twice the
absolute numerical uncertainty. The 20% MC/RSS gate compares the input-only
standard deviations. The UQ reports label the preregistration mobility erratum
and check constant K and inverse-mobility force per wire current at fixed H.

The Fig. 9a glyphs are extracted in the plotted units of mN and mA. Their ratio
is numerically N/A. The Fig. 8a point at 9 cm gives 10 mN divided by about
0.020 mA, or about 497 N/A. The expected 0.4–0.5 scale corresponds to N/mA.
