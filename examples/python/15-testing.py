from itertools import product

def out(a,b,c,stuck=None):
    n = not (a and b)
    n = n if stuck is None else stuck
    return n and c

vectors = list(product([False,True],repeat=3))
detect = [v for v in vectors if out(*v) != out(*v,stuck=True)]
assert detect == [(True,True,True)]
assert out(True,True,False) == out(True,True,False,stuck=True)
print("Stuck-high is excited and observed only at", detect)
