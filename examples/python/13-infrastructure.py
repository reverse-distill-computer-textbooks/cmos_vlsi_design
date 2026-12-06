from math import isclose

def budget(v_supply, amps, ohms, ambient_c, watts, theta_c_per_w):
    return v_supply - amps*ohms, ambient_c + watts*theta_c_per_w

v, t = budget(1, 2, 0.025, 25, 2, 25)
assert isclose(v, 0.95) and t == 75
v2,t2 = budget(1, 2, 0.0125, 25, 2, 25)
assert v2 > v and t2 == t
print(f"Steady-state supply {v:.3f} V and junction {t} °C")
