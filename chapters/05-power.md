# 5. Power

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

**Learning outcomes.** After this chapter you should be able to:

- distinguish energy, average power and peak power, and compute each for a CMOS block;
- derive P = αCVDD²f from charge flow and compute activity factors from signal probabilities;
- explain glitching and short-circuit power and estimate when they matter;
- name the static leakage mechanisms (subthreshold, gate, junction), their dependence on Vt, temperature and voltage, and estimate leakage changes with the subthreshold slope;
- derive the minimum energy-delay supply voltage and reason about energy–delay trade-offs;
- choose and quantify low-power techniques: clock gating, voltage scaling, DVFS, power gating, multi-Vt, body bias, parallelism.

## 5.1 Energy, average power, peaks

- **Instantaneous power** drawn from a supply: P(t) = I_DD(t) · VDD.
- **Energy** over an interval T: E = ∫ P(t) dt (joules). Battery life depends on energy per task.
- **Average power**: P_avg = E / T (watts). It sets battery drain and heat-sink/package cost.
- **Peak power** sets supply-network sizing, IR drop and di/dt noise (chapter 13); it can be many times the average.
- Power of a resistor: P = I²R = V²/R. A capacitor charged to V stores E = ½CV².

Total power is usually split as

```text
P_total = P_dynamic + P_static
P_dynamic = P_switching + P_short-circuit
P_static  = (I_sub + I_gate + I_junct + I_contention) · VDD
```

When comparing designs, compare **energy per operation** (or per task) at the required throughput, not raw power: a design that is twice as fast at 1.5× the power uses less energy per task.

## 5.2 Activity and dynamic consumption

**Derivation of switching power.** Charge a load C from 0 to VDD through the pMOS. The supply delivers charge Q = C·VDD at voltage VDD, so it supplies energy E = Q·VDD = C·VDD². Half (½CVDD²) ends up stored on the capacitor; the other half is burned in the pMOS resistance (independent of its value). On the following discharge, the stored ½CVDD² is burned in the nMOS. So **each 0→1→0 cycle costs CVDD²** from the supply.

If a node makes a 0→1 transition with probability α per clock cycle (the **activity factor**) and the clock frequency is f:

```text
P_switching = α · C · VDD² · f
```

- A clock has α = 1 (rises every cycle). Random data that changes independently each cycle has α = 0.25 (needs a 0 then a 1). Typical logic averages α ≈ 0.1 or less.
- C includes gate, diffusion and wire capacitance of the switched node.
- Convention trap: some texts count every transition (both edges) and write P = ½ α′ C V² f with α′ = 2α. Check which definition a question uses.

**Activity from signal probabilities.** Let P_i = probability that node i is 1. If successive cycles are independent, a 0→1 transition needs 0 then 1:

```text
α_i = (1 − P_i) · P_i
```

Propagation rules for independent inputs:

```text
NOT:   P_Y = 1 − P_A
AND:   P_Y = P_A · P_B             NAND: 1 − P_A·P_B
OR:    P_Y = 1 − (1−P_A)(1−P_B)    NOR:  (1−P_A)(1−P_B)
XOR:   P_Y = P_A(1−P_B) + P_B(1−P_A)
```

With random inputs (P = ½): inverter α = 1/4; NAND2 and NOR2 α = 3/16; AND3 α = (1/8)(7/8) = 7/64; XOR2 α = 1/4. **Reconvergent fanout** (one signal reaching a gate by two paths) makes inputs correlated and breaks these formulas; simulation with realistic vectors is then required.

### Worked example 5.1 — activity of a small circuit

n1 = NAND(A, B), n2 = NOR(n1, C), Y = NOT(n2). Inputs independent, P_A = P_B = 0.5, P_C = 0.2. Node capacitances 20 fF (n1), 15 fF (n2), 60 fF (Y). VDD = 1.0 V, f = 1 GHz.

```text
n1: P = 1 − 0.5·0.5 = 0.75        α = 0.75·0.25 = 0.1875
n2: P = (1 − 0.75)(1 − 0.2) = 0.2  α = 0.2·0.8  = 0.16
Y : P = 1 − 0.2 = 0.8             α = 0.8·0.2  = 0.16
P = (0.1875·20 + 0.16·15 + 0.16·60) fF · (1 V)² · 1 GHz
  = (3.75 + 2.4 + 9.6) fF·V²·GHz = 15.75 µW
```

