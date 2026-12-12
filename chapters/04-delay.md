# 4. Delay

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

**Learning outcomes.** After this chapter you should be able to:

- define propagation, contamination, rise and fall times and read them off a waveform;
- build the RC equivalent of any static CMOS gate from unit R and C and compute its Elmore delay by hand;
- derive logical effort g and parasitic delay p of NAND, NOR, AOI and similar gates from their transistor sizing;
- compute path effort F = GBH, pick the number of stages, find the minimum delay and size every gate backwards from the load;
- explain how timing tools model gates (linear, table lookup, current source) and the limits of the hand models.

Notation used throughout: R = effective resistance of a unit nMOS (width 1); a pMOS of the same width has about 2R (mobility ratio ≈ 2). C = gate capacitance of a width-1 transistor; diffusion (source/drain) capacitance of a width-k transistor is also taken as kC. τ = 3RC is the delay of an ideal (parasitic-free) unit inverter driving an identical inverter. Delays are in units of RC or τ unless a unit is given.

## 4.1 Timing vocabulary

Measure every delay between the 50% points of input and output (VDD/2), and every slope between 20% and 80% of the swing.

| Symbol | Meaning |
|---|---|
| tpd | propagation delay: **maximum** time from input crossing 50% to output crossing 50% |
| tcd | contamination delay: **minimum** time from input crossing 50% to output crossing 50% |
| tr | rise time: output from 20% to 80% of VDD |
| tf | fall time: output from 80% to 20% of VDD |
| tpdr, tpdf | propagation delay for a rising / falling output; tpd is often quoted as their average (tpdr + tpdf)/2 |
| tcdr, tcdf | the corresponding contamination delays |

- tpd sets the **setup** (max-delay) constraint: the slowest path must settle before the clock edge. tcd sets the **hold** (min-delay) constraint: the fastest path must not corrupt a latch input too early (chapter 10).
- A multi-input gate has a separate arc per input and edge; the worst case depends on which transistor in a series stack switches and on the state of the others.
- Static timing analysis propagates **arrival times** forward (latest arrival via tpd, earliest via tcd) and **required times** backward; **slack** = required − arrival. Negative slack is a violation.
- Edge rate matters: a slow input slope makes the next gate slower and burns short-circuit power (chapter 5).

## 4.2 Physical transient

A gate output is a capacitor C being charged or discharged by transistor current: I = C dV/dt. If the driving transistor is replaced by a linear resistor R and the input is an ideal step, the output follows a one-pole response:

```text
falling output:  V(t) = VDD · e^(−t/RC)
rising output:   V(t) = VDD · (1 − e^(−t/RC))
50% point:       e^(−t/RC) = 1/2   ⇒  t50 = RC · ln 2 ≈ 0.69 RC
20%→80% slope:   t = RC (ln 5 − ln 1.25) = RC · ln 4 ≈ 1.39 RC
```

Real transistors are not linear: in saturation the current is nearly constant (the node slews linearly), and only near the end of the swing does the device behave like a resistor. A numerical solution with a real I–V model (chapter 2) gives the exact waveform; the RC model replaces it with one **effective resistance** chosen so that the 50% delay comes out right. With a finite input slope the output starts moving before the input finishes, and delay grows roughly linearly with input slew. The hand models ignore this; the timing-library models in 4.6 include it.

## 4.3 RC path estimates

**Effective resistance.** A unit nMOS (width 1) has effective resistance R; width k gives R/k. A pMOS of width k has 2R/k. Transistors in series add (two width-2 nMOS in series = R/2 + R/2 = R, the same as one unit nMOS). This is why series stacks are made wider.

**Capacitance.** Each transistor contributes gate capacitance kC on its gate and diffusion capacitance kC on each source/drain terminal that is not tied to a supply. Two series transistors that share a diffusion region contribute a single kC at the internal node (the shared region is counted once). Diffusions on VDD or GND do not switch and are ignored.

**Unit inverter.** nMOS width 1, pMOS width 2 (equal rise/fall resistance R). Input capacitance = 1C + 2C = 3C. Output diffusion = 3C.

**Elmore delay.** For an RC tree driven from a source, the delay to node i is estimated as

```text
tpd,i ≈ Σ over every node k:  R_ik · C_k
R_ik = resistance of the part of the path from the source to node i that is shared with the path to node k
```

Equivalently, walk from the source to the output; for each resistor, multiply it by all capacitance **downstream** of it. Elmore is the first moment of the impulse response; for a single RC it gives RC (not 0.69 RC). The effective R used in these notes is fitted so that the Elmore number is the delay directly; treat ln 2 as absorbed into R.

