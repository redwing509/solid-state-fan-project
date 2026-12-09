DefineConstant[d = 0.09, V0 = 23e3, rho_a = 4.465e-5, mu_ion = 1.8e-4,
               R_out = 1.0, lc_factor = 1, n_steps = 600, use_v_init = 0];
eps0 = 8.854e-12;
rw = 1.0095e-4;
h_mesh = 0.05 * rw * lc_factor;
inv_dt = 1e4;
mon_r1 = 2 * rw;
mon_r2 = 8 * rw;
probe_x = 0;
probe_y = d / 2;

Function {
  If (use_v_init)
    GmshRead["v_init.pos"];
    V_laplace[] = ScalarField[XYZ[]]{1};
  Else
    V_laplace[] = 0.;
  EndIf
}
Group {
  Emitter = Region[1];
  Collector = Region[{2, 3}];
  Outflow = Region[{2, 3}];
  Domain = Region[6];
}
Include "../../engines/getdp-e01/unipolar.pro";
Include "../../engines/getdp-e01/q12/force.pro";
