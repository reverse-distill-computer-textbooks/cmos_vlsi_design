from math import exp

def euler(steps):
    v = 0.0
    for _ in range(steps):  # normalized duration t/RC = 1
        v += (1 - v) / steps
    return v

exact = 1 - exp(-1)
assert abs(euler(64) - exact) < abs(euler(16) - exact)
assert abs(euler(128) - exact) < 0.002
print("Euler versus exact:", euler(128), exact)
