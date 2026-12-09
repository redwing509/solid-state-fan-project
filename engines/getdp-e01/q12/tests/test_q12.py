import fcntl
import hashlib
import os
from pathlib import Path
import re
import shutil
import sys

import pytest

Q12 = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Q12))
import check_q12
from check_q12 import CURRENT, LEVELS, STEPS, refinement, score, settle_change
from boundary_force import main as write_boundary_forces


@pytest.fixture
def good():
    return {level: dict(fx=1e-6, fy=0.0144023, mst_y=0.0144, flux_y=0.0144,
                        i_wire=CURRENT, settle_i=0, settle_q=0, factor=level,
                        exported_nodes=nodes, mesh_sha256=f"{nodes:064x}",
                        input_fingerprints={"audit": "run-r1"})
            for nodes, level in enumerate(LEVELS, 1)}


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


def test_oscillation():
    grid = refinement(1.025, 0.99, 1)
    assert grid["oscillatory"]
    assert grid["richardson"] is None
    assert not grid["passed"]


def test_low_order_gci_is_required(good):
    for mesh, factor in zip(good.values(), (1.021, 1.01, 1)):
        mesh["fy"] *= factor
    result = score(good)
    grid = result["refinement"]
    assert grid["p"] == pytest.approx(0.1375, abs=0.0001)
    assert grid["gci_fine"] == pytest.approx(0.125)
    assert grid["richardson"] is None
    assert not grid["passed"]
    assert result["verdict"] == "INCONCLUSIVE"


@pytest.mark.parametrize(("coarse", "medium", "order"), [
    (1 + 2 / 64, 1 + 1 / 64, 0),
])
def test_nonpositive_order(good, coarse, medium, order):
    for mesh, factor in zip(good.values(), (coarse, medium, 1)):
        mesh["fy"] = factor / 64
    result = score(good)
    grid = result["refinement"]
    assert grid["p"] == order
    assert grid["richardson"] is None
    assert grid["gci_fine"] is None
    assert grid["fine_change"] <= 0.02
    assert not grid["passed"]
    assert result["verdict"] == "INCONCLUSIVE"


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
              re.findall(r"^ *(rw|H|xmin|xmax)\s*=\s*([^;]+);", geo, re.M)}
    assert actual == pytest.approx(dict(rw=wire_top[1] * scale, H=max(y) * scale,
                                        xmin=min(x) * scale, xmax=max(x) * scale))


