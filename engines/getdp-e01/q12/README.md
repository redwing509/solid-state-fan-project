# Q-12 free-fan electrical force check

See the [frozen decision rule](PREREGISTRATION.md) and [method note](METHOD-Q12.md).
From this directory, run the coarse pipeline and generate the report with:

```sh
FACTORS=1 ./run_q12.sh
python3 check_q12.py
```

The default factor list is `1 0.5 0.25`. Set `OUT` to change the results directory, and pass that same directory to the scorer. The scorer writes `Q12_SUMMARY.json` and `Q12_SUMMARY.md` there. Geometry tests use the OpenFOAM case copy at `/workspace/fan-q12/case` by default, with `Q12_FOAM_CASE` available as an override.
