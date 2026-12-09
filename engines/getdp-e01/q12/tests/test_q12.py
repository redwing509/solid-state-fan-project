import os
from pathlib import Path
import re
import sys

import pytest

Q12 = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Q12))
from check_q12 import CURRENT, LEVELS, STEPS, refinement, score, settle_change


@pytest.fixture
def good():
    return {level: dict(fx=1e-6, fy=0.0144023, mst_y=0.0144, flux_y=0.0144,
                        i_wire=CURRENT, settle_i=0, settle_q=0) for level in LEVELS}


def test_good(good):
    assert score(good)["verdict"] == "PASS"


def test_sign_flip(good):
    for mesh in good.values():
        for name in ("fy", "mst_y", "flux_y"):
            mesh[name] *= -1
    result = score(good)
    assert all(result["prerequisites"].values())
    assert not result["criteria"]["sign"]
    assert result["verdict"] == "FAIL"


def test_magnitude_miss(good):
    for mesh in good.values():
        mesh.update(fy=0.016, mst_y=0.016, flux_y=0.016)
    result = score(good)
    assert not result["criteria"]["magnitude"]
    assert result["verdict"] == "FAIL"


@pytest.mark.parametrize(("field", "value"), [
    ("settle_i", 0.0051), ("settle_q", 0.0051),
    ("flux_y", 0.015), ("mst_y", 0.016), ("i_wire", CURRENT * 0.94),
])
def test_prerequisite_miss(good, field, value):
    good["0.25"][field] = value
    assert score(good)["verdict"] == "INCONCLUSIVE"


def test_incomplete(good):
    del good["0.25"]
    assert score(good)["verdict"] == "INCONCLUSIVE"


def test_streamwise_miss(good):
    good["0.25"]["fx"] = 2e-5
    assert score(good)["verdict"] == "FAIL"


def test_ratio_miss(good):
    good["0.25"]["i_wire"] = 0.97 * CURRENT
    result = score(good)
    assert all(result["prerequisites"].values())
    assert not result["criteria"]["ratio"]
    assert result["verdict"] == "FAIL"


def test_richardson_and_gci():
    grid = refinement(1.04, 1.01, 1.0025)
    assert grid["p"] == pytest.approx(2)
    assert grid["richardson"] == pytest.approx(1)
    assert grid["gci_fine"] == pytest.approx(1.25 * 0.0025 / 1.0025)
    assert grid["passed"]


def test_oscillation_and_low_order():
    grid = refinement(1.025, 0.99, 1)
    assert grid["oscillatory"]
    assert grid["richardson"] is None
    assert not grid["passed"]
    grid = refinement(1.021, 1.01, 1)
    assert grid["p"] < 0.5
    assert grid["richardson"] is None


def test_settle_uses_last_sixty_intervals():
    assert settle_change([2] * (STEPS - 61) + [1] * 61) == 0
    assert settle_change([2] * (STEPS - 60) + [1] * 60) == 1
    assert settle_change([1] * (STEPS - 1)) == float("inf")


def test_geometry_matches_block_mesh_dict():
    case = Path(os.environ.get("Q12_FOAM_CASE", "/workspace/fan-q12/case"))
    foam = (case / "system/blockMeshDict").read_text()
    vertices = re.search(r"vertices\s*\((.*?)\);", foam, re.S)[1]
    xyz = [tuple(map(float, row.split())) for row in re.findall(r"\(([^()]*)\)", vertices)]
    scale = float(re.search(r"\bscale\s+([\d.]+)\s*;", foam)[1])
    x, y, _ = zip(*xyz)
    wire_top = xyz[7]
    assert wire_top[0] == wire_top[2] == 0
    geo = (Q12 / "freefan.geo").read_text()
    actual = {key: float(value) for key, value in
              re.findall(r"^(rw|H|xmin|xmax)\s*=\s*([^;]+);", geo, re.M)}
    assert actual == pytest.approx(dict(rw=wire_top[1] * scale, H=max(y) * scale,
                                        xmin=min(x) * scale, xmax=max(x) * scale))
