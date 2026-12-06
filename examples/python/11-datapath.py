def prefix_add(a,b):
    p = [bool((a ^ b) & (1 << i)) for i in range(4)]
    g = [bool((a & b) & (1 << i)) for i in range(4)]
    propagate = p[:]
    for step in [1,2]:
        old, pr = g[:], p[:]
        for i in range(step,4):
            g[i] = old[i] or (pr[i] and old[i-step])
            p[i] = pr[i] and pr[i-step]
    bits = [p ^ c for p,c in zip(propagate,[False]+g)]
    return sum(int(bit) << i for i,bit in enumerate(bits)) + (int(g[3]) << 4)

for a in range(16):
    for b in range(16):
        assert prefix_add(a,b) == a+b
print("Verified all 256 four-bit operand pairs, including carry-out.")