### Worked example 4.1 — an RC tree with a branch

Source → R1 = 1 kΩ → node 1 (C1 = 10 fF). From node 1, R2 = 2 kΩ goes to node 2 (C2 = 20 fF) and R3 = 0.5 kΩ to node 3 (C3 = 15 fF).

```text
to node 2: R1·(C1 + C2 + C3) + R2·C2 = 1k·45f + 2k·20f = 45 + 40 = 85 ps
to node 3: R1·(C1 + C2 + C3) + R3·C3 = 45 + 0.5k·15f   = 52.5 ps
```

C3 still loads node 2 through the shared R1, but R2·C3 is not counted because R2 is not on the path to C3.

### Worked example 4.2 — fanout-of-h inverter

Unit inverter driving h identical inverters: resistance R (either edge), output C = 3C (own diffusion) + 3hC (load).

```text
tpd = R · (3C + 3hC) = 3RC (h + 1) = τ (h + 1)
```

So an inverter has delay h + 1 in units of τ: an effort term h plus a parasitic term 1. The **FO4 delay** (h = 4) is 5τ, a common process-independent speed yardstick.

### Worked example 4.3 — 3-input NAND, worst case, driving h identical NAND3s

Sizing for unit drive: three series nMOS of width 3 (3 × R/3 = R) and three parallel pMOS of width 2 (each 2R/2 = R). Input capacitance per input = 3C + 2C = 5C, so the load is 5hC.

Node capacitances (input A drives the top nMOS next to the output, C the bottom one next to GND):

```text
output node y : 3 pMOS drains 3·2C = 6C  + top nMOS drain 3C  = 9C,  plus load 5hC
internal n1   : between top and middle nMOS, shared diffusion  = 3C
internal n2   : between middle and bottom nMOS                 = 3C
```

Falling output (all nMOS on). The worst case is when the bottom input C rises last: A and B were already on, so n1 and n2 had charged up through them and must now discharge too:

```text
tpdf = (R/3)(3C) + (2R/3)(3C) + (3R/3)(9C + 5hC)
     = RC + 2RC + (9 + 5h)RC = (12 + 5h) RC
```

Rising output (only one pMOS on, resistance R):

```text
tpdr = R · (9 + 5h) C = (9 + 5h) RC          (internal nodes ignored)
```

Companion refinement: if the bottom input falls while the top two stay high, n1 and n2 are also charged (through the on nMOS, only up to VDD − Vt) and Elmore adds (R + R/3)(3C) + (R + 2R/3)(3C) = 9RC, giving (18 + 5h)RC. The estimate is pessimistic but shows why the input nearest the output should be the late-arriving one.

Converting to τ: tpdf = (12 + 5h)/3 = 4 + (5/3)h. Compare with the linear model in 4.4: effort (5/3)h, parasitic 3; the extra 1 comes from the internal nodes, which the simple parasitic estimate ignores.

**Layout dependence.** Shared (merged) diffusions reduce parasitic capacitance; folding a wide transistor into fingers puts less drain area on the output. Effective R must be extracted per process, typically by simulating an FO4 inverter chain and fitting.

## 4.4 Linearized gate delay

Normalize delay by τ: d = tpd/τ. Every static gate fits the **linear delay model**

```text
d = f + p = g·h + p
h = Cout / Cin              electrical effort (fanout)
g = logical effort          (how much worse than an inverter the gate is at delivering current per unit input C)
f = g·h                     stage effort (effort delay)
p = parasitic delay         (delay of the gate driving no load, from its own diffusion C)
```

**Deriving g.** Size the gate so that its worst-case pull-up and pull-down each have resistance R (same drive as the unit inverter). Then

```text
g = (input capacitance of one input) / (input capacitance of the unit inverter, 3C)
```

