# 8. Circuit Simulation

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Read and write a SPICE netlist: elements, sources, models, subcircuits, parameters, analyses and measurements, with correct units.
- Choose between operating-point, DC sweep, transient and AC analyses, and know what the simulator does numerically in each.
- Explain the MOSFET model hierarchy (Level 1, Levels 2/3, BSIM) and the role of diffusion-capacitance parameters and process corners.
- Characterise a process: I–V curves, threshold, gate and diffusion capacitance, effective resistance, FO4 delay.
- Characterise circuits: path delay, DC transfer, logical effort and parasitic delay by fitting, energy, mismatch and Monte Carlo.
- Model interconnect with RC segments and judge convergence, and recognise common simulation mistakes.

## 8.1 Purpose and abstraction

Circuit simulation solves for node voltages and branch currents of a transistor-level netlist, given device models and stimuli. It answers questions logic simulation cannot: exact delays and slews, noise margins, charge sharing, power, analog behaviour. The price is speed: a transistor-level simulation of thousands of devices is practical, millions usually are not, so designers simulate critical paths, cells and small blocks, and use the results to build faster gate-level models (timing libraries, Chapter 14).

SPICE (Simulation Program with Integrated Circuit Emphasis, Berkeley, 1970s) is the ancestor of nearly all such tools. Commercial versions (HSPICE, Spectre and others) and open ones (ngspice, Xyce) share its netlist style with dialect differences. The examples below use HSPICE-style syntax; check your simulator's manual for differences in parameter and measurement syntax.

A simulation is only as good as three inputs: the **device models** (from the foundry), the **netlist** (including extracted parasitics), and the **stimulus and load** (realistic input slopes and output loads). Record all three, plus corner, temperature and analysis options, so a result can be reproduced.

## 8.2 SPICE analysis choices

### Netlist structure

```spice
* The FIRST line is always the title; SPICE ignores it as a statement.
* Lines starting with * are comments; $ starts an inline comment (HSPICE).
* A line starting with + continues the previous line.
* Element lines: the first letter selects the element type.
*   R resistor, C capacitor, L inductor, K mutual inductance
*   V voltage source, I current source
*   E/G voltage-/current-controlled voltage/current sources (VCVS/VCCS), F/H CCCS/CCVS
*   M MOSFET, D diode, Q BJT, X subcircuit instance
* Node 0 is ground. Every node needs a DC path to ground.
.end
```

**Units and suffixes** (case-insensitive): f = 10⁻¹⁵, p = 10⁻¹², n = 10⁻⁹, u = 10⁻⁶, m = 10⁻³, k = 10³, meg (or x in some dialects) = 10⁶, g = 10⁹, t = 10¹². Letters after the suffix are ignored, so `10fF` is 10 fF. Trap: `1M` is 1 milli, not 1 mega.

**MOSFET element:** `Mname drain gate source body model W=... L=... AD=... AS=... PD=... PS=...`. AD/AS are drain/source diffusion areas and PD/PS their perimeters; they determine diffusion capacitance.

**Independent sources** take a DC value, an AC magnitude for AC analysis, and/or a transient waveform:

- `PULSE(v1 v2 tdelay trise tfall pwidth period)`
- `PWL(t1 v1 t2 v2 ...)` piecewise linear
- `SIN(voffset vamplitude freq)`

**Control statements:** `.model`, `.include 'file'`, `.lib 'file' corner`, `.param name=value` (expressions in single quotes, e.g. `'SUPPLY/2'`), `.subckt name ports [params] ... .ends`, `.global`, `.temp`, `.option`, `.ic`/`.nodeset`, analyses, `.print`/`.probe`, `.measure`, `.end`.

### The analyses

| Analysis | Statement | What is solved | Typical use |
|---|---|---|---|
| Operating point | `.op` | Nonlinear DC equations, capacitors open, inductors shorted | Bias currents, leakage, sanity check |
| DC sweep | `.dc src start stop step [src2 ...]` | A sequence of operating points | I–V curves, inverter transfer curve, noise margins |
| Transient | `.tran tstep tstop` | Nonlinear differential equations in time | Delay, slew, power, charge sharing, glitches |
| AC | `.ac dec npts fstart fstop` | Small-signal linear circuit at the operating point, complex phasors | Frequency response, bandwidth, gain (analog) |

