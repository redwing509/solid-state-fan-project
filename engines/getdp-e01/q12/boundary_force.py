"""Integrate the final P1 fluid traces over the tagged MSH2 boundary edges."""

from collections import Counter, defaultdict
from itertools import combinations
from math import hypot, isfinite
from pathlib import Path

BOUNDARIES = {1: "wire", 2: "plate", 3: "inlet", 4: "outlet", 5: "symmetry"}
NORMALS = {2: (0, 1), 3: (-1, 0), 4: (1, 0), 5: (0, -1)}
# Gauss points and weights on the unit interval (same order as GetDP I1).
QUADRATURE = (
    (0.06943184420297371, 0.1739274225687269),
    (0.33000947820757187, 0.3260725774312731),
    (0.6699905217924281, 0.3260725774312731),
    (0.9305681557970262, 0.1739274225687269),
)


def read_mesh(path):
    nodes = {}
    edges = {}
    triangles = {}
    with path.open() as mesh:
        for line in mesh:
            if line.strip() == "$Nodes":
                for _ in range(int(next(mesh))):
                    node, x, y, _ = next(mesh).split()
                    nodes[int(node)] = float(x), float(y)
            if line.strip() == "$Elements":
                for _ in range(int(next(mesh))):
                    eid, kind, count, region, *rest = map(int, next(mesh).split())
                    vertices = tuple(rest[count - 1:])
                    if kind == 1 and region in BOUNDARIES:
                        edges[tuple(sorted(vertices))] = region
                    if kind == 2 and region == 6:
                        triangles[eid] = vertices
    return nodes, edges, triangles


def read_triangle_table(path, components):
    table = {}
    with path.open() as stream:
        for line in stream:
            if not line.strip():
                continue
            kind, element, *data = line.split()
            values = tuple(map(float, data[-3 * components:]))
            if (kind != "2" or len(data) != 12 + 3 * components
                    or int(element) in table or not all(map(isfinite, values))):
                raise ValueError(f"Invalid or repeated final triangle in {path}: {element}")
            table[int(element)] = values
    return table


def integrate(nodes, edges, triangles, field, charge, eps0, mobility):
    owners = defaultdict(list)
    for eid, vertices in triangles.items():
        for edge in combinations(sorted(vertices), 2):
            owners[edge].append(eid)
    if {edge for edge, adjacent in owners.items() if len(adjacent) == 1} != edges.keys():
        raise ValueError("Physical lines do not close the fluid boundary")
    if Counter(edges.values()).keys() != BOUNDARIES.keys():
        raise ValueError("Missing physical line region")

    totals = {region: [0.0, 0.0, 0.0, 0.0] for region in BOUNDARIES}
    for (a, b), region in edges.items():
        eid, = owners[a, b]
        ex, ey, _ = field[eid][:3]
        qa, qb = (charge[eid][triangles[eid].index(node)] for node in (a, b))
        xa, ya = nodes[a]
        xb, yb = nodes[b]
        length = hypot(xb - xa, yb - ya)
        if region == 1:
            third, = (node for node in triangles[eid] if node not in (a, b))
            xc, yc = nodes[third]
            nx, ny = (yb - ya) / length, (xa - xb) / length
            if nx * (xc - xa) + ny * (yc - ya) > 0:
                nx, ny = -nx, -ny
        else:
            nx, ny = NORMALS[region]
        en = ex * nx + ey * ny
        half_e2 = 0.5 * (ex * ex + ey * ey)
        for t, weight in QUADRATURE:
            y = (1 - t) * ya + t * yb
            rho = (1 - t) * qa + t * qb
            terms = (eps0 * (ex * en - half_e2 * nx),
                     eps0 * (ey * en - half_e2 * ny), mobility * rho * en, y * rho * en)
            for k, term in enumerate(terms):
                totals[region][k] += length * weight * term
    return totals


def write_table(filename, *values):
    Path(filename).write_text("0 " + " ".join(f"{v:.16e}" for v in values) + "\n")


def main():
    nodes, edges, triangles = read_mesh(Path("case.msh"))
    field = read_triangle_table(Path("force_field.dat"), 3)
    charge = read_triangle_table(Path("force_charge.dat"), 1)
    totals = integrate(nodes, edges, triangles, field, charge, eps0=8.854e-12, mobility=1.8e-4)
    for region, (fx, fy, current, flux_y) in totals.items():
        write_table(f"F_MST_{region}.dat", fx, fy, 0)
        write_table(f"I_boundary_{region}.dat", current)
        write_table(f"F_flux_y_{region}.dat", flux_y)
    fx, fy, current, flux_y = map(sum, zip(*totals.values()))
    write_table("F_MST.dat", fx, fy, 0)
    write_table("I_boundary.dat", current)
    write_table("I_wire_boundary.dat", -totals[1][2])
    write_table("F_flux_y.dat", flux_y)


if __name__ == "__main__":
    main()
