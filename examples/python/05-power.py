from math import isclose

def energy(bits, capacitance, voltage):
    charges = sum(a == 0 and b == 1 for a,b in zip(bits,bits[1:]))
    return charges * capacitance * voltage ** 2

trace = [0,1,1,0,1,0]
assert energy(trace, 1e-15, 1) == 2e-15
assert energy([1,1,1], 1e-15, 1) == 0
assert isclose(energy(trace, 1e-15, 0.8) / energy(trace, 1e-15, 1), 0.64)
print("Charging-only energy (fJ):", energy(trace, 1e-15, 1) / 1e-15)
