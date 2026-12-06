from itertools import product

def nand(a, b):
    p_up = (not a) or (not b)
    n_down = a and b
    assert p_up != n_down
    return p_up

for a, b in product([False, True], repeat=2):
    assert nand(a,b) == (not (a and b))
print("All four inputs enable exactly one of the NAND supply paths.")
