from math import isclose

def ids(vgs, vds, vt, beta):
    ov = max(vgs - vt, 0)
    v = min(vds, ov)
    return beta * (ov * v - v * v / 2)

assert ids(0.2, 0.9, 0.3, 2) == 0
assert isclose(ids(0.9, 0.6, 0.3, 2), 0.36)
assert isclose(ids(0.9, 0.8, 0.3, 2), 0.36)
assert ids(0.9, 0.2, 0.3, 2) < 0.36
print("Ideal current rises and then saturates at", ids(0.9, 0.8, 0.3, 2))
