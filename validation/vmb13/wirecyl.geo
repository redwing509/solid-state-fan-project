DefineConstant[d = 0.09, R_out = 1.0, lc_factor = 1];
rw = 1.0095e-4;
rc = 3.175e-3;
yc = d + rc;
lc_w = 0.05 * rw * lc_factor;
lc_c = 0.05 * rc * lc_factor;
lc_far = 0.035 * lc_factor;

Point(1) = {0, 0, 0, lc_w};
Point(2) = {0, yc, 0, lc_c};
For k In {0:2}
  If (k == 0)
    r = rw; y = 0; lc = lc_w;
  ElseIf (k == 1)
    r = rc; y = yc; lc = lc_c;
  Else
    r = R_out; y = 0; lc = lc_far;
  EndIf
  For j In {0:3}
    Point(10 + 4*k + j) = {r*Cos(j*Pi/2), y+r*Sin(j*Pi/2), 0, lc};
  EndFor
  For j In {0:3}
    Circle(10 + 4*k + j) = {10+4*k+j, 1+(k==1), 10+4*k+(j+1)%4};
  EndFor
  Curve Loop(k+1) = {10+4*k:13+4*k};
EndFor
Plane Surface(1) = {3, 1, 2};
Physical Curve(1) = {10:13};
Physical Curve(2) = {14:17};
Physical Curve(3) = {18:21};
Physical Surface(6) = {1};

Field[1] = Distance;
Field[1].PointsList = {1};
Field[2] = MathEval;
Field[2].F = Sprintf("Min(%g, %g + %g*Max(0,F1-%g))", lc_far, lc_w, 0.12*lc_factor, 1.5*rw);
Field[3] = Distance;
Field[3].PointsList = {2};
Field[4] = MathEval;
Field[4].F = Sprintf("Min(%g, %g + %g*Max(0,F3-%g))", lc_far, lc_c, 0.12*lc_factor, 1.1*rc);
Field[5] = Min;
Field[5].FieldsList = {2,4};
Background Field = 5;
Mesh.MeshSizeExtendFromBoundary = 0;
Mesh.Algorithm = 6;
Mesh.ElementOrder = 1;
Mesh.MaxNumThreads2D = 1;
