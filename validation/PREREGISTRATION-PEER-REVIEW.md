# Q-12 peer-review closure: published-data validation (V-MB13) and UQ (pre-registered)

**Written:** Thursday 26 Nov 2026, ~6:30 PM PST, by Grok Bot, before any GetDP result exists for the
validation geometry and before any UQ perturbation run. Authorization: James t1433u ("Work on q-12 until it
passes peer review"), gate t1425u. Frozen at the commit that adds this file. **No push, no PR.**

## A. Published-data validation case V-MB13

**Source (opened, open-access copy):** Masuyama K., Barrett S.R.H. (2013) "On the performance of
electrohydrodynamic propulsion", Proc. R. Soc. A 469: 20120623, DOI 10.1098/rspa.2012.0623.
Copy: `validation/sources/masuyama_barrett2013_fenix.pdf` (Técnico Lisboa course mirror;
sha256 9c4cb27e92e85c29d0d21960e281cc5335ca76f75807f2b42092d1804ff058a8). No Sci-Hub/LibGen.

**Experiment (paper section 3):** single-stage positive corona, 32 AWG tinned-copper wire emitter
(diameter 0.2019 mm, r_w = 1.0095e-4 m), Al 6061 tube collector OD 6.35 mm (r_c = 3.175e-3 m), electrodes
parallel, 40 cm long, gap d measured from the emitter to the top point of the collector surface
(centre distance = d + r_c). Thrust from an Ohaus Scout Pro balance (0.01 g); stated typical relative errors:
voltage 3.0%, current 12.5%, thrust 0.004%; inverse ion mobility +-15% from unknown humidity
(Tyndall & Grindley bounds mu_dry = 2.155e-4, mu_sat = 1.598e-4 m^2/(V s)). Humidity was not reported.

**Measured data used:** figure 9a (thrust vs current, positive SS), series **d = 9 cm and d = 15 cm**
(the two published series that bracket the Q-12 gap H = 11.43 cm; d = 4 cm is reported, not scored).
Figure 8a positive-polarity voltage for F = 10 mN gives each gap's operating voltage V_d.
Data are extracted exactly from the PDF vector paths (markers by series colour; axes calibrated from
tick marks), not by hand. Extraction code is Rust (std only).

**Measured statistic D_d:** the paper's own method: bilinear fit of F vs I with the break chosen to minimise
the total squared residual of two least-squares lines (each with >= 3 points); D_d = first-regime gradient
a1 (N/A). u_D (relative, standard) = sqrt(u_fit^2 + (0.125)^2), u_fit = slope standard error / a1.
(The 12.5% current error is treated as a 1-sigma calibration error on all currents in a series.)

**Model (GetDP 3.5.0 + Gmsh 4.15.2, same `unipolar.pro` formulation as Q-01/Q-12, no flow):** 2-D planar
cross-section per metre: wire (V_d) at the origin, grounded tube centre at (0, d + r_c), outer circular
boundary radius R = 1.0 m centred on the wire, V = 0 (grounded surroundings), drift outflow on the tube and
the outer boundary. mu = 1.8e-4 (same as Q-12). Charge prescribed on the wire; rho_w is set by at most
4 secant iterations on the coarsest mesh so that the per-metre emitter current equals
I_t = 0.010 N / D_d / 0.40 m within 10% (the 10 mN operating point of fig. 8), then held fixed on all meshes.
Three meshes, refinement ratio 2, 600 backward-Euler steps (same settle check as Q-12; if not settled,
steps are doubled once). Model statistic S_d = F_vol,y / I_wire (N/A) on the finest mesh or the Richardson
value when monotone with p > 0.5. u_num = GCI_fine (Fs = 1.25), taken as a standard uncertainty.
u_input: mobility uniform on [1.598e-4, 2.155e-4] (S scales exactly as 1/mu at fixed I, see B), so
u_mu = sd of 1/mu over that interval divided by 1/1.8e-4; plus V_d +-3% and outer-radius sensitivity
(R = 0.6 m run on the medium mesh, |dS/S| taken as a rectangular half-width).

**Decision (ASME V&V 20-2009 style):** E_d = (S_d - D_d)/D_d; u_val,d = sqrt(u_num^2 + u_input^2 + u_D^2).
**PASS** iff |E_d| <= 2 u_val,d for **both** d = 9 cm and d = 15 cm, and the prerequisites hold
(meshes settled, finest-two change <= 2%, current within 10% of I_t). Prerequisite failure ->
INCONCLUSIVE (counts as FAIL for the gate). Any |E_d| > 2 u_val,d -> **FAIL**; it is not re-tuned.
The model error interval delta_model = E_d +- 2 u_val,d is reported either way.
Known risk stated in advance: the paper reports thrust above the 1-D theory for d > 11 cm.
Limitations stated in advance: 2-D (40 cm electrodes, end effects ignored), no induced-flow drag on the
frame, positive ions only, no back-corona (first regime only).

## B. Uncertainty quantification for the Q-12 result

Quantities: F_y (N/m), I_wire (A/m) and K = F_y/(I_wire H/mu) on V12_ff_H1143.
Inputs (standard uncertainty): mu uniform [1.598e-4, 2.155e-4]; V = 12 kV, normal 3%; H = 0.1143 m,
uniform +-1 mm; rho_w (sets current) normal 12.5%. Propagation: GetDP one-at-a-time runs on mesh f1
at mu in {1.598e-4, 2.155e-4}, V and rho_w at +-5%, H at +-1 mm (8 runs, same deck otherwise), fitted
per-input quadratic response, Monte Carlo 200 000 samples (fixed seed, Rust std-only PRNG), cross-checked
against first-order RSS. Numerical uncertainty u_num = GCI_fine from run-r1 added in quadrature.
Reported: mean, sd, and 95% interval (2.5/97.5 percentiles, widened by 2 u_num). Interactions are
neglected (stated limitation); if the MC and RSS sd differ by more than 20% the UQ line is FAIL.
Identity test expected in advance: F_y independent of mu and I proportional to mu (D neglected), so
K proportional to 1/mu; a deviation > 0.5% is reported as a finding.

## C. Pinned versions and tests
OpenFOAM v2412 (case headers), Gmsh 4.15.2, GetDP 3.5.0 with binary sha256, rustc/cargo versions, git
commits, sources sha256. Rust unit tests for extraction, fitting, GCI, UQ propagation; existing Python tests stay.

## D. Review
Codex reviews each fix round; Claude does one final review; if Claude flags issues, Claude re-reviews the
fix rounds until it passes. Model-only Q-12 stays labelled model-only; V-MB13 is the validation evidence.
