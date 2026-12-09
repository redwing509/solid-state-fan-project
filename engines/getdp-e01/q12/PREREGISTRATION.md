# Q-12 — GetDP third-method Coulomb force check, free-fan case (pre-registered)

**Written:** Thursday 26 Nov 2026, ~10:45 AM PST, before any GetDP force result for this case exists.
**Authorization:** James standing rules t1229u / t1223u (third-model verification build queue, row Q-12).
**Model-only.** Not experimental validation. PUSH=0. No Fan PR. No merge.

## Case and why

`V12_ff_H1143_e40k_r4` (vps3 e40k set, OpenFOAM v2412 `electrostaticSimpleFoam`, analysed Time 40000),
which is the same geometry/BCs as the base free-fan case `V12_ff_r4` (Time 20000, same I_wire and Fy to 4 digits).

- The F-2/F-03 thrust-sign result (fix `be02c4d`, REVIEW.md 21 Nov, e40k extract 24 Nov) lives only in the
  free-fan r4/e40k cases. The Q-01 case (Nov 1 E8 wire-plate, 7540 V, rw 39.5 um) has no flow, no opening
  terms and no extractor force accounting, so it cannot carry a Q-12 comparison.
- V12 / H = 0.1143 m is the lowest-space-charge free-fan case (closest to the regime Q-01 validated), it is the
  unmodified r4 template geometry, and it appears in both the base r4 and the e40k sets.

Domain (from the case `system/blockMeshDict`, half domain, symmetry at y = 0): wire radius 1 mm at the origin,
V = 12000 V, injected rho_q = 4.465e-5 C/m^3 (fixed); plate y = 0.1143 m, V = 0; inlet x = -0.2286 m and
outlet x = +0.2286 m with zeroGradient V; mu = 1.8e-4 m^2/(V s); eps0 = 8.854e-12 F/m. 2-D, per metre depth.
OpenFOAM extrusion depth 0.01 m is divided out.

## Existing methods (references, frozen here)

From `fan-e40k-extract-20261124T0600PST/SUMMARY.json` (extractor `extract_F03_host.py`, thrust-sign fixed):

| quantity | value |
|---|---|
| I_wire (half domain) | 2.2987955e-07 A per 0.01 m = **2.2987955e-05 A/m** |
| M1 extractor Coulomb force on fluid, gap direction `force_rhoqE_y` | **+1.4402296e-02 N/m** |
| M1 extractor streamwise Coulomb `force_rhoqE_x` | +1.2244219e-07 N/m (|Fx/Fy| = 8.5e-6) |
| M1 extractor opening-term thrust on body `thrust_free_fan_x` | -6.3968787e-05 N/m (flow quantity) |
| M2 analytic estimate F ~ I d / mu, d = H | **+1.4597352e-02 N/m** (Fy / estimate = 0.98663) |

## Third method (GetDP 3.5.0 + Gmsh 4.15.2)

Same coupled Poisson + unipolar drift formulation as Q-01 (`../unipolar.pro`, backward-Euler pseudo-time,
SUPG), on this case's domain and BCs, no flow (ion drift ~20 m/s vs flow ~0.02 m/s; OpenFOAM Dq = 1e-5 m^2/s
is neglected, Peclet ~1e5). From the final GetDP field solution:

- **F_vol** = integral over the fluid of rho E (x and y), N/m. Primary statistic.
- **F_MST** = closed-boundary Maxwell stress integral of T.n, T = eps0 (E E - 1/2 |E|^2 I), over wire, plate,
  inlet, outlet and symmetry edge, with n outward from the fluid. Identity check on F_vol.
- **F_flux** = (1/mu) * boundary integral of y (J.n), J = rho mu E (identity int J_y dA = boundary sum of
  y J.n when div J = 0). Identity check that explains the 0.987 ratio.
- **I_wire** by the Q-01 weak volume-weight method (and contour where available).

Mesh levels: lc_factor 1, 0.5, 0.25 (refinement ratio 2), same step count/pseudo-time rule as Q-01
(600 steps, dt 1e-4 s, settle check over the last 10% of steps).

## Decision rule (frozen before any force number)

Let F_y,f be F_vol,y on the finest mesh, F_y,R the Richardson value from the three meshes if the three are
monotone with observed order p > 0.5 (otherwise F_y,R is not used and the finest value is the statistic).

Prerequisites (any failing -> **INCONCLUSIVE**, not FAIL):
1. All three meshes complete and settled (last-10% change of I_vol and Q <= 0.5%).
2. GetDP I_wire on the finest mesh within 5% of OpenFOAM 2.2987955e-05 A/m (same electrical solution).
3. Refinement: finest-two relative change in F_y <= 2%, and GCI_fine (Fs = 1.25) <= 5% when p is defined;
   if oscillatory, the max spread of the three meshes <= 3%.
4. Identities on the finest mesh: |F_flux,y - F_vol,y| / |F_vol,y| <= 2% and
   |F_MST,y - F_vol,y| / |F_vol,y| <= 5%.

Scored criteria:
- **Sign:** F_vol,y > 0 (toward the collector plate) on every mesh, matching M1 and M2. A sign mismatch on the
  finest mesh with prerequisites met is **FAIL**.
- **Magnitude:** the statistic within **5%** of M1 (1.4402296e-02 N/m) **and** within **5%** of M2
  (1.4597352e-02 N/m). Prerequisites met and either band missed -> **FAIL**.
- **Ratio identity:** F_y / (I_getdp H / mu) within 2% of the OpenFOAM ratio 0.98663 (reported; a miss with all
  else passing is noted, verdict stays PASS only if this also holds).
- **Streamwise:** |F_vol,x| / F_vol,y <= 1e-3 on the finest mesh (geometry is x-symmetric; without flow the
  streamwise Coulomb force is zero up to discretisation). Consistent with M1's 8.5e-6. The sign of F_x is not
  scored (below resolution, set by flow advection in OpenFOAM).

**PASS** = prerequisites 1-4 met and sign, magnitude, ratio and streamwise criteria all met.

## Scope limit (stated before results)

GetDP has no flow solver. It checks the **electrical force accounting** (the Coulomb force on the fluid and
its reaction, -F on the electrodes) that feeds the F-2 control volume. It cannot compute the opening
pressure + momentum-flux thrust `thrust_free_fan_x`, so a PASS here does **not** independently confirm the
sign of the streamwise free-fan thrust; that sign stays supported by the control-volume identity tests
(`be02c4d`) and REVIEW.md only.
