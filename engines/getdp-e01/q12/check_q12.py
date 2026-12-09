#!/usr/bin/env python3
"""Score the three Q-12 meshes against the frozen preregistration."""

import argparse
import fcntl
import hashlib
import json
import math
import re
import sys
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path
from uuid import uuid4

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from getdp_tables import floats_in, node_count

LEVELS = {"1": "ff_f1", "0.5": "ff_f0p5", "0.25": "ff_f0p25"}
Q12 = Path(__file__).resolve().parent
ACCEPTANCE = Q12.parents[2] / "validation/ACCEPTED-ARTIFACTS.md"
AUDITED_PREFIX = "engines/getdp-e01/q12/results/run-r1"
PROVENANCE = "run_provenance.json"
DECK = ("case.geo", "case.pro", "unipolar.pro", "force.pro", "boundary_force.py")
TOOLS = ("gmsh", "getdp")
AUDITED_FILES = (
    "case.msh", "case.pro", "unipolar.pro", "force.pro", "v_init.pos",
    "gmsh.log", "laplace.log", "getdp.log", "F_vol.dat", "I_vol.dat",
    "monitor_I.dat", "monitor_Q.dat", "run_complete",
    "mesh_info.txt", "Q_rho.dat", "I_wire_boundary.dat",
    *(f"{name}{suffix}.dat" for name in ("F_MST", "I_boundary", "F_flux_y")
      for suffix in ("", "_1", "_2", "_3", "_4", "_5")),
)
RUN_FILES = tuple(dict.fromkeys((*DECK, *AUDITED_FILES)))
STEPS = 600
LOCK_TIMEOUT_S = 1.0
LOCK_RETRY_S = 0.05
M1, M2 = 1.4402296e-2, 1.4597352e-2
CURRENT = 2.2987955e-5
RATIO = 0.98663
H, MOBILITY = 0.1143, 1.8e-4


def relative(delta, reference):
    return abs(delta) / abs(reference) if reference else math.inf


