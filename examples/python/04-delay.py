from math import log, isclose

def estimate(r_ohm, c_farads):
    return log(2) * r_ohm * c_farads

assert 13 < estimate(2000, 10e-15) * 1e12 < 14
sizes = (1, 4, 16)
efforts = [b / a for a, b in zip(sizes, sizes[1:])]
assert efforts == [4, 4]
assert sum(efforts) < 2 + 8
assert isclose(estimate(4000, 5e-15), estimate(2000, 10e-15))
print("t50 (ps):", round(estimate(2000, 10e-15) * 1e12, 3))
