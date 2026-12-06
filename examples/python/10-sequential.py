def slack(period, cq_max, data_max, setup, cq_min, data_min, hold):
    return period - (cq_max + data_max + setup), cq_min + data_min - hold

assert slack(500, 80, 360, 30, 20, 10, 45) == (30, -15)
assert slack(550, 80, 360, 30, 20, 10, 45) == (80, -15)
assert slack(500, 80, 375, 30, 20, 25, 45) == (15, 0)
print("Adding period helps setup, not hold, in the zero-skew model.")
