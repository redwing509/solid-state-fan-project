// V12 free-fan half domain in metres, with unit extrusion depth.
If (!Exists(lc_factor))
  lc_factor = 1;
EndIf
rw = 0.001;
If (!Exists(H))
  H = 0.1143;
EndIf
xmin = -0.2286;
xmax = 0.2286;
lc_w = 5e-5 * lc_factor;
lc_far = 4e-3 * lc_factor;

Point(1) = {0, 0, 0, lc_w};
Point(2) = {-rw, 0, 0, lc_w};
Point(3) = {0, rw, 0, lc_w};
Point(4) = {rw, 0, 0, lc_w};
Point(5) = {xmax, 0, 0, lc_far};
Point(6) = {xmax, H, 0, lc_far};
Point(7) = {xmin, H, 0, lc_far};
Point(8) = {xmin, 0, 0, lc_far};

Circle(1) = {2, 1, 3};
Circle(2) = {3, 1, 4};
Line(3) = {4, 5};
Line(4) = {5, 6};
Line(5) = {6, 7};
Line(6) = {7, 8};
Line(7) = {8, 2};

Curve Loop(1) = {1, 2, 3, 4, 5, 6, 7};
Plane Surface(1) = {1};
Physical Line(1) = {1, 2};
Physical Line(2) = {5};
Physical Line(3) = {6};
Physical Line(4) = {4};
Physical Line(5) = {3, 7};
Physical Surface(6) = {1};

// Keep the smallest cells around the wire and grade out to the duct mesh.
Field[1] = Distance;
Field[1].PointsList = {1};
Field[2] = Threshold;
Field[2].InField = 1;
Field[2].SizeMin = lc_w;
Field[2].SizeMax = lc_far;
Field[2].DistMin = 1.5 * rw;
Field[2].DistMax = 0.02;
Background Field = 2;
Mesh.MeshSizeExtendFromBoundary = 0;
Mesh.Algorithm = 6;
Mesh.ElementOrder = 1;
Mesh.MaxNumThreads2D = 1;