**Glitching.** Unequal path delays make a node switch several times in a cycle before settling; each spurious 0→1 costs CV² like a real one. Example: Y = A AND (NOT A, through an inverter). Logically Y is always 0 (α = 0), but each time A rises, Y goes high for one inverter delay; with random A, P(A rises) = 0.25 per cycle, so the real α of Y is 0.25. Glitches grow with logic depth (ripple-carry adders, array multipliers). Remedies: balance path delays, reduce depth, pipeline/latch to filter, or block early inputs.

**Short-circuit power.** During an input transition both the nMOS and pMOS conduct for the time the input is between Vtn and VDD − |Vtp|, creating a VDD-to-GND current. A classic estimate for a symmetric unloaded inverter (Veendrick) is

```text
P_sc ≈ (β/12) · (VDD − 2Vt)³ · (t_rf / T)
```

where t_rf is the input rise/fall time and T the period. Example: β = 200 µA/V², VDD = 1.0 V, Vt = 0.3 V, t_rf = 50 ps, T = 1 ns → (200 µ/12)(0.4)³(0.05) = 53 nW, versus 2.5 µW switching power for a 10 fF node with α = 0.25 at the same supply and frequency (about 2%). Keeping input and output edge rates comparable keeps short-circuit power below about 10% of dynamic power; it vanishes when VDD < Vtn + |Vtp|.