**How the simulator works.** SPICE writes Kirchhoff's current law at every node (modified nodal analysis). Nonlinear devices make the equations nonlinear, so the operating point is found by **Newton–Raphson** iteration: linearise each device at the current guess, solve the linear system, repeat until changes fall below tolerances (`reltol`, `abstol`, `vntol`). If it fails to converge, help it with `.nodeset` guesses, gmin stepping or source ramping. A **transient** analysis converts capacitor equations i = C·dv/dt into algebraic ones at each time step using an implicit integration method (backward Euler, trapezoidal, or Gear), runs Newton–Raphson at each step, and adapts the step size by estimating the local truncation error; the `tstep` you give is mainly a print interval and an initial suggestion. An **AC** analysis linearises around the `.op` solution, so it says nothing about large-signal switching.

### Example netlist: a check against an analytic answer

```spice
* RC step response: compare with tpd = ln(2)*R*C
vin in 0 pwl(0 0 10p 0 11p 1.0) ac 1
r1 in out 2k
c1 out 0 10f
.tran 0.1p 200p
.ac dec 20 100meg 100g
.measure tran t50 trig v(in) val=0.5 rise=1 targ v(out) val=0.5 rise=1
.end
```

Expected: R·C = 2 kΩ × 10 fF = 20 ps, so t50 = ln 2 × 20 ps = 13.9 ps (the 1 ps input ramp changes this by well under 0.1 ps), and the AC 3 dB frequency is 1/(2πRC) = 7.96 GHz. Running a circuit with a known answer first catches unit, model and timestep mistakes.

## 8.3 Device models

A **compact model** is a set of equations, with fitted parameters, that gives a transistor's terminal currents and charges as functions of terminal voltages, geometry and temperature. The `.model` card selects the equation set by `level`.

**Level 1 (Shichman–Hodges).** The long-channel square law of Chapter 2:

```text
Cutoff      Vgs < Vt:            Ids = 0
Linear      Vds < Vgs − Vt:      Ids = KP·(W/Leff)·[(Vgs − Vt)·Vds − Vds²/2]·(1 + λ·Vds)
Saturation  Vds ≥ Vgs − Vt:      Ids = (KP/2)·(W/Leff)·(Vgs − Vt)²·(1 + λ·Vds)
Vt = VTO + γ·(√(PHI + Vsb) − √PHI),   Leff = L − 2·LD,   KP = µ·Cox
```

It is good for hand-calculation cross-checks and teaching, and badly wrong for modern short-channel devices (no velocity saturation, mobility degradation, DIBL or subthreshold current).

**Levels 2 and 3.** Add empirical short-channel corrections (velocity saturation, mobility degradation, short-channel threshold effects). Historical now.

**BSIM** (Berkeley Short-channel IGFET Model) family: BSIM3v3 (HSPICE levels 49/53) and BSIM4 (level 54) are physics-based models with well over a hundred parameters covering velocity saturation, mobility degradation by vertical field, DIBL, channel-length modulation, subthreshold conduction, gate and junction leakage (BSIM4), and charge-based capacitance. Foundries often supply **binned** models: separate parameter sets for ranges of W and L. Later device structures got their own standard models (for example BSIM-SOI, and BSIM-CMG for FinFETs; companion material).

**Diffusion capacitance.** Junction capacitance is modelled per unit area (CJ) and per unit sidewall perimeter (CJSW, plus CJSWG for the gate-side edge), each with a voltage dependence C = C₀ / (1 + Vr/PB)^M for reverse bias Vr. The model computes it from AD, AS, PD, PS on each transistor. If those are omitted, many simulators assume zero diffusion area, so delay is underestimated. Layout extraction fills them in; for schematics, estimate them from the diffusion layout style (shared versus unshared contacts).

**Corners and temperature.** Foundries ship `.lib` sections such as TT, FF, SS, FS, SF (Chapter 7). Select with `.lib 'models.lib' SS`, and set temperature with `.temp 125`. Simulate every corner that matters for the check being made.

## 8.4 Characterizing devices

The goal is a small set of numbers that summarise a process for hand analysis, and a check that the models behave as expected.

### Example netlist: I–V curves

```spice
* nMOS output characteristics with an illustrative Level 1 model
.model nfet nmos level=1 vto=0.4 kp=200u lambda=0.1
vds d 0 1.0
vgs g 0 1.0
m1 d g 0 0 nfet w=0.4u l=0.1u
.dc vds 0 1.0 0.02 vgs 0.4 1.0 0.2
.print dc i(vds)
.end
```

The nested sweep gives one curve of Ids versus Vds for each Vgs. SPICE reports the current *into* the positive terminal of a source, so i(vds) is negative when the source supplies current.

