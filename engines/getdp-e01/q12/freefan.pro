DefineConstant[V0 = 12000, rho_a = 4.465e-5, mu_ion = 1.8e-4, H = 0.1143, n_steps = 600];
eps0 = 8.854e-12;
rw = 0.001;
DefineConstant[lc_factor = 1, use_v_init = 0];
h_mesh = 5e-5 * lc_factor;
inv_dt = 1e4;
mon_r1 = 2 * rw;
mon_r2 = 8 * rw;
probe_x = 0;
probe_y = H / 2;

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
  Collector = Region[2];
  Inlet = Region[3];
  Outlet = Region[4];
  SymmetryEdge = Region[5];
  Outflow = Region[{2, 3, 4}];
  Domain = Region[6];
}
Include "../unipolar.pro";
Include "force.pro";