**Deriving p.** p = (total diffusion capacitance on the output node) / 3C (the inverter's own output diffusion), ignoring internal nodes.

| Gate | Sizing (nMOS / pMOS) | Cin per input | g | p |
|---|---|---|---|---|
| inverter | 1 / 2 | 3 | 1 | 1 |
| n-input NAND | n / 2 | n + 2 | (n + 2)/3 | n |
| n-input NOR | 1 / 2n | 2n + 1 | (2n + 1)/3 | n |
| NAND2 | 2 / 2 | 4 | 4/3 | 2 |
| NOR2 | 1 / 4 | 5 | 5/3 | 2 |
| NAND3 | 3 / 2 | 5 | 5/3 | 3 |
| NOR3 | 1 / 6 | 7 | 7/3 | 3 |
| AOI21, inputs A, B | 2 / 4 | 6 | 2 | 7/3 |
| AOI21, input C | 1 / 4 | 5 | 5/3 | 7/3 |
| AOI22 | 2 / 4 | 6 | 2 | 4 |
| tristate inverter | 2 / 4 | 6 | 2 | 2 (a 2:1 mux of two tristates: p = 4) |

Derivation of NAND p: the output sees n pMOS drains of width 2 (2nC) plus one nMOS drain of width n (nC): 3nC/3C = n. NOR: n nMOS drains of width 1 plus one pMOS drain of width 2n: 3nC/3C = n. AOI21, Y = ¬(A·B + C): pull-down = (A series B, width 2 each) parallel with C (width 1); pull-up = (A parallel B, width 4 each) in series with C (width 4). Output diffusion = 2 + 1 (nMOS) + 4 (pMOS C at the output) = 7 → p = 7/3.

Why NAND beats NOR: series pMOS must be made very wide because pMOS are already twice as resistive, so NOR input capacitance grows as 2n + 1 versus n + 2 for NAND. Prefer NANDs and keep stacks to about 4 or fewer.

Skewed gates (sized to favour one edge) have different g for rising and falling outputs; the average of the two is used for a balanced estimate.

## 4.5 Paths and sizing

For a path of N stages, d_i = g_i h_i + p_i and the path delay is D = Σ(g_i h_i) + Σ p_i = D_F + P.

**Path quantities.**

```text
G = Π g_i                                 path logical effort
H = Cout(path) / Cin(path)                path electrical effort
b = (Con-path + Coff-path) / Con-path     branching effort at one node
B = Π b_i                                 path branching effort
F = G · B · H = Π f_i                     path effort  (because Π h_i = B·H)
P = Σ p_i                                 path parasitic delay
```

**Minimum delay.** With F fixed, Σ f_i is minimized when every stage bears the same effort. Proof: the product Π f_i = F is fixed; by the AM–GM inequality a sum of N positive numbers with fixed product is smallest when they are all equal (equivalently, set ∂D/∂f_i = 0 under the constraint). Hence

```text
f̂ = F^(1/N)          D̂ = N · F^(1/N) + P
```

**Sizing.** Work backwards from the load. For stage i with output capacitance Cout,i (including branches):

```text
Cin,i = g_i · Cout,i / f̂
```

The input capacitance of the first stage must come back out equal to the specified path Cin, which is a built-in check.

**Best number of stages.** Adding inverters (g = 1, p = p_inv) changes N but not G. Minimize D(N) = N F^(1/N) + N p_inv over N; with ρ = F^(1/N):

```text
∂D/∂N = F^(1/N) − F^(1/N)·ln F^(1/N) + p_inv = 0   ⇒   p_inv + ρ(1 − ln ρ) = 0
p_inv = 0  ⇒ ρ = e ≈ 2.72;   p_inv = 1  ⇒ ρ ≈ 3.59
N̂ = log_ρ F ≈ log_4 F  (in practice use a stage effort of about 4)
```

The delay curve is flat: stage efforts from about 2.4 to 6 are within roughly 15% of the optimum, so round N to a convenient integer, and remember that adding one inverter flips the logic polarity.

### Worked example 4.4 — sizing a branching path

A NAND2 with input capacitance 10 (units of C) drives two identical branches; each branch is a NOR2 followed by an inverter, and each inverter drives a load of 200. Find D and all sizes (one branch is the path).

```text
G = 4/3 · 5/3 · 1 = 20/9 = 2.22
B = 2                       (NAND2 output feeds two equal NOR2s)
H = 200 / 10 = 20
F = G·B·H = 2.22 · 2 · 20 = 88.9
N = 3:  f̂ = 88.9^(1/3) = 4.46
P = 2 + 2 + 1 = 5
D̂ = 3 · 4.46 + 5 = 18.4 τ
```

Backwards:

```text
inverter: Cin = 1 · 200 / 4.46                                 = 44.8
NOR2:     Cin = (5/3) · 44.8 / 4.46                            = 16.7
NAND2:    Cout = 2 · 16.7 = 33.5;  Cin = (4/3) · 33.5 / 4.46   = 10.0  ✓ (matches the given 10)
```

Transistor widths (scale each unit gate): inverter (unit 1/2, Cin 3) → nMOS 14.9, pMOS 29.9; NOR2 (unit 1/4, Cin 5, scale 3.35) → nMOS 3.35, pMOS 13.4; NAND2 (unit 2/2, Cin 4, scale 2.5) → nMOS 5, pMOS 5. Each stage delay = 4.46 + p: 6.46, 6.46 and 5.46 τ, summing to 18.4 ✓.

Should we use 4 stages? N̂ = log_3.59 88.9 = 3.5. With a fourth stage (an extra inverter), D = 4 · 88.9^(1/4) + 6 = 18.3 τ: only 0.1 τ better, and it inverts the output. Keep 3.

### Worked example 4.5 — driving a big load from a unit inverter

Cin = 1, load 64 (H = 64, G = 1, F = 64). D(N) = N·64^(1/N) + N:

| N | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| D (τ) | 65 | 18 | 15 | 15.3 | 16.5 |

N = 3 (f = 4, sizes 1, 4, 16) is optimal; N̂ = log_3.59 64 = 3.25. Directly driving the load costs 65 τ.

**Limitations of logical effort.** It assumes step inputs and ignores slope effects, interconnect resistance, and velocity-saturation differences between series and parallel stacks; it needs continuous sizes; paths that reconverge or whose branches have different lengths need iteration or numerical optimization; and minimum-delay sizing is energy-hungry, so real designs back off (chapter 5).

## 4.6 Timing-library models

Hand models guide topology and sizing; signoff tools use characterized cell libraries.

- **Linear / slope-based model:** d = d0 + k_load·Cout + k_slew·t_in, with similar equations for output slew. Cheap but inaccurate over wide ranges.
- **Nonlinear delay model (NLDM):** for each timing arc and edge, two 2-D tables (delay and output transition) indexed by input slew and output load, characterized by SPICE at each PVT corner (process, voltage, temperature). Tools interpolate (bilinearly) between table points and should not extrapolate far outside them. The usual file format is Liberty (.lib).
- **Effective capacitance:** a resistive wire shields part of its capacitance, so the gate "sees" less than the total C; tools iterate to find a Ceff that reproduces the delay.
- **Current-source models (CCS, ECSM):** store output current versus time or voltage instead of a single delay, so the tool can drive an arbitrary RC network; more accurate in deep-submicron processes.
- Also characterized: setup and hold times of sequential cells, input pin capacitance, and power tables.

### Worked example 4.6 — NLDM bilinear interpolation

Delay table (ps): slew 10 ps → 20 (at 5 fF), 40 (at 20 fF); slew 50 ps → 30 (at 5 fF), 52 (at 20 fF). Query: slew 30 ps, load 10 fF.

```text
interpolate in load (10 fF is 1/3 of the way from 5 to 20):
  slew 10: 20 + (40 − 20)/3 = 26.67 ps
  slew 50: 30 + (52 − 30)/3 = 37.33 ps
interpolate in slew (30 is halfway):  (26.67 + 37.33)/2 = 32.0 ps
```

## 4.7 Design pitfalls

- **Upsizing one gate without looking upstream:** a bigger gate speeds its own output but presents more input C to its driver; only the path delay counts.
- **Forgetting branching or wire load:** omitting B or wire C makes every gate look undersized.
- **Using the wrong edge or input:** the worst arc of a NAND is usually the input farthest from the output; put the late-arriving signal on the transistor nearest the output.
- **Dropping parasitic delay** when choosing N: with p = 0 you get ρ = e and too many stages.
- **Mixing threshold conventions** (10–90% vs 20–80%, 50% vs other trip points) between tools and the library.
- **Hold fixes:** inserting delay to fix a short path can break setup on a path sharing those cells; hold is checked at the fast corner and setup at the slow corner.
- **Velocity saturation:** series stacks suffer less from velocity saturation than single devices, so real NAND logical effort is somewhat lower than (n+2)/3; treat table values as estimates.

## 4.8 Historical context

The Elmore delay (Elmore, 1948; applied to MOS RC trees in the early 1980s) and logical effort (Sutherland and Sproull, 1991; later a book by Sutherland, Sproull and Harris) made hand design of fast paths systematic. Today they are used to choose topologies, gate counts and first-cut sizes, while extracted parasitics and characterized libraries close the design.

## Common mistakes and exam traps

- Elmore of a single RC is RC, not 0.69 RC. Know which convention the question uses.
- h is Cout/Cin of one gate; H is for the whole path; B must be included in F.
- g comes from sizing for equal drive to the **unit inverter**, so a NAND2 has g = 4/3 however large it is drawn; size shows up in h, not g.
- Count diffusion capacitance once for a shared series node; ignore diffusions tied to a rail.
- Sizing goes **backwards** from the output; the first gate's Cin is a check, not a free choice.
- An odd versus even number of inverting stages changes the logic function.

## Cheat sheet

```text
one-pole: t50 = 0.69 RC; tr(20–80) = 1.39 RC          Elmore: Σ R_shared · C
unit nMOS R, pMOS 2R per width; C per width (gate and diffusion); τ = 3RC
inverter: d = h + 1;  FO4 = 5τ
NANDn: g=(n+2)/3, p=n   NORn: g=(2n+1)/3, p=n   AOI21: 2 and 5/3, p=7/3   AOI22: 2, p=4
d = gh + p;  G=Πg; B=Πb; H=Cout/Cin; F=GBH; P=Σp
f̂ = F^(1/N);  D̂ = N F^(1/N) + P;  Cin,i = g_i Cout,i / f̂
best stage effort ρ ≈ 3.59 (p_inv = 1), use ≈ 4;  N̂ ≈ log4 F
```

## Practice problems

**1.** A 2 kΩ effective resistance drives 10 fF. Estimate the 50% delay and the 20–80% transition time (one-pole model).
**Solution.** RC = 2 kΩ × 10 fF = 20 ps. t50 = 0.69 × 20 = 13.9 ps; t(20–80) = ln 4 × 20 = 27.7 ps.

**2.** Derive g and p of a 3-input NOR and a 4-input NAND.
**Solution.** NOR3: three series pMOS, each of width 6 (resistance 2R/6 = R/3, so the stack totals R); nMOS width 1. Cin = 6 + 1 = 7 → g = 7/3. Output diffusion: three nMOS drains (3C) + one pMOS drain (6C) = 9C → p = 3. NAND4: nMOS width 4, pMOS width 2: Cin = 6 → g = 2; output: 4 × 2C + 4C = 12C → p = 4.

**3.** Find the worst-case rising and falling Elmore delays (in RC) of a unit-sized NOR2 driving h identical NOR2s.
**Solution.** pMOS width 4 each (2R/4 = R/2, two in series = R), nMOS width 1. Load 5hC. Output node: two nMOS drains (1C + 1C) + the pMOS next to the output (4C) = 6C; internal pMOS node 4C. Rising (both pMOS on, internal node initially discharged): (R/2)(4C) + R(6 + 5h)C = (8 + 5h)RC. Falling (one nMOS, R): (6 + 5h)RC.

**4.** A path has G = 3, B = 4, H = 25. How many stages minimize delay, and what is the delay if every stage has p = 1?
**Solution.** F = 300. N̂ = log_3.59 300 = 4.46 (log4 300 = 4.1). N = 4: f = 300^(1/4) = 4.16, D = 16.6 + 4 = 20.6 τ. N = 5: f = 3.13, D = 15.6 + 5 = 20.6 τ. Both give about 20.6 τ; pick 4 (fewer gates) unless the polarity requires 5.

**5.** An inverter (Cin = 5) drives a NAND3, which drives an inverter loaded by 180. Size the path for minimum delay.
**Solution.** G = 1 · 5/3 · 1 = 5/3, H = 180/5 = 36, B = 1, F = 60, f̂ = 60^(1/3) = 3.91, P = 1 + 3 + 1 = 5, D = 3 × 3.91 + 5 = 16.7 τ. Backwards: last inverter Cin = 180/3.91 = 46.0 (nMOS 15.3, pMOS 30.7); NAND3 Cin = (5/3)(46.0)/3.91 = 19.6 (scale 19.6/5 = 3.91: nMOS 11.7, pMOS 7.8); first inverter Cin = 19.6/3.91 = 5.0 ✓.

**6.** A NAND2 must drive a load 64× its input capacitance. Is it worth adding inverters, and how many?
**Solution.** Alone: d = (4/3)(64) + 2 = 87.3 τ. The added inverters must preserve polarity, so add an even number. F = 85.3. N = 3: 3 × 85.3^(1/3) + 2 + 2 = 17.2 τ; N = 5: 5 × 85.3^(1/5) + 2 + 4 = 18.2 τ. Add two inverters (N = 3): about 5× faster.

**7.** Explain why the optimum stage effort is about 3.6 instead of e when parasitics are included.
**Solution.** Each extra stage costs p_inv of fixed delay. Minimizing N F^(1/N) + N p_inv gives p_inv + ρ(1 − ln ρ) = 0; with p_inv = 1 the root is ρ ≈ 3.59. Larger parasitics make stages more expensive, so fewer, harder-working stages are optimal.

**8.** Using the NLDM table of example 4.6, estimate the delay for slew 50 ps and load 15 fF.
**Solution.** The slew is on a grid point, so only load interpolation is needed: 30 + (52 − 30)(15 − 5)/15 = 30 + 14.67 = 44.7 ps.

## Paired lab

One-pole delay and equal logical effort. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/04-delay.py)
- [Rust](../examples/rust/04-delay.rs)