def test_boundary_force_tables(tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    # Fluid is [0, 3] × [0, 2] minus the unit right triangle at the wire.
    # Numbering gives the first candidate wire normal the inward orientation.
    Path("case.msh").write_text("""$MeshFormat
2.2 0 8
$EndMeshFormat
$Nodes
5
1 1 0 0
2 3 0 0
3 3 2 0
4 0 2 0
5 0 1 0
$EndNodes
$Elements
8
1 1 2 5 5 1 2
2 1 2 4 4 2 3
3 1 2 2 2 3 4
4 1 2 3 3 4 5
5 1 2 1 1 5 1
6 2 2 6 6 1 2 3
7 2 2 6 6 1 3 4
8 2 2 6 6 1 4 5
$EndElements
""")
    # GetDP triangle rows for E = (0, 2) and rho = 1 + 2y.
    Path("force_field.dat").write_text(
        "2 6 1 3 3 0 0 2 0 0 0 0 0 0 0 2 0 0 2 0 0 2 0\n"
        "2 7 1 3 0 0 2 2 0 0 0 0 0 0 0 2 0 0 2 0 0 2 0\n"
        "2 8 1 0 0 0 2 1 0 0 0 0 0 0 0 2 0 0 2 0 0 2 0\n"
    )
    Path("force_charge.dat").write_text(
        "2 6 1 3 3 0 0 2 0 0 0 0 0 0 1 1 5\n"
        "2 7 1 3 0 0 2 2 0 0 0 0 0 0 1 5 5\n"
        "2 8 1 0 0 0 2 1 0 0 0 0 0 0 1 5 3\n"
    )
    write_boundary_forces()

    def values(name):
        return tuple(map(float, Path(f"{name}.dat").read_text().split()[1:]))

    eps0 = 8.854e-12
    # The wire has n ds = (-1, -1). The symmetry edge has n ds = (0, -2).
    assert values("F_MST_1") == pytest.approx((2 * eps0, -2 * eps0, 0), abs=1e-24)
    assert values("I_wire_boundary") == pytest.approx((4 * 1.8e-4,))
    assert values("F_flux_y_1") == pytest.approx((-7 / 3,))
    assert values("F_MST_5") == pytest.approx((0, -4 * eps0, 0), abs=1e-24)
    assert values("F_flux_y_5") == (0,)
    # The divergence theorem gives integral(2 + 8y) over the modeled half only.
    assert values("F_flux_y") == pytest.approx((173 / 3,))


def test_negative_order():
    grid = refinement(1.01171875, 1.0078125, 1)
    assert grid["p"] == -1
    assert grid["negative_order_finding"]
    assert grid["gci_fine"] == pytest.approx(0.01953125)
    assert grid["fine_change"] == pytest.approx(0.0078125)
    assert grid["richardson"] is None
    assert grid["passed"]


@pytest.fixture
def audited_snapshot(tmp_path, monkeypatch):
    snapshot = tmp_path / "snapshot"
    snapshot.mkdir()
    (snapshot / ".snapshot.lock").touch()
    entries = []
    for nodes, name in enumerate(LEVELS.values(), 1):
        folder = snapshot / name
        folder.mkdir()
        (folder / ".run.lock").touch()
        files = dict.fromkeys(check_q12.RUN_FILES, "0 0\n")
        files.update({
            "case.msh": f"$Nodes\n{nodes}\n$EndNodes\n",
            "mesh_info.txt": f"Info : {nodes} nodes 1 elements\n",
            "run_complete": "1\n",
            "F_vol.dat": "0 0 0.0144 0\n",
            "I_vol.dat": f"0 {CURRENT}\n",
            "monitor_I.dat": "0 1\n" * STEPS,
            "monitor_Q.dat": "0 1\n" * STEPS,
        })
        for suffix in ("", "_1", "_2", "_3", "_4", "_5"):
            files[f"F_MST{suffix}.dat"] = "0 0 0.0144 0\n"
            files[f"F_flux_y{suffix}.dat"] = "0 0.0144\n"
        for file, data in files.items():
            (folder / file).write_text(data)
        for file in check_q12.AUDITED_FILES:
            digest = hashlib.sha256(files[file].encode()).hexdigest()
            entries.append(f"| `{check_q12.AUDITED_PREFIX}/{name}/{file}` | `{digest}` |")
    manifest = tmp_path / "ACCEPTED-ARTIFACTS.md"
    manifest.write_text("\n".join(entries))
    monkeypatch.setattr(check_q12, "ACCEPTANCE", manifest)
    return snapshot


@pytest.mark.parametrize("lock_name", (".snapshot.lock", "ff_f0p5/.run.lock"))
def test_snapshot_run_in_progress(audited_snapshot, monkeypatch, lock_name):
    monkeypatch.setattr(check_q12, "LOCK_TIMEOUT_S", 0.01)
    with (audited_snapshot / lock_name).open("wb") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        result = score(check_q12.load_snapshot(audited_snapshot))
    assert result["verdict"] == "INCONCLUSIVE"
    assert "run in progress" in check_q12.markdown(result)


def test_snapshot_holds_shared_locks(audited_snapshot, monkeypatch):
    verified_level = check_q12.verified_level

    def verify(folder, factor, accepted):
        for lock_path in (audited_snapshot / ".snapshot.lock",
                          *(audited_snapshot / name / ".run.lock" for name in LEVELS.values())):
            with lock_path.open("rb") as lock, pytest.raises(BlockingIOError):
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return verified_level(folder, factor, accepted)

    monkeypatch.setattr(check_q12, "verified_level", verify)
    assert score(check_q12.load_snapshot(audited_snapshot))["verdict"] == "PASS"


def test_audited_snapshot_rejects_copied_medium(audited_snapshot):
    meshes = check_q12.load_snapshot(audited_snapshot)
    assert score(meshes)["verdict"] == "PASS"
    meshes["0.5"] = meshes["0.25"]
    assert score(meshes)["verdict"] == "INCONCLUSIVE"
    shutil.copytree(audited_snapshot / LEVELS["0.25"], audited_snapshot / LEVELS["0.5"],
                    dirs_exist_ok=True, ignore=shutil.ignore_patterns(".run.lock"))
    result = score(check_q12.load_snapshot(audited_snapshot))
    assert result["verdict"] == "INCONCLUSIVE"
    assert "Factor 0.5" in result["meshes"]["0.5"]["error"]


def test_audited_snapshot_rejects_replaced_boundary_table(audited_snapshot):
    medium = audited_snapshot / LEVELS["0.5"]
    (medium / "F_MST.dat").write_text("0 0 0.0145 0\n")
    result = score(check_q12.load_snapshot(audited_snapshot))
    assert result["verdict"] == "INCONCLUSIVE"
    assert "F_MST.dat" in result["meshes"]["0.5"]["error"]


@pytest.mark.parametrize("change", ("factor", "tools", "deck", "duplicate", "missing", "table"))
def test_generated_snapshot_rejects_incompatible_medium(audited_snapshot, tmp_path, change):
    gmsh, getdp = tmp_path / "gmsh", tmp_path / "getdp"
    gmsh.write_text("gmsh")
    getdp.write_text("getdp")

    def record(factor, folder):
        inputs = check_q12.run_inputs(folder, gmsh, getdp)
        mesh_hash = check_q12.file_hash(folder / "case.msh")
        check_q12.record_run(folder, factor, gmsh, getdp, inputs, mesh_hash)

    for factor, name in LEVELS.items():
        record(factor, audited_snapshot / name)
    assert score(check_q12.load_snapshot(audited_snapshot))["verdict"] == "PASS"

    medium = audited_snapshot / LEVELS["0.5"]
    if change == "factor":
        record("0.25", medium)
    elif change == "tools":
        getdp.write_text("other getdp")
        record("0.5", medium)
    elif change == "deck":
        (medium / "case.geo").write_text("other geometry")
        record("0.5", medium)
    elif change == "duplicate":
        for name in ("case.msh", "mesh_info.txt"):
            shutil.copyfile(audited_snapshot / LEVELS["0.25"] / name, medium / name)
        record("0.5", medium)
    elif change == "missing":
        (medium / check_q12.PROVENANCE).unlink()
    elif change == "table":
        (medium / "F_vol.dat").write_text("0 0 0.0145 0\n")

    assert score(check_q12.load_snapshot(audited_snapshot))["verdict"] == "INCONCLUSIVE"


def test_record_run_rejects_changed_mesh(audited_snapshot, tmp_path):
    gmsh, getdp = tmp_path / "gmsh", tmp_path / "getdp"
    gmsh.write_text("gmsh")
    getdp.write_text("getdp")
    medium = audited_snapshot / LEVELS["0.5"]
    inputs = check_q12.run_inputs(medium, gmsh, getdp)
    mesh_hash = check_q12.file_hash(medium / "case.msh")
    shutil.copyfile(audited_snapshot / LEVELS["0.25"] / "case.msh", medium / "case.msh")

    with pytest.raises(ValueError, match="Mesh changed after generation"):
        check_q12.record_run(medium, "0.5", gmsh, getdp, inputs, mesh_hash)
    assert not (medium / check_q12.PROVENANCE).exists()