**Capacitance, voltage, frequency levers.** Reduce C by smaller gates (don't over-size off-critical paths), shorter wires, better floorplanning. Voltage is the strongest lever because of the square. Frequency reduction alone saves power but not energy per operation (the same work just takes longer), unless it enables a lower VDD.

**Resonant clocking** (companion note): an inductor resonating with clock capacitance recycles part of the ½CV² each cycle instead of dumping it, saving clock power at a fixed frequency.

## 5.3 Standby consumption

Static power flows even when nothing switches.

**Subthreshold leakage** (dominant in many processes): an "off" transistor (Vgs < Vt) still conducts by diffusion:

```text
I_sub = I_off,0 · 10^((Vgs − Vt + η·Vds − k_γ·Vsb) / S) · (1 − e^(−Vds/vT))
S = n · vT · ln 10        subthreshold slope (mV per decade of current)
vT = kT/q ≈ 25.9 mV at 300 K;  n ≈ 1.3–1.5  ⇒  S ≈ 80–90 mV/decade at room temperature
```

- Each S millivolts reduction in Vt multiplies leakage by 10.
- **DIBL** (η term): higher Vds lowers Vt, so leakage rises with VDD faster than linearly.
- **Body effect**: a reverse source-body bias (Vsb > 0) raises Vt: ΔVt = γ(√(φs + Vsb) − √φs).
- **Temperature**: vT grows with T (S at 100 °C with n = 1.4 is about 104 mV/dec versus 83 mV/dec at 27 °C) and Vt drops, so leakage rises steeply with temperature (often several × from room temperature to a hot die). This can cause thermal runaway.
- **Stack effect**: two series off transistors leak far less (often around an order of magnitude) than one, because the intermediate node rises, giving the upper device negative Vgs, reduced Vds (less DIBL) and body effect. NAND/NOR stacks and "stack forcing" exploit this.

**Gate leakage**: electrons tunnel through very thin gate oxide. It grows roughly exponentially as oxide thickness shrinks and with gate voltage; it is larger in nMOS than pMOS for SiO2. High-k gate dielectrics (e.g. hafnium-based) restore physical thickness and cut tunnelling.

**Junction leakage**: reverse-biased source/drain-to-body diodes leak (diffusion and generation currents, band-to-band tunnelling in heavily doped junctions, and gate-induced drain leakage, GIDL). Usually smaller than subthreshold leakage but increased by heavy halo doping and reverse body bias.

**Contention current**: ratioed circuits (pseudo-nMOS, current-mode logic) draw static current by design.

Static power: P_static = I_leak · VDD. Use characterized values for the mode (active vs standby), corner and temperature in question.

### Worked example 5.2 — leakage sensitivity

Process with n = 1.4 at 300 K: S = 1.4 × 25.85 mV × 2.303 = 83.4 mV/decade.

```text
Lower Vt by 100 mV:          leakage × 10^(100/83.4) = × 15.8
Reverse body bias Vsb = 0.5 V, γ = 0.2 √V, φs = 0.8 V:
  ΔVt = 0.2 (√1.3 − √0.8) = 0.2 (1.140 − 0.894) = 49 mV
  leakage ÷ 10^(49/83.4) = ÷ 3.9
```

## 5.4 Using an energy–delay objective

Energy per operation of a block:

```text
E_op = E_dyn + E_static = α C VDD² + I_leak · VDD · t_cycle
```

Lowering VDD cuts E_dyn quadratically but slows gates (t_d grows, especially near Vt), so leakage is integrated over a longer cycle. Below some voltage (often near or below threshold) E_static dominates and total energy rises again: there is a **minimum-energy point**, usually at a supply in the subthreshold or near-threshold region, suitable only when speed does not matter.

**Energy-delay product (EDP).** To weight speed and energy equally, minimize EDP = E · t_d. Ignore leakage and use the alpha-power law for delay:

```text
E ∝ C VDD²            t_d ∝ C VDD / (VDD − Vt)^a      (a ≈ 2 long channel, 1–1.5 velocity saturated)
EDP ∝ VDD³ / (VDD − Vt)^a
d ln(EDP)/dVDD = 3/VDD − a/(VDD − Vt) = 0   ⇒   VDD,opt = 3·Vt / (3 − a)
```

For a = 2: VDD,opt = 3Vt; for a = 1.3 and Vt = 0.3 V: VDD,opt = 0.53 V. Real processes, including leakage, put the EDP optimum well below the nominal supply; designs run higher to meet performance.

**Minimum energy under a delay constraint.** The right question is usually: given a required delay, which combination of VDD, Vt and gate sizes gives the least energy? The optimum balances the marginal costs: at the optimum, the energy saved per unit delay added must be equal for every knob (sizing, VDD, Vt). Leakage typically ends up a significant fraction (tens of percent) of total power in an energy-optimal design, because lowering Vt buys speed that allows a lower VDD. Minimum-delay sizing (chapter 4) is very energy-inefficient: backing off a few percent in delay can save tens of percent in energy.

### Worked example 5.3 — block power, clock gating and DVFS

A block switches logic capacitance 1.5 nF with α = 0.1 and has a 0.4 nF clock network (α = 1). VDD = 0.9 V, f = 1.5 GHz, leakage current 150 mA.

```text
P_logic = 0.1 · 1.5 nF · 0.81 V² · 1.5 GHz = 0.182 W
P_clock = 1.0 · 0.4 nF · 0.81 · 1.5 GHz    = 0.486 W
P_leak  = 0.15 A · 0.9 V                   = 0.135 W
P_total                                     = 0.803 W
```

Clock gating: 0.3 nF of the clock load sits behind gates enabled only 30% of cycles; 0.1 nF always toggles.

```text
C_clk,eff = 0.1 + 0.3 · 0.3 = 0.19 nF  ⇒  P_clock = 0.19 nF · 0.81 · 1.5 GHz = 0.231 W
P_total = 0.182 + 0.231 + 0.135 = 0.548 W   (−32%)
```

DVFS at light load: half frequency (0.75 GHz) allows VDD = 0.72 V; assume leakage current falls to 60% (DIBL).

```text
dynamic scale = (0.72/0.9)² · 0.5 = 0.32  ⇒  (0.182 + 0.231) · 0.32 = 0.132 W
leakage = 0.6 · 0.15 A · 0.72 V = 0.065 W
P_total = 0.197 W at half throughput; energy per cycle falls to (0.197/0.75)/(0.548/1.5) = 72% of before
```

## 5.5 Architecture-level controls

**Clock gating.** AND the clock with an enable (using a latch-based integrated clock gating cell to avoid glitches) so idle registers and their clock tree branch stop toggling. It removes both clock power and data activity downstream. Cost: enable logic, clock skew/timing of the gater. It does nothing for leakage.

**Voltage scaling and multiple supplies.** Run non-critical blocks at a lower VDD (voltage islands); signals crossing from low to high VDD need **level shifters** (a low-VDD high level may not fully turn off the high-VDD pMOS). **Clustered voltage scaling** assigns low VDD to gates with slack.

**DVFS** (dynamic voltage and frequency scaling). The OS or a controller picks an operating point (f, VDD) for the current workload. Since P_dyn ∝ f·VDD² and the maximum f roughly tracks VDD, power scales roughly as the cube of frequency in the range where VDD can follow f. Transitions take microseconds (regulator settling, PLL relock). Compare "race to idle" (run fast, then power-gate) with "just in time" (run slow at low VDD): the latter wins when leakage in idle is small relative to the dynamic savings.

**Parallelism and pipelining.** Duplicating hardware lets each copy run at a lower frequency, so VDD can drop at constant throughput. Example: two copies at f/2 with VDD reduced from 1.2 V to 0.8 V and 15% overhead capacitance (muxes, wiring): P_new/P_old = 2.15·0.5·(0.8/1.2)² = 0.48. Pipelining similarly shortens each stage's logic so VDD can drop. Both cost area (and leakage).

**Power gating.** A high-Vt **sleep transistor** (header pMOS to VDD or footer nMOS to GND) disconnects an idle block, creating a "virtual" rail. Requirements: size the switch so its IR drop is small when on (e.g. a few % of VDD); **isolation cells** clamp the gated block's outputs to known values; **retention registers** (or saving state to memory) keep state that must survive; controlled wake-up limits inrush current and ground bounce (switches turned on in stages). **Break-even time**: gating pays only if the idle period exceeds E_overhead / (P_leak,saved).

**Multiple threshold voltages (multi-Vt / MTCMOS).** Use low-Vt cells only on critical paths and high-Vt cells (lower leakage by 10× or more, slower) everywhere else; tools swap cells after timing. MTCMOS combines low-Vt logic with high-Vt sleep transistors.

**Variable threshold (body bias).** **Reverse body bias** (RBB) in standby raises Vt to reduce leakage; **forward body bias** (FBB) lowers Vt for speed. Adaptive body bias can compensate process variation die by die. Needs triple-well or separate wells and bias generators; effectiveness shrinks as body-effect coefficient falls in advanced nodes.

**Input vector control.** In standby, drive the block inputs to the vector that maximizes stacked off-transistors, minimizing leakage.

**Power management modes.** Systems define states (active, idle with clock gated, sleep with power gating and retention, deep sleep with state saved off-chip); software moves between them.

### Worked example 5.4 — power-gating break-even

A block leaks 20 mW. When gated off, the header still leaks 1 mW. Waking it requires recharging its 2 nF virtual-VDD rail to 1.0 V (2 nJ) and switching 0.2 nF of header gate capacitance (0.2 nJ).

```text
E_overhead = 2.0 + 0.2 = 2.2 nJ
P_saved    = 20 − 1 = 19 mW
t_breakeven = 2.2 nJ / 19 mW = 116 ns
```

Gating is worthwhile only for idle periods well beyond about 0.1 µs (plus the wake-up latency must be tolerable).

## 5.6 Measurement traps

- Activity depends on the workload, input statistics, glitches and duty cycle; vectors that are too random or too quiet give wrong power.
- Know whether α counts only 0→1 events (P = αCV²f) or all toggles (P = ½α′CV²f).
- Lowering f alone does not reduce energy per operation.
- Leakage must be quoted at a temperature and corner; a cool-die measurement can understate hot leakage several-fold.
- Power gating, DVFS and level shifters have energy and latency overheads; check break-even.
- Short-circuit power grows with slow input edges; do not starve a large gate with a weak driver.
- Peak current, not average power, sizes the supply grid.

## 5.7 Historical context

Under classic (Dennard) scaling, VDD fell with feature size, so power density stayed roughly constant while frequency rose. From the mid-2000s, threshold voltages (and so VDD) stopped scaling because of leakage, and power density became the limiting factor; designers turned to multicore parallelism, aggressive clock and power gating, DVFS and multi-Vt libraries. Power, performance and cooling are now treated as coupled budgets.

## Common mistakes and exam traps

- The supply delivers CV² per charge-discharge cycle; ½CV² is the energy stored, not the energy drawn.
- α for a clock is 1, not 0.5 (with the 0→1 convention).
- Signal-probability formulas assume independent inputs; reconvergent fanout invalidates them.
- Static analysis gives α = 0 for a node that is logically constant but glitches in reality.
- Leakage rises exponentially as Vt drops and as temperature rises; static power cannot be treated as a constant.
- EDP optimum VDD = 3Vt/(3 − a) ignores leakage.

## Cheat sheet

```text
P_dyn = α C VDD² f       α = P(1−P) for independent cycles; clock α = 1; random data α = 1/4
energy drawn per 0→1→0: C VDD²; stored ½ C VDD²
NOT 1−P   AND P_A P_B   OR 1−(1−P_A)(1−P_B)   XOR P_A+P_B−2P_A P_B
P_sc ≈ (β/12)(VDD−2Vt)³ t_rf/T     (keep < ~10% of dynamic)
I_sub ∝ 10^((Vgs − Vt + ηVds)/S),  S = n vT ln10 ≈ 60n mV/dec at 300 K
ΔVt(body) = γ(√(φs+Vsb) − √φs)
E_op = αCV² + I_leak V t_cycle;   EDP optimum VDD = 3Vt/(3−a)
power gating break-even t = E_overhead / P_leak,saved
```

## Practice problems

**1.** At equal C, activity and frequency, what is dynamic power at 0.8 V relative to 1.0 V?
**Solution.** (0.8/1.0)² = 0.64×, excluding voltage-driven changes in other quantities (e.g. the frequency the circuit can reach).

**2.** Compute the activity factor of the output of a 3-input AND gate and of a 2-input XOR gate with independent random inputs.
**Solution.** AND3: P = (1/2)³ = 1/8, α = (7/8)(1/8) = 7/64 ≈ 0.109. XOR2: P = 0.5·0.5 + 0.5·0.5 = 1/2, α = 1/4.

**3.** A processor has an effective switched capacitance αC = 0.3 nF, VDD = 1.1 V and f = 2 GHz. Find dynamic power.
**Solution.** P = 0.3 nF × 1.21 V² × 2 GHz = 0.726 W.

**4.** A designer lowers Vt by 60 mV in a process with S = 90 mV/decade. By what factor does subthreshold leakage change?
**Solution.** 10^(60/90) = 4.64× more leakage.

**5.** Using the alpha-power delay model with a = 1.5 and Vt = 0.35 V (ignore leakage), find the VDD that minimizes the energy-delay product.
**Solution.** VDD,opt = 3Vt/(3 − a) = 3(0.35)/1.5 = 0.70 V.

**6.** A block leaking 50 mW can be power-gated, leaving 2 mW of leakage. Gating and waking cost 5 nJ in total. What is the minimum idle time for gating to save energy?
**Solution.** t = 5 nJ / (50 − 2) mW = 104 ns. Shorter idle periods should use clock gating only.

**7.** A workload needs 40% of peak throughput. Option A runs at full speed (1 GHz, 1.0 V) for 40% of the time and is power-gated otherwise; option B runs continuously at 0.4 GHz with VDD = 0.7 V. Ignoring leakage and gating overheads, compare dynamic energy for the same work.
**Solution.** The number of cycles is the same in both cases, and dynamic energy per cycle ∝ VDD². E_B/E_A = (0.7/1.0)² = 0.49: option B uses about half the dynamic energy. Option A's advantage appears only if leakage during B's longer active time outweighs this (high-leakage processes favour racing to idle).

**8.** A 32-bit adder has 2 pF of switched capacitance with average α = 0.15. Find the energy per addition at 0.9 V and at 0.6 V. Why can't you always run at 0.6 V?
**Solution.** E = αCV²: 0.15 × 2 pF × 0.81 = 0.243 pJ at 0.9 V; 0.15 × 2 pF × 0.36 = 0.108 pJ at 0.6 V (−56%). At 0.6 V the gates are much slower (smaller overdrive), so the adder may miss the cycle time, and leakage energy per operation grows because each operation takes longer.

## Paired lab

Trace energy from charging counts. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/05-power.py)
- [Rust](../examples/rust/05-power.rs)
