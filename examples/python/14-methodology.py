def total(upfront, unit, volume):
    return upfront + unit * volume

assert total(1000, 4, 1000) < total(6000, 2, 1000)
assert total(1000, 4, 2500) == total(6000, 2, 2500)
assert total(1000, 4, 5000) > total(6000, 2, 5000)
print("Break-even volume in the illustrative cost model: 2500")
