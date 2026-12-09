#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
GMSH=${GMSH:-/workspace/fan-third-engine/opt/gmsh-4.15.2-Linux64/bin/gmsh}
GETDP=${GETDP:-/workspace/fan-third-engine/opt/getdp-3.5.0-Linux64/bin/getdp}
GMSH=$(realpath "$(command -v -- "$GMSH")")
GETDP=$(realpath "$(command -v -- "$GETDP")")
FACTORS=${FACTORS:-"1 0.5 0.25"}
OUT=${OUT:-"$ROOT/results/run-r1"}
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
export OMP_NUM_THREADS=${GETDP_THREADS:-3} OPENBLAS_NUM_THREADS=${GETDP_THREADS:-3} MKL_NUM_THREADS=${GETDP_THREADS:-3}

exec 8>"$OUT/.snapshot.lock"
flock -n 8

for factor in $FACTORS; do
  case "$factor" in
    1|0.5|0.25) ;;
    *) echo "Unsupported factor: $factor" >&2; exit 1 ;;
  esac
  dest="$OUT/ff_f${factor/./p}"
  mkdir -p "$dest"
  (
    cd "$dest"
    flock -n 9
    start=$SECONDS
    rm -f -- run_provenance.json run_complete case.geo case.pro unipolar.pro force.pro boundary_force.py \
      v_init.pos case.msh case.pre case.res \
      monitor_{I,Q}.dat {I_emitter,I_collector,Q_rho,I_vol}.dat {v,e,r}_probe.dat \
      v_laplace_probe.dat {v,e,r,I}_r{002,005,01,02,05}.dat \
      F_vol.dat force_{field,charge}.dat I_wire_boundary.dat \
      {F_MST,I_boundary,F_flux_y}{,_{1..5}}.dat
    sed 's|Include "../unipolar.pro"|Include "unipolar.pro"|' "$ROOT/freefan.pro" > case.pro
    cp "$ROOT/../unipolar.pro" unipolar.pro
    cp "$ROOT/force.pro" "$ROOT/boundary_force.py" .
    cp "$ROOT/freefan.geo" case.geo
    inputs=$(PYTHONPATH="$ROOT" python3 -c '
import json, sys
from pathlib import Path
from check_q12 import run_inputs
print(json.dumps(run_inputs(Path.cwd(), *sys.argv[1:])))
' "$GMSH" "$GETDP")
    nice -n 19 "$GMSH" -nt 1 -2 -format msh2 -setnumber lc_factor "$factor" \
      case.geo -o case.msh > gmsh.log 2>&1
    rg 'nodes.*elements' gmsh.log > mesh_info.txt
    cat mesh_info.txt
    mesh_hash=$(sha256sum case.msh)
    nice -n 19 "$GETDP" case.pro -msh case.msh -setnumber lc_factor "$factor" \
      -solve Laplace -pos LaplaceMap > laplace.log 2>&1
    test -s v_init.pos
    nice -n 19 "$GETDP" case.pro -msh case.msh -setnumber lc_factor "$factor" \
      -setnumber use_v_init 1 -solve Unipolar -pos Map Force > getdp.log 2>&1
    nice -n 19 python3 boundary_force.py
    printf '%s\n' "$((SECONDS - start))" > run_complete
    PYTHONPATH="$ROOT" python3 -c '
import json, sys
from pathlib import Path
from check_q12 import record_run
factor, gmsh, getdp, inputs, mesh_hash = sys.argv[1:]
record_run(Path.cwd(), factor, gmsh, getdp, json.loads(inputs), mesh_hash)
' "$factor" "$GMSH" "$GETDP" "$inputs" "${mesh_hash%% *}"
  ) 9>"$dest/.run.lock"
done
