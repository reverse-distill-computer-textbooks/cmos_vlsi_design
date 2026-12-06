from math import isclose

def elmore_uniform(length_um, r_per_um, c_per_um):
    return (r_per_um * length_um) * (c_per_um * length_um) / 2

short = elmore_uniform(100, 0.1, 0.2e-15)
long = elmore_uniform(200, 0.1, 0.2e-15)
assert isclose(long / short, 4)
assert isclose(short * 1e12, 0.1)
print("Elmore line estimate (ps):", short * 1e12, long * 1e12)
