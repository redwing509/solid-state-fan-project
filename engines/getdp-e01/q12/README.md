# Q-12 free-fan electrical force check

See the [frozen decision rule](PREREGISTRATION.md) and [method note](METHOD-Q12.md).
From this directory, generate and score a new three-level snapshot with:

```sh
OUT=results/new-run ./run_q12.sh
python3 check_q12.py results/new-run
```

The default factor list is `1 0.5 0.25`. Pass the same results directory to the runner and scorer. The scorer writes `Q12_SUMMARY.json` and `Q12_SUMMARY.md` there. Use a separate `OUT` for fresh runs to preserve the audited snapshot in the default directory, `results/run-r1`.

While holding the snapshot and level locks, the scorer verifies the historical files against the [acceptance manifest](../../../validation/ACCEPTED-ARTIFACTS.md). For fresh runs, the runner records each factor and the hashes of the staged deck, solver binaries, mesh, and scoring files in `run_provenance.json`. A fresh snapshot can be built across multiple `FACTORS` invocations with matching deck and tool fingerprints. Scoring requires three distinct mesh hashes and increasing exported node counts. Missing provenance or a mix of audited and fresh levels yields INCONCLUSIVE.

Geometry tests use the OpenFOAM case copy at `/workspace/fan-q12/case` by default, with `Q12_FOAM_CASE` available as an override.