### Quantities to extract

- **On current** Ion: Ids at Vgs = Vds = VDD, per µm of width. **Off current** Ioff: Ids at Vgs = 0, Vds = VDD. **Subthreshold slope**: mV per decade of current from a log plot of Ids versus Vgs at low Vgs.
- **Threshold voltage.** Depends on the extraction convention: the **constant-current** method defines Vt as the Vgs where Ids = I_crit·(W/L) (I_crit around 0.1 µA is common); the **linear-extrapolation** method extrapolates the linear-region Ids–Vgs curve at its maximum slope to zero current. They can differ by tens of mV; quote the method with the number.
- **Gate capacitance** per µm of width. One method: drive the gate with a linear ramp and measure average current, C = I/(dV/dt). Another: find the load capacitor that gives the same delay from a reference driver as the transistor's gate does. Gate capacitance is voltage-dependent, so an "effective" value for switching is what matters for delay.
- **Diffusion (parasitic) capacitance** per µm, for contacted and shared diffusion, measured the same way on a drain.
- **Effective resistance** R·µm. Simulate a gate driving several load capacitances and take the slope of delay versus load: R = Δt_pd/ΔC. This uses the convention t_pd ≈ R·C, the one matching Elmore and logical-effort models; a convention using ln 2 gives a different R, so be consistent.
- **FO4 inverter delay**, the standard single-number speed metric (Section 8.5).
- **Sensitivity**: repeat at each corner, VDD and temperature to see how delay, Ion and Ioff move.

## 8.5 Characterizing a cell

### FO4 delay measurement

The **fanout-of-4 (FO4) delay** is the delay of an inverter driving four copies of itself. It is used to compare processes and to express designs in process-independent units (a cycle of "20 FO4"). Measurement rules: the input must have a realistic slope (so generate it with a preceding inverter, never an ideal step), and the device under test must see a realistic load (whose own load also matters, because of Miller coupling from its switching output).

```spice
* FO4 inverter delay (HSPICE-style; illustrative Level 1 models)
.param SUPPLY=1.0 WN=0.2u WP=0.4u
.model nfet nmos level=1 vto=0.4 kp=200u lambda=0.1
.model pfet pmos level=1 vto=-0.4 kp=100u lambda=0.1
.subckt inv a y vdd s=1
mp y a vdd vdd pfet w='WP*s' l=0.1u
mn y a 0   0   nfet w='WN*s' l=0.1u
.ends
vdd vdd 0 'SUPPLY'
vin a 0 pulse(0 'SUPPLY' 100p 20p 20p 480p 1n)
x1 a b vdd inv s=1     $ shapes the input slope
x2 b c vdd inv s=4     $ shapes the input slope
x3 c d vdd inv s=16    $ device under test
x4 d e vdd inv s=64    $ load: fanout of 4
x5 e f vdd inv s=256   $ load on the load
.tran 1p 1.2n
.measure tran tpdf trig v(c) val='SUPPLY/2' rise=1 targ v(d) val='SUPPLY/2' fall=1
.measure tran tpdr trig v(c) val='SUPPLY/2' fall=1 targ v(d) val='SUPPLY/2' rise=1
.measure tran tpd  param='(tpdr+tpdf)/2'
.end
```