def settle_change(series):
    if len(series) != STEPS or not all(map(math.isfinite, series)):
        return math.inf
    # The final 60 step intervals span 61 monitor observations.
    tail = series[-(STEPS // 10 + 1):]
    return relative(max(tail) - min(tail), tail[-1])


def refinement(coarse, medium, fine):
    first, second = medium - coarse, fine - medium
    oscillatory = first * second < 0
    p = math.log2(abs(first / second)) if first * second > 0 else None
    richardson = gci = None
    if p is not None and p != 0:
        correction = second / (2**p - 1)
        gci = 1.25 * relative(correction, fine)
        if p > 0.5:
            richardson = fine + correction
    spread = relative(max(coarse, medium, fine) - min(coarse, medium, fine), fine)
    change = relative(second, fine)
    return dict(p=p, richardson=richardson, gci_fine=gci,
                oscillatory=oscillatory, spread=spread, fine_change=change,
                negative_order_finding=p is not None and p < 0,
                passed=(change <= 0.02 and (p is None or (gci is not None and gci <= 0.05))
                        and (not oscillatory or spread <= 0.03)))


def compatible_levels(meshes):
    if any(level not in meshes or "error" in meshes[level]
           or meshes[level].get("factor") != level for level in LEVELS):
        return False
    levels = [meshes[level] for level in LEVELS]
    nodes = [mesh.get("exported_nodes", 0) for mesh in levels]
    hashes = {mesh.get("mesh_sha256") for mesh in levels}
    fingerprints = [mesh.get("input_fingerprints") for mesh in levels]
    return (0 < nodes[0] < nodes[1] < nodes[2]
            and None not in hashes and len(hashes) == len(LEVELS)
            and fingerprints[0] is not None
            and all(value == fingerprints[0] for value in fingerprints))


def score(meshes):
    ready = compatible_levels(meshes)
    prerequisites = dict(compatible_refinement_levels=ready, complete_and_settled=ready and all(
        meshes[level]["settle_i"] <= 0.005 and meshes[level]["settle_q"] <= 0.005
        for level in LEVELS), finest_current=None, refinement=None, identities=None)
    result = dict(verdict="INCONCLUSIVE", prerequisites=prerequisites, meshes=meshes)
    if not ready:
        return result

    fine = meshes["0.25"]
    fy = fine["fy"]
    grid = refinement(*(meshes[level]["fy"] for level in LEVELS))
    current_error = relative(fine["i_wire"] - CURRENT, CURRENT)
    flux_error = relative(fine["flux_y"] - fy, fy)
    mst_error = relative(fine["mst_y"] - fy, fy)
    prerequisites.update(finest_current=current_error <= 0.05, refinement=grid["passed"],
                         identities=flux_error <= 0.02 and mst_error <= 0.05)
    statistic = grid["richardson"] if grid["richardson"] is not None else fy
    estimate = fine["i_wire"] * H / MOBILITY
    ratio = statistic / estimate if estimate else None
    streamwise = relative(fine["fx"], fy)
    criteria = dict(
        sign=all(meshes[level]["fy"] > 0 for level in LEVELS),
        magnitude=all(relative(statistic - ref, ref) <= 0.05 for ref in (M1, M2)),
        ratio=ratio is not None and relative(ratio - RATIO, RATIO) <= 0.02,
        streamwise=streamwise <= 1e-3,
    )
    result.update(refinement=grid, statistic=statistic, ratio=ratio, criteria=criteria,
                  streamwise=streamwise, current_error=current_error,
                  flux_error=flux_error, mst_error=mst_error)
    if all(prerequisites.values()):
        result["verdict"] = "PASS" if all(criteria.values()) else "FAIL"
    return result


def table(path, width):
    rows = [floats_in(line) for line in path.read_text().splitlines() if line.strip()]
    if not rows or any(len(row) != width + 1 or not all(map(math.isfinite, row)) for row in rows):
        raise ValueError(f"Invalid table {path.name}")
    return [row[1:] for row in rows]


def final(folder, name, width=1):
    row, = table(folder / f"{name}.dat", width)
    return row[0] if width == 1 else row


def shared_lock(lock):
    deadline = time.monotonic() + LOCK_TIMEOUT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
            return True
        except BlockingIOError:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return False
            time.sleep(min(LOCK_RETRY_S, remaining))


def file_hash(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def run_inputs(folder, gmsh, getdp):
    return {
        **{name: file_hash(folder / name) for name in DECK},
        "gmsh": file_hash(Path(gmsh)),
        "getdp": file_hash(Path(getdp)),
    }


def record_run(folder, factor, gmsh, getdp, inputs, mesh_sha256):
    if run_inputs(folder, gmsh, getdp) != inputs:
        raise ValueError("Deck or solver changed during the run")
    files = {name: file_hash(folder / name) for name in RUN_FILES}
    if any(files[name] != inputs[name] for name in DECK):
        raise ValueError("Deck changed during the run")
    if files["case.msh"] != mesh_sha256:
        raise ValueError("Mesh changed after generation")
    atomic_write(folder / PROVENANCE, json.dumps({
        "factor": factor, "tools": {name: inputs[name] for name in TOOLS}, "files": files,
    }) + "\n")


def verified_level(folder, factor, accepted):
    marker = folder / PROVENANCE
    if marker.exists() or marker.is_symlink():
        record = json.loads(marker.read_text())
        if not isinstance(record, dict) or record.get("factor") != factor:
            raise ValueError("Provenance factor does not match the refinement level")
        tools, expected = record.get("tools"), record.get("files")
        if (not isinstance(tools, dict) or set(tools) != set(TOOLS)
                or any(not isinstance(value, str) or not re.fullmatch("[0-9a-f]{64}", value)
                       for value in tools.values()) or not isinstance(expected, dict)):
            raise ValueError("Invalid run provenance")
        required = RUN_FILES
    else:
        tools = None
        expected = {name: accepted.get(f"{AUDITED_PREFIX}/{LEVELS[factor]}/{name}")
                    for name in AUDITED_FILES}
        required = AUDITED_FILES

    for name in required:
        if not expected.get(name) or file_hash(folder / name) != expected[name]:
            raise ValueError(f"Missing or mismatched provenance for {name}")

    mesh = read_mesh(folder)
    with (folder / "case.msh").open("rb") as file:
        for line in file:
            if line.strip() == b"$Nodes":
                nodes = int(file.readline())
                break
        else:
            raise ValueError("Missing mesh node section")
    if nodes <= 0:
        raise ValueError("Invalid mesh node count")

    fingerprints = ({"audit": "run-r1"} if tools is None else
                    {"deck": {name: expected[name] for name in DECK}, "tools": tools})
    return dict(mesh, factor=factor, exported_nodes=nodes, mesh_sha256=expected["case.msh"],
                input_fingerprints=fingerprints)


def load_snapshot(folder):
    try:
        with ExitStack() as locks:
            for path in (folder / ".snapshot.lock",
                         *(folder / name / ".run.lock" for name in LEVELS.values())):
                lock = locks.enter_context(path.open("rb"))
                if not shared_lock(lock):
                    raise ValueError("run in progress")
            accepted = dict(re.findall(r"^\| `([^`]+)` \| `([0-9a-f]{64})` \|",
                                       ACCEPTANCE.read_text(), re.MULTILINE))
            meshes = {}
            for factor, name in LEVELS.items():
                try:
                    meshes[factor] = verified_level(folder / name, factor, accepted)
                except (OSError, ValueError) as exc:
                    raise ValueError(f"Factor {factor}: {exc}") from exc
            if not compatible_levels(meshes):
                raise ValueError("Expected three distinct refinement levels with matching deck "
                                 "and tools and increasing mesh node counts")
            return meshes
    except (OSError, ValueError) as exc:
        return {level: {"error": str(exc)} for level in LEVELS}


def read_mesh(folder):
    runtime = float((folder / "run_complete").read_text())
    nodes = node_count((folder / "mesh_info.txt").read_text())
    if nodes is None or nodes <= 0 or not math.isfinite(runtime) or runtime < 0:
        raise ValueError("Invalid mesh or run metadata")
    fx, fy, _ = final(folder, "F_vol", 3)
    mst_x, mst_y, _ = final(folder, "F_MST", 3)
    boundaries = {}
    for idx, name in enumerate(("wire", "plate", "inlet", "outlet", "symmetry"), 1):
        tx, ty, _ = final(folder, f"F_MST_{idx}", 3)
        boundaries[name] = dict(mst_x=tx, mst_y=ty,
                                current_out=final(folder, f"I_boundary_{idx}"),
                                flux_y=final(folder, f"F_flux_y_{idx}"))
    current = [row[0] for row in table(folder / "monitor_I.dat", 1)]
    charge = [row[0] for row in table(folder / "monitor_Q.dat", 1)]
    return dict(nodes=nodes, runtime_s=runtime, fx=fx, fy=fy,
                mst_x=mst_x, mst_y=mst_y, flux_y=final(folder, "F_flux_y"),
                i_wire=final(folder, "I_vol"), q=final(folder, "Q_rho"),
                i_wire_boundary=final(folder, "I_wire_boundary"),
                current_out=final(folder, "I_boundary"), boundaries=boundaries,
                settle_i=settle_change(current), settle_q=settle_change(charge))


def json_safe(value):
    if isinstance(value, dict):
        return {key: json_safe(item) for key, item in value.items()}
    if isinstance(value, float) and not math.isfinite(value):
        return None
    return value


def markdown(result):
    lines = [
        f"**Q-12 verdict: {result['verdict']}**", "",
        "| Factor | Nodes | Wall s | Volume Fx (N/m) | Volume Fy (N/m) | MST Fy (N/m) | Flux Fy (N/m) | Weak wire I (A/m) | I settle | Q settle |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for level, mesh in result["meshes"].items():
        if "error" in mesh:
            status = "run in progress" if mesh["error"] == "run in progress" else "unavailable"
            lines.append(f"| {level} | {status} | | | | | | | | |")
            continue
        numbers = [f"{mesh[key]:.7g}" for key in ("fx", "fy", "mst_y", "flux_y", "i_wire")]
        numbers += [f"{mesh[key]:.4%}" for key in ("settle_i", "settle_q")]
        lines.append("| " + " | ".join([level, str(mesh["nodes"]), f"{mesh['runtime_s']:g}", *numbers]) + " |")
    errors = {mesh["error"] for mesh in result["meshes"].values() if "error" in mesh}
    if errors:
        lines.extend(("", *sorted(errors)))
    for label, checks in (("Prerequisites", result["prerequisites"]), ("Criteria", result.get("criteria", {}))):
        if checks:
            lines += ["", f"| {label} | Met |", "|---|---|"]
            for name, passed in checks.items():
                status = {True: "yes", False: "no", None: "pending"}[passed]
                lines.append(f"| {name.replace('_', ' ')} | {status} |")
    if grid := result.get("refinement"):
        order = grid["p"]
        gci = grid["gci_fine"]
        lines.extend(("", f"Apparent order {order if order is not None else 'undefined'}. "
                      f"Fine GCI {f'{gci:.3%}' if gci is not None else 'undefined'}."))
        if grid["negative_order_finding"]:
            lines.append("Convergence finding. The apparent order is negative.")
    return "\n".join(lines) + "\n"


def atomic_write(path, body):
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as file:
        temporary = Path(file.name)
        try:
            file.write(body)
            file.close()
            temporary.replace(path)
        finally:
            temporary.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, nargs="?",
                        default=Path(__file__).resolve().parent / "results/run-r1")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    result = score(load_snapshot(args.out))
    result["generation_id"] = uuid4().hex
    report = markdown(result).replace("\n", f"\n\nGeneration `{result['generation_id']}`.\n", 1)
    with (args.out / "Q12_SUMMARY.lock").open("ab") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        atomic_write(args.out / "Q12_SUMMARY.json",
                     json.dumps(json_safe(result), indent=2, allow_nan=False) + "\n")
        atomic_write(args.out / "Q12_SUMMARY.md", report)
    print(report, end="")


if __name__ == "__main__":
    main()
