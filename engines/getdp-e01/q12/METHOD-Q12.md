# Q-12 method

Model-only electrical comparison for `V12_ff_H1143_e40k_r4` using GetDP 3.5.0 and Gmsh 4.15.2. The [frozen decision rule](PREREGISTRATION.md) governs the verdict. Forces and currents are per metre of depth for the upper half domain.

The Laplace field initializes the Q-01 Poisson and drift solve. It uses P1 elements, the Q-01 SUPG discretization with the wire-adjacent mesh size, and 600 backward-Euler steps at 0.0001 s. The settle check uses the range across the final 60 step intervals divided by the absolute final value for each of weak wire current and integrated charge.

Voltage is fixed at the wire and plate. The openings and symmetry line have homogeneous natural Neumann potential conditions. Charge is prescribed on the wire. The plate is a drift outflow, and the openings admit no incoming continuum electrical drift since the normal field there is zero. OpenFOAM fixes inlet charge at zero, which supplies no incoming electrical drift under that potential condition. The Q-01 weak form uses the domain and electrode groups directly, with no explicit Outflow, Right, Top, or SymmetryEdge term. Flow advection and the OpenFOAM diffusivity are omitted as specified by the preregistration.

The runner posts the volume force and final P1 triangle fields from the same in-memory coupled solution. GetDP 3.5.0 rejected `Trace` in post-processing during a coarse diagnostic. The runner therefore integrates the boundary terms in Python from the exact adjacent triangle gradient and the linear charge trace, using four Gauss points per first-order mesh edge. Normals point out of the fluid and are constant along each mesh edge, including each chord of the wire. The wire boundary current is the negative of its outward current. The scorer uses Q-01's weak volume wire current for the current prerequisite and the ratio. The force statistic also supplies the numerator of the ratio. Relative refinement change, oscillatory spread, and GCI are normalized by the absolute finest Fy. No physics, boundary conditions, or solver step size were adjusted to fit the reference.

## Scope limit (from the preregistration)

GetDP has no flow solver. It checks the **electrical force accounting** (the Coulomb force on the fluid and
its reaction, -F on the electrodes) that feeds the F-2 control volume. It cannot compute the opening
pressure + momentum-flux thrust `thrust_free_fan_x`, so a PASS here does **not** independently confirm the
sign of the streamwise free-fan thrust; that sign stays supported by the control-volume identity tests
(`be02c4d`) and REVIEW.md only.