Each stage is four times larger than the one before, so every stage has electrical effort 4. The average of rising and falling delays is the FO4 delay. As a rough rule of thumb, FO4 delay in picoseconds is a fraction of a picosecond per nanometre of gate length (very roughly 0.3–0.5 ps/nm for the bulk processes of this book's era); always measure rather than assume.

### DC transfer characteristics

Sweep the input of a gate with `.dc` and record the output to get the voltage transfer curve. The switching threshold Vinv is where Vout = Vin; noise margins come from the unity-gain points (where dVout/dVin = −1): NMH = VOH − VIH, NML = VIL − VOL (Chapter 2). For multi-input gates, the curve depends on which input switches and on the others' values.

### Logical effort by fitting

The logical-effort model says the delay of a gate is d_abs = τ·(g·h + p). Simulate the gate at two or more electrical efforts h (using FO-h loads and shaped inputs), fit a straight line delay = slope·h + intercept, and read off:

```text
inverter:  slope = τ (since g_inv = 1),   intercept = p_inv·τ
other gate: g = slope/τ,                   p = intercept/τ
```

Average rising and falling delays, or keep them separate to get g_u and g_d for skewed gates (Chapter 9). Simulated values usually differ from the "ideal" (n+2)/3 and similar estimates because of velocity saturation and real capacitances.

### Power and energy

Energy drawn from the supply over an interval is E = VDD·∫ i_VDD dt. In HSPICE, `.measure tran q integ i(vdd) from=t1 to=t2` gives the charge, or measure average power directly. Separate dynamic from static parts by measuring the static (leakage) current when inputs are steady. Measure energy per transition for both output edges; a rising output draws C·VDD² from the supply, a falling output draws none from it but dissipates the stored energy.

### Mismatch and Monte Carlo

**Mismatch simulation**: deliberately offset device parameters (for example Vt by +kσ on one side of a sense amplifier and −kσ on the other) to check that the circuit still resolves correctly. **Monte Carlo simulation**: draw random parameters each run, repeat N times, examine the distribution of a measured quantity.

```spice
* Monte Carlo sketch (HSPICE-style): global and local Vt variation on the DUT
.param dvgn = agauss(0, 0.030, 3)   $ global nMOS shift: sigma 10 mV, shared by every nMOS using it
.param dvgp = agauss(0, 0.030, 3)   $ global pMOS shift: sigma 10 mV
.param dvn3 = agauss(0, 0.015, 3)   $ local: sigma 5 mV, DUT nMOS only
.param dvp3 = agauss(0, 0.015, 3)   $ local: sigma 5 mV, DUT pMOS only
* ...DUT transistors written out with  delvto='dvgn+dvn3'  and  delvto='dvgp+dvp3'
.tran 1p 1.2n sweep monte=500
.measure tran tpdf trig v(c) val=0.5 rise=1 targ v(d) val=0.5 fall=1
```

Here `agauss(nominal, variation, nsigma)` means the given variation corresponds to nsigma standard deviations. A random parameter declared once at the top level takes one value per sample, so it models global (correlated) variation; independent mismatch needs a separate random variable per device, which foundry statistical models normally provide. Statistical accuracy is limited by sample count (worked example 4).

## 8.6 Interconnect simulation

A wire is a distributed RC line (RLC for long, wide, fast wires such as clocks and power). Extraction gives resistance and capacitance (to ground and to neighbours) per segment. A simulator represents it as a ladder of lumped segments: an **L-segment** puts R then the whole segment C at the far end; a **π-segment** splits each segment's C in half at both ends and converges much faster. Choose the number of segments by checking that the measured delay stops changing (worked example 3). The distributed-line 50% delay is about 0.38·R·C for a step input with no driver resistance, versus 0.69·R·C if all the capacitance were lumped at the end; the Elmore delay of the distributed line is R·C/2.

Include coupling capacitance to neighbours and simulate the worst-case aggressor switching (opposite direction can effectively double the coupling capacitance; same direction removes it, Chapter 6). Compare a reduced network against a detailed one at the nodes that matter before trusting the reduction.

## 8.7 Pitfalls

- **Unit suffix errors**: `1M` is a milliohm, write `1meg`; a forgotten `u` makes a 1-metre transistor.
- **No DC path to ground**: a node connected only to capacitors or gates makes the operating point singular ("no DC path to ground"). Add a large resistor or fix the connection.
- **Voltage-source loops** (two ideal sources in parallel, or an ideal source across an ideal inductor) are illegal.
- **Wrong body connection**: a pMOS body tied to ground, or nMOS bodies not at the substrate voltage, gives forward-biased junctions or wrong Vt.
- **Missing AD/AS/PD/PS**: underestimates diffusion capacitance and delay.
- **Ideal step inputs**: a zero-rise-time input gives optimistic delay; shape inputs with real gates.
- **Measuring at inconsistent thresholds**: delay is 50%-to-50%; slew often 20–80% or 10–90%; match the library convention.
- **Only the typical corner**: sign-off needs the corners of Chapter 7.
- **Trusting tight timesteps over correct models**: a smaller `tstep` cannot fix a wrong model; nonconvergence is a numerical problem, not proof that silicon oscillates. Cross-check with a circuit whose answer you know.
- **Initial conditions**: a dynamic or bistable circuit may need `.ic` to start in a defined state; otherwise SPICE finds a metastable or arbitrary operating point.

## Worked examples

### Example 1: Hand-checking the I–V netlist

For the Level 1 nMOS above (KP = 200 µA/V², W/L = 0.4/0.1 = 4, Vt = 0.4 V, λ = 0.1 V⁻¹), predict Ids at Vgs = 1.0 V for Vds = 1.0 V, 0.6 V and 0.1 V.

```text
β = KP·W/L = 200 µA/V² × 4 = 800 µA/V²;   Vgs − Vt = 0.6 V
Vds = 1.0 V (saturation, 1.0 ≥ 0.6):  Ids = 400µ × 0.36 × (1 + 0.1) = 158.4 µA
Vds = 0.6 V (edge of saturation):     Ids = 400µ × 0.36 × (1 + 0.06) = 152.6 µA
Vds = 0.1 V (linear):  Ids = 800µ × (0.6×0.1 − 0.1²/2) × (1 + 0.01) = 44.4 µA
```

If the simulator prints values far from these, suspect units (a missing `u` on W), the model level, or Leff = L − 2·LD with a non-zero LD.

### Example 2: Extracting logical effort from simulation

Simulated average delays (with shaped inputs) at electrical efforts h = 1 and h = 4:

| Gate | d(h=1) | d(h=4) |
|---|---|---|
| Inverter | 11.0 ps | 23.0 ps |
| NAND2 | 16.0 ps | 31.0 ps |

```text
Inverter: slope = (23 − 11)/3 = 4.0 ps = τ;    p_inv = (11 − 4)/4 = 1.75
NAND2:    slope = (31 − 16)/3 = 5.0 ps;  g = 5/4 = 1.25
          intercept = 16 − 5 = 11 ps;    p = 11/4 = 2.75 (in units of τ)
FO4 delay = inverter at h = 4 = 23 ps (= τ·(4 + p_inv) = 4 × 5.75)
```

The NAND2's g = 1.25 is below the textbook estimate 4/3 because velocity-saturated series transistors degrade less than the simple model predicts. Use the simulated values for sizing in this process.

### Example 3: How many RC segments?

A wire with total R and C is driven by an ideal step. Simulating ladders with N segments gives the 50% delay (in units of R·C; computed numerically):

| N | L-segments | π-segments |
|---|---|---|
| 1 | 0.693 | 0.347 |
| 2 | 0.556 | 0.375 |
| 4 | 0.471 | 0.378 |
| 8 | 0.426 | 0.379 |
| 32 | 0.391 | 0.379 |

The π ladder converges to the distributed answer (≈ 0.38 RC) within 1% by N = 4; the L ladder is still 3% high at N = 32. A single lumped capacitor at the end overestimates delay by 83%. Lesson: use π segments, and increase N until the measurement stops changing.

### Example 4: Monte Carlo sample counts

A 1000-sample Monte Carlo run shows 3 timing failures. Estimate the failure probability and its uncertainty.

```text
p̂ = 3/1000 = 0.003;  standard error = √(p̂(1 − p̂)/N) = √(0.003 × 0.997/1000) = 0.0017
```

The estimate is 0.3% ± 0.17% (1σ): very uncertain. To estimate p ≈ 0.00135 (the 3σ tail) to ±10% relative (1σ) needs N ≈ (1 − p)/(p × 0.1²) ≈ 74,000 samples. Zero failures in N runs only shows p < 3/N at about 95% confidence (the "rule of three"), so 1000 clean runs bounds p below 0.3%, not below 10⁻⁶.

## Common mistakes and exam traps

- `.ac` results are small-signal: they cannot show switching delay or large-signal distortion.
- In `.dc` nested sweeps, the first source is the inner (fast) sweep.
- `tstep` in `.tran` does not fix the internal timestep; tolerances and step control do.
- Threshold voltage, effective resistance and FO4 all depend on measurement convention; state it.
- Monte Carlo with global-only variation hides mismatch; with local-only variation it misses die-to-die shifts.

## Summary / cheat sheet

```text
Netlist: title line; * comment; + continuation; node 0 = ground; .end
Units: f p n u m k meg g t   (M = milli!)
Elements: R C L V I E F G H; M d g s b model W L AD AS PD PS; X subckt
Sources: DC, AC mag, PULSE(v1 v2 td tr tf pw per), PWL(t v ...), SIN(vo va f)
Analyses: .op | .dc src a b step | .tran tstep tstop | .ac dec n f1 f2
Numerics: Newton–Raphson for nonlinear DC; implicit integration + adaptive step for transient
Models: Level 1 square law (KP, VTO, LAMBDA, GAMMA, PHI, LD); Level 2/3 empirical; BSIM3/4 physics, binned
Diffusion cap: CJ·AD + CJSW·PD, C = C0/(1+V/PB)^M
Characterise: Ion, Ioff, slope, Vt (method!), Cg, Cdiff, R = Δt/ΔC, FO4 (shaped input, real load)
Logical effort: delay vs h is a line; slope/τ = g, intercept/τ = p
Energy: E = VDD ∫ i dt
Wires: π segments; distributed 50% ≈ 0.38 RC, lumped 0.69 RC, Elmore RC/2
Monte Carlo: SE = √(p(1−p)/N); zero fails ⇒ p < 3/N (95%)
```

## Practice problems

**1.** Find the errors in this netlist intended to model a 1 MΩ resistor feeding a 5 fF capacitor from a 1 V step.

```spice
v1 in 0 pwl(0 0 1p 1)
r1 in out 1M
c1 out 0 5f
.tran 1p 10n
.end
```

**Solution.** (1) The first line is treated as the title, so the source `v1` is silently ignored, leaving `in` floating; add a title line. (2) `1M` is 1 milliohm; write `1meg`. With 1 MΩ and 5 fF, RC = 5 ns, so the 10 ns transient covers two time constants, enough to see the 50% point at 3.47 ns.

**2.** An inverter's measured delay is 18 ps with an extra 2 fF load and 30 ps with an extra 6 fF load. What is its effective resistance, and what delay do you predict with 10 fF?

**Solution.** R = Δt/ΔC = (30 − 18) ps / 4 fF = 3 ps/fF = 3 kΩ. The intercept at zero extra load is 18 − 3×2 = 12 ps (parasitic plus internal). At 10 fF: 12 + 30 = 42 ps, using the t ≈ R·C convention.

**3.** Why must an FO4 measurement include an inverter after the load inverters, and inverters before the device under test?

**Solution.** The preceding inverters give the device under test a realistic input slope; an ideal step would turn its transistor fully on instantly and underestimate delay. The load inverters' input capacitance depends on their own switching (Miller effect on gate–drain capacitance), which depends on what they drive; terminating them with a further stage makes their output transitions, and hence their effective input capacitance, realistic.

**4.** Write `.dc` statements to (a) sweep an inverter's input from 0 to 1.2 V in 10 mV steps, and (b) produce nMOS Ids–Vgs curves for Vds = 0.1 V and 1.2 V. What is each used for?

**Solution.** (a) `.dc vin 0 1.2 0.01`: the voltage transfer curve, giving Vinv and noise margins. (b) `.dc vgs 0 1.2 0.01 vds 0.1 1.2 1.1` (inner sweep Vgs, outer Vds stepping 0.1 then 1.2): the Vds = 0.1 V curve gives linear-region threshold extraction; the high-Vds curve on a log scale gives subthreshold slope, Ioff (at Vgs = 0) and DIBL (comparing the two curves).

**5.** Two engineers report Vt = 0.32 V and Vt = 0.36 V for the same transistor and model. Is one of them wrong?

**Solution.** Not necessarily. Threshold is defined by an extraction convention: constant-current (Vgs at Ids = I_crit·W/L, which depends on I_crit) and linear extrapolation at maximum transconductance give different values for the same device, often by tens of mV. Compare only values extracted the same way.

**6.** A designer runs 300 Monte Carlo samples of an SRAM read and sees no failures, then claims a failure rate below 10⁻⁶ per cell. Evaluate the claim.

**Solution.** Zero failures in 300 samples bounds the failure probability below about 3/300 = 1% at 95% confidence. Demonstrating 10⁻⁶ would need millions of samples (about 3×10⁶ clean runs for the same confidence) or a variance-reduction method such as importance sampling. The claim is unsupported.

**7.** A 2 mm wire has R = 400 Ω and C = 300 fF total and is driven by an ideal step. Estimate its 50% delay as distributed, and the error if modelled as one lumped RC.

**Solution.** RC = 400 × 300 fF = 120 ps. Distributed: 0.38 × 120 ≈ 46 ps. One lumped segment with all C at the end: 0.69 × 120 = 83 ps, about 83% too slow. A 3–4 segment π model would be within about 1%.

## Check yourself

Why compare a transient simulation to a one-pole RC analytic result? To isolate model, unit, and timestep mistakes before interpreting unfamiliar waveforms. The netlist in Section 8.2 should give 13.9 ps; anything else points to a setup error rather than a circuit insight.

## Paired lab

Euler convergence against exact RC transient. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/08-simulation.py)
- [Rust](../examples/rust/08-simulation.rs)
