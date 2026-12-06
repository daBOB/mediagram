"""Puts two feldzug-sim outputs side by side: the original's graph and our map.

    python3 compare_sims.py <original.md> <ours.md>

Prints the per-player rows of both, then every region's three shares with the gap in points, and the largest gap.
"""
import re
import sys

ROW = re.compile(r"\| (\d) \| ([\d /]+) \| (\d+) \| (\d+) \| (\d+) % \| (\d+) % \((\d+) %\) \| (\d+|NaN) \| ([\d./]+) \|")
REGION = re.compile(r"\| (\d) \| (\d) \((\d+)\) \| (\d+) % \| (\d+) % \| (\d+) % \|")


def read(path):
    rows, regions = {}, {}
    for line in open(path, encoding="utf-8"):
        if m := ROW.match(line):
            rows[int(m[1])] = line.strip()
        elif m := REGION.match(line):
            regions[(int(m[1]), int(m[2]))] = (int(m[3]), int(m[4]), int(m[5]), int(m[6]))
    return rows, regions


def main():
    (rows_a, reg_a), (rows_b, reg_b) = read(sys.argv[1]), read(sys.argv[2])
    for n in sorted(rows_a):
        print("original", rows_a[n])
        print("ours    ", rows_b.get(n, "-"))
    print("\n| Players | Region (lands) | First region held | Rounds held | First holder wins | Largest gap |")
    print("|---|---|---|---|---|---|")
    worst = 0
    for key in sorted(reg_a):
        a, b = reg_a[key], reg_b.get(key, (0, 0, 0, 0))
        gap = max(abs(x - y) for x, y in zip(a[1:], b[1:]))
        worst = max(worst, gap)
        cells = " | ".join(f"{x} / {y} %" for x, y in zip(a[1:], b[1:]))
        print(f"| {key[0]} | {key[1]} ({a[0]}) | {cells} | {gap} |")
    print(f"\nlargest gap: {worst} points")


if __name__ == "__main__":
    main()
