from math import sqrt

def path_sigma(stages, shared_ps, local_ps):
    return sqrt((stages * shared_ps)**2 + stages * local_ps**2)

assert path_sigma(4, 0, 2) == 4
assert path_sigma(4, 2, 0) == 8
assert path_sigma(4, 2, 2) > 8
print("One correlated, one independent component:", path_sigma(4, 2, 2), "ps")
