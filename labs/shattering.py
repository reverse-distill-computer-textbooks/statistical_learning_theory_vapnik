"""Finite VC trace experiment for one-sided thresholds."""
import sys


def traces(points):
    """Return label masks of x >= t, allowing either constant labeling."""
    if not points:
        return {0}
    return {sum(1 << i for i, x in enumerate(points) if x >= t)
            for t in [*points, max(points) + 1]}


def verify():
    checked = 0
    for sample in range(1 << 8):
        points = [i for i in range(8) if sample >> i & 1]
        got = traces(points)
        expected = {mask for mask in range(1 << len(points))
                    if all((mask >> i & 1) <= (mask >> (i + 1) & 1)
                           for i in range(len(points) - 1))}
        assert got == expected, (points, got, expected)
        checked += 1 << len(points)
    print(f"passed {checked} labelings")


if __name__ == "__main__":
    if "--test" in sys.argv:
        verify()
    else:
        print(f"n=4 traces={len(traces([0, 3, 4, 9]))} possible=16")
