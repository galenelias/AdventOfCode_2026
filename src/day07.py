import argparse
import re
from pathlib import Path
from z3 import Or, Reals, Solver, sat, unsat

AT = re.compile(r"([A-Z]+) is at ([+-]?\d+)\s*,\s*([+-]?\d+)")
OFFSET = re.compile(
    r"([A-Z]+) is ([+-]?\d+)\s*,\s*([+-]?\d+) from ([A-Z]+)"
)
BETWEEN = re.compile(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)")

def solve(text):
    solver = Solver()
    points = {}

    def point(name):
        if name not in points:
            points[name] = Reals(f"{name}_x {name}_y")
        return points[name]

    for line_number, line in enumerate(text.splitlines(), start=1):
        line = line.strip()
        if not line:
            continue

        if match := AT.fullmatch(line):
            name, x, y = match.groups()
            px, py = point(name)
            solver.add(px == int(x), py == int(y))
        elif match := OFFSET.fullmatch(line):
            name, dx, dy, source = match.groups()
            px, py = point(name)
            sx, sy = point(source)
            solver.add(px == sx + int(dx), py == sy + int(dy))
        elif match := BETWEEN.fullmatch(line):
            name, left, right = match.groups()
            px, py = point(name)
            lx, ly = point(left)
            rx, ry = point(right)
            solver.add(2 * px == lx + rx, 2 * py == ly + ry)
        else:
            raise ValueError(f"line {line_number}: invalid instruction: {line!r}")

    if "SHOVEL" not in points:
        raise ValueError("input does not mention SHOVEL")

    result = solver.check()
    if result == unsat:
        raise ValueError("instructions are inconsistent")
    if result != sat:
        raise ValueError(f"Z3 could not solve: {solver.reason_unknown()}")

    model = solver.model()

    sx, sy = point("SHOVEL")
    print("Part 1: ", model.eval(sx), model.eval(sy))

    xx, xy = point("X")
    print("Part 2: ", model.eval(xx), model.eval(xy))

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("input", type=Path, help="text file containing instructions")
    args = parser.parse_args()
    try:
        solve(args.input.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, ValueError) as error:
        parser.exit(2, f"error: {error}\n")


if __name__ == "__main__":
    main()
