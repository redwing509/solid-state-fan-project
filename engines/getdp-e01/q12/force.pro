// Boundary quadrature uses these final triangle fields in boundary_force.py.
PostProcessing {
  { Name Coulomb; NameOfFormulation Unipolar;
    Quantity {
      { Name F_vol; Value {
          Integral { [ -{r} * {d v} ]; In Domain; Jacobian Vol; Integration I1; }
        }
      }
      { Name field; Value { Term { [ -{d v} ]; In Domain; Jacobian Vol; } } }
      { Name charge; Value { Term { [ {r} ]; In Domain; Jacobian Vol; } } }
    }
  }
}
PostOperation {
  { Name Force; NameOfPostProcessing Coulomb;
    LastTimeStepOnly 1;
    Operation {
      Print[ F_vol[Domain], OnGlobal, Format Table, File "F_vol.dat" ];
      Print[ field, OnElementsOf Domain, Format Table, File "force_field.dat" ];
      Print[ charge, OnElementsOf Domain, Format Table, File "force_charge.dat" ];
    }
  }
}
