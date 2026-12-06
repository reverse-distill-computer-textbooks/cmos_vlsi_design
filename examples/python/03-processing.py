from math import exp, isclose

def yield_fraction(area_cm2, defects_per_cm2):
    return exp(-area_cm2 * defects_per_cm2)

y = yield_fraction(1, 0.4)
assert yield_fraction(1, 0) == 1
assert isclose(yield_fraction(2, 0.4), y * y)
assert yield_fraction(2, 0.4) < y
print(f"Modeled yields: {y:.3f}, {yield_fraction(2, 0.4):.3f}")
