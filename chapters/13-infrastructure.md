# 13. Special-Purpose Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Compute junction temperature from a series thermal-resistance network, and size a heat sink for a temperature limit.
- Estimate IR drop on a power grid and L·di/dt noise through package inductance, and size on-chip decoupling capacitance for a current step.
- Compare H-trees, grids and hybrid clock networks; separate skew from jitter and put both into setup and hold budgets.
- Explain the blocks of a PLL and a DLL, compute a PLL output frequency, and say when to use each.
- Describe an I/O pad: bond pad, ESD protection, output driver, input receiver and level shifter. Pick and size a termination for a transmission line.
- Work basic numbers for a high-speed serial link (unit interval, coding overhead, BER), a ring oscillator and a bandgap reference.

## 13.1 Shared infrastructure

Clock, I/O, supply, and cooling blocks carry constraints for many logic paths at once. Plan them early and model the interface with package and board.

These subsystems are "infrastructure": no single one computes anything, but each limits every logic path on the die.

- **Packaging and cooling** sets how much power the chip can burn: maximum power = (allowed temperature rise) / (thermal resistance).
- **Power distribution** sets how much the supply droops. Every gate delay grows when its local VDD drops (Chapter 4), so supply noise turns into timing uncertainty.
- **Clock distribution** sets skew and jitter, which come straight out of the cycle time (Chapter 10).
- **I/O** sets how fast and how safely the chip talks to the board. ESD protection decides whether the chip survives being handled at all.

All four are designed together with the package and board. They also take a large share of area and power: a clock network can use a quarter or more of a high-performance chip's dynamic power, and the pad ring can decide the die size.

## 13.2 Package and thermal network

Estimate junction temperature with an explicitly bounded thermal model. A steady-state θJA estimate differs from transient hotspot analysis and depends on board, airflow, and package.

### Package styles

- **Through-hole** (DIP, PGA): pins go through board holes. Now mostly legacy or socketed.
- **Surface mount** with leads on the edges (QFP, SOIC, TSOP), or with a solder-ball array underneath (BGA). An area array gives far more connections than a perimeter.
- **Wire bond**: thin gold or copper wires join die pads to the package. Pads must sit on the die periphery. Each wire adds about 1 nH of inductance per mm of length.
- **Flip chip**: solder bumps across the whole die face connect straight to the package substrate. This gives thousands of short, low-inductance power and ground connections and frees the die from being pad-limited. It is the norm for large digital chips.
- **Multichip modules / system-in-package** put several dies in one package.

The package matters electrically (lead R, L and C; see 13.3 and 13.6), thermally (the heat path) and economically (package plus test can cost more than the die, Chapter 14).

### Thermal resistance

Heat flow behaves like current in a resistor network:

```text
temperature difference  ↔  voltage
power (heat flow, W)    ↔  current
thermal resistance θ    ↔  resistance   (unit °C/W, same as K/W)

ΔT = P · θ
```

The usual heat path is junction → case → heat sink → ambient air. Series resistances add:

```text
θJA = θJC + θCS + θSA
Tj  = Ta + P · θJA
```

- θJC: junction to case (die, attach material, package lid). Set by the package.
- θCS: case to sink (thermal grease or pad).
- θSA: sink to ambient. Set by heat-sink size, fins and airflow; usually the largest term and the one the system designer controls.

A bare package with no heat sink has a single datasheet value θJA, which depends strongly on board copper and airflow. Treat it as the condition-specific number it is.

**Why junction temperature matters.** Mobility falls as temperature rises, so gates slow down. Leakage rises roughly exponentially with temperature, so power rises, which raises temperature again (thermal runaway in the worst case). Wear-out mechanisms such as electromigration also speed up exponentially with temperature (Arrhenius behaviour). A common rule of thumb is that lifetime roughly halves for every 10 °C or so of extra temperature. Typical limits are Tj ≈ 85–125 °C, depending on product grade.

**Transient behaviour.** Package and sink also have thermal capacitance Cth (J/°C), so temperature responds with a time constant τ = θ·Cth: milliseconds for the die, seconds to minutes for a heat sink. A short power burst can therefore exceed the steady-state power budget without overheating. This is why "turbo" modes work. Local **hot spots** on the die can also be well above the average junction temperature that the simple network predicts.

### Worked example 1: sizing a heat sink

A processor dissipates P = 30 W. Package θJC = 0.5 °C/W, grease θCS = 0.2 °C/W. Ambient inside the box is Ta = 45 °C and the limit is Tj ≤ 100 °C. What θSA is required?

```text
θJA,max = (Tj,max − Ta) / P = (100 − 45) / 30 = 1.833 °C/W
θSA,max = θJA,max − θJC − θCS = 1.833 − 0.5 − 0.2 = 1.133 °C/W
```

Pick a sink with θSA ≤ 1.13 °C/W at the available airflow. Check with a 1.0 °C/W sink: Tj = 45 + 30·(0.5 + 0.2 + 1.0) = 45 + 51 = 96 °C ≤ 100 °C. ✓

## 13.3 Power distribution

IR drop follows resistance and current, while fast current changes through package inductance cause L·di/dt disturbance. Grid, bumps, and decoupling lower different parts of impedance.

### The supply path and its noise

Current flows from the regulator, through board planes, the package (balls or leads, substrate, bumps or bond wires), and the on-chip grid to each gate. The return path is ground. Noise on this path has two main parts:

1. **IR drop** (resistive): ΔV = I·R. It is set by the average or slowly varying current and the resistance of the grid, vias and bumps.
2. **L·di/dt** (inductive): ΔV = L·di/dt. It is set by how fast the current changes and by the inductance of package, bumps and bond wires.

The supply seen by gates is VDD − (IR + L di/dt) on the power side, while ground bounces up by a similar amount. Budgets often allow about 5–10 % total supply noise. Supply noise slows gates, causes timing failures, eats into noise margins (Chapter 7), and makes clock buffers add jitter.

### IR drop and grid design

An on-chip **power grid** is a mesh of alternating VDD and GND lines. The thick, low-resistance top metal layers run in both directions and are strapped by vias down to the thin rails that feed each standard-cell row. Flip-chip bumps feed the grid from many points across the die, so current travels a short distance laterally. A wire-bonded die is fed only from its edges, so the centre suffers the worst drop.

Wire resistance is R = Rsheet·(L/W), counted in squares (Chapter 6).

**Derivation: rail fed from one end versus both ends.** A rail of total resistance R carries total current I, drawn evenly along its length (cells tapped uniformly). Let x run from 0 at the feed to 1 at the far end. The current still flowing past point x is I(1 − x), and a slice dx has resistance R·dx, so

```text
dV/dx = I·R·(1 − x)
V(1)  = I·R·∫₀¹ (1 − x) dx = I·R/2         (fed from one end; worst drop at far end)
```

If the rail is fed from both ends, it splits at the centre into two half-rails. Each has resistance R/2, carries I/2 and is fed from one end:

```text
V_worst = (I/2)·(R/2)/2 = I·R/8            (fed from both ends; worst drop at centre)
```

Feeding from both ends cuts the worst drop by 4×. Feeding from many points (a grid with bumps) cuts it further. That is the whole idea of a mesh with an area array of bumps.

**Electromigration (EM).** A high, steady current density moves metal atoms and eventually opens or shorts a wire. Each layer therefore has a maximum DC current per unit width, on the order of 1 mA/µm for thin layers (a process-specific value). Power rails, which carry unidirectional current, must be wide enough for both IR drop and EM.

### L·di/dt and ground bounce

A bond wire or package lead has inductance of roughly 1 nH/mm. N identical pins in parallel give L/N, provided they are not tightly coupled to each other. When many outputs switch at once, their combined current step flows through the shared ground pins. This is **simultaneous switching output (SSO) noise**, or ground bounce:

```text
V_bounce ≈ (L_pin / N_gnd) · (N_switching · ΔI) / Δt
```

Fixes: more power/ground pins (especially near the I/O), lower-inductance packages (flip chip), controlled output slew (a larger Δt), and separate I/O and core supplies so I/O noise does not reach core logic.

### Decoupling (bypass) capacitance

The package inductance cannot deliver a sudden current step. For the first few nanoseconds, the charge has to come from capacitance between VDD and GND on the die.

- **Sources of on-chip decap**: explicit decap cells (large MOS capacitors, often thick oxide to limit gate leakage); the gate and diffusion capacitance of gates that are *not* switching this cycle ("symbiotic" bypass); and the grid's own wiring capacitance.
- **Sizing rule**: the decap must supply charge ΔQ = I·Δt for the time Δt before the package and board respond, while the voltage drops by no more than ΔV:

```text
C ΔV = I Δt      ⇒      C_decap ≥ I·Δt / ΔV
```

- **Hierarchy of decoupling**: on-chip decap (fast, small), package capacitors (medium), board ceramic capacitors (slower, larger), bulk electrolytic capacitors and the regulator (slowest). Each level handles a frequency band.
- **Target impedance**: a common way to state the goal is that the supply impedance seen from the die must stay below Z_target = ΔV_allowed / ΔI at all frequencies of interest.
- **Resonance**: package inductance L and on-chip capacitance C form an LC tank with resonant frequency f_res = 1 / (2π√(LC)) and characteristic impedance √(L/C). Near f_res the impedance peaks. A clock or workload that excites it can cause large droops. Damping comes from the grid resistance and from lossy (resistive) decap.

### Worked example 2: sizing decoupling capacitance

A 1.0 V core may droop at most 5 % (ΔV = 50 mV). When a large unit wakes up, current steps by ΔI = 20 A. The package path cannot respond for about Δt = 2 ns. How much on-chip decap is needed? If the effective package inductance is 20 pH, where does the LC resonance fall, and does it meet the target impedance?

```text
C ≥ I·Δt/ΔV = 20 A × 2 ns / 0.05 V = 40 nC / 0.05 V = 800 nF

f_res = 1 / (2π √(20e-12 × 800e-9)) = 1 / (2π × 4.0e-9 s) ≈ 39.8 MHz
√(L/C) = √(20e-12 / 800e-9) = √(2.5e-5) = 5.0 mΩ
Z_target = ΔV/ΔI = 0.05 / 20 = 2.5 mΩ
```

The decap meets the charge requirement, but the tank impedance at resonance (about 5 mΩ, before damping) is twice the target. To meet it, either increase C by 4× (√(L/C) falls as 1/√C), reduce L (more bumps, package capacitors), or add damping. Real designs also limit di/dt by waking blocks up gradually.

## 13.4 Clock distribution

Clock trees or meshes balance skew, latency, and power. Analyze skew and jitter separately and allocate uncertainty for launch/capture relationships.

### Definitions

- **Clock latency (insertion delay)**: delay from the clock source to a flip-flop's clock pin.
- **Skew**: the difference in arrival time of the *same* clock edge at two different flip-flops. It is spatial and, for a given chip and condition, roughly constant from cycle to cycle. Sources include mismatched wire lengths and loads, buffer process variation, and spatial differences in voltage and temperature.
- **Jitter**: variation in time of a clock edge at *one* point from its ideal position. It is temporal. Sources include PLL noise and supply noise modulating buffer delay. *Cycle-to-cycle jitter* is the change in period between consecutive cycles; *period jitter* is the deviation of one period from nominal.

### Effect on timing (flip-flop system, from Chapter 10)

Let tpcq be the clock-to-Q delay, tccq the contamination clock-to-Q, tpd the logic delay, tcd the contamination delay, and tsetup, thold the flop requirements.

```text
Setup (max delay):  Tc ≥ tpcq + tpd + tsetup + t_skew + t_jitter
Hold  (min delay):  tccq + tcd ≥ thold + t_skew
```

Skew hurts both. Jitter hurts setup because launch and capture use *different* edges, one cycle apart. For hold, launch and capture use the *same* edge, so cycle-to-cycle jitter largely cancels. In practice designers add a small margin anyway. A hold failure cannot be fixed by slowing the clock, which makes it the more dangerous of the two.

### Distribution networks

- **H-tree**: a recursive "H" shape. Each H's four tips are the centres of four smaller H's. Every leaf is the same wire distance from the root, so nominal skew is zero. Buffers are placed at branch points. An H-tree with k levels reaches 4^k leaf regions (k = 3 gives 64). Real loads are not uniform, so the tree is tuned or followed by local balanced trees. Its weakness is sensitivity to on-die variation, because two neighbouring flops may sit on far-apart branches.
- **Clock grid (mesh)**: a dense mesh of wires shorted together and driven by many buffers around or across it. Shorting nearby points averages out driver mismatch, so local skew is very low and the result is robust to load changes. The cost is large wire capacitance and therefore high power, plus some short-circuit current between drivers that fight.
- **Hybrid tree + grid**: a balanced tree (often an H-tree) delivers the clock to many drivers that feed a grid. This is common in high-performance microprocessors.
- **Spines / tunable trees**: a few spine wires drive local trees. Some designs add programmable delay buffers (deskew) that are adjusted after manufacture.
- **Clock tree synthesis (CTS)**: in standard-cell flows, the tool builds a buffered tree to balance latency to every sink within a skew target (Chapter 14).
- **Clock gating**: an AND-type gating cell (with a latch to avoid glitches) shuts off clocks to idle blocks. This saves much of the clock power (Chapter 5) but adds skew between gated and ungated branches.

**Clock power**: the clock toggles every cycle (activity factor 1), so P_clk = C_clk·VDD²·f. For example, 2 nF of total clock capacitance at 1.0 V and 2 GHz gives 2e-9 × 1² × 2e9 = 4 W, before any gating.

### Clock generation

A crystal oscillator off-chip gives a clean, low-frequency reference, typically tens of MHz. An on-chip PLL multiplies it to the core frequency (13.5). Divided and phase-shifted clocks for I/O and other domains come from dividers or from extra outputs of the PLL.

### Worked example 3: timing budget with skew and jitter

Target cycle time Tc = 500 ps. tpcq = 50 ps, tsetup = 30 ps, tccq = 35 ps, thold = 25 ps, skew 20 ps, jitter 15 ps. Find the maximum logic delay and the minimum contamination delay.

```text
tpd ≤ Tc − tpcq − tsetup − t_skew − t_jitter = 500 − 50 − 30 − 20 − 15 = 385 ps
tcd ≥ thold + t_skew − tccq = 25 + 20 − 35 = 10 ps
```

So 23 % of this cycle (115 ps out of 500) goes to sequencing and clock uncertainty. Any short path faster than 10 ps needs extra buffering (hold fixing).

## 13.5 PLLs and DLLs

A PLL controls an oscillator, often generating a frequency ratio via feedback. A DLL controls an adjustable delay line for phase alignment; its ordinary structure does not synthesize an arbitrary oscillator frequency.

### Phase-locked loop (PLL)

Blocks, in loop order:

1. **Phase-frequency detector (PFD)**: compares the reference clock with the divided-down feedback clock. It outputs UP pulses if the feedback lags and DOWN pulses if it leads, with pulse width proportional to the phase error. A PFD (unlike a plain XOR phase detector) also detects frequency error, so the loop cannot lock to a harmonic.
2. **Charge pump**: turns UP/DOWN pulses into current pulses that add charge to, or remove charge from, the loop filter.
3. **Loop filter**: an RC network that turns charge into a control voltage. The resistor adds a zero needed for stability, and a small extra capacitor smooths ripple.
4. **Voltage-controlled oscillator (VCO)**: often a ring oscillator whose stage delay depends on the control voltage. f_VCO = f0 + K_VCO·V_ctrl.
5. **Feedback divider ÷N** (and optionally a reference divider ÷M).

At lock the PFD sees equal frequencies at its inputs, so

```text
f_ref / M = f_out / N      ⇒      f_out = (N / M) · f_ref
```

**Why it is a second-order loop**: the VCO turns voltage into frequency, and phase is the integral of frequency, so the VCO is an integrator of phase. The charge pump with a capacitor is a second integrator. Two integrators would ring, or be unstable, without the resistor's zero. **Loop bandwidth** trades off two things. A wide bandwidth tracks and cleans up VCO noise (the VCO jitter is corrected quickly) but passes reference jitter. A narrow bandwidth filters reference jitter but lets VCO noise accumulate. A common choice is about 1/10 of the PFD comparison frequency or less, which also keeps the sampled loop stable.

### Delay-locked loop (DLL)

A DLL replaces the VCO with a **voltage-controlled delay line (VCDL)**. A phase detector compares the delayed clock with the reference and adjusts the delay until the two are exactly one period (or a multiple) apart.

- **First-order loop**: the delay line does not integrate phase, so the loop is unconditionally stable and simpler to design.
- **No jitter accumulation**: each output edge is a delayed copy of an input edge, so noise does not build up over cycles the way it can in an oscillator. However, a DLL passes reference jitter straight through.
- **No frequency synthesis**: output frequency equals input frequency. Taps along the delay line give evenly spaced phases (for example, four phases 90° apart). Combining edges from several taps can produce a multiple, but that takes extra circuitry.
- **Typical use: deskew**. Placing the clock-distribution delay inside the loop cancels the insertion delay, so internal flops are clocked in phase with the external clock. Another use is generating sampling phases for I/O.

| Property | PLL | DLL |
|---|---|---|
| Controlled element | Oscillator (VCO) | Delay line (VCDL) |
| Loop order | Second (needs a stabilising zero) | First (stable) |
| Frequency multiply | Yes, f_out = N f_ref / M | No (same frequency) |
| Jitter | Can accumulate VCO noise; filters reference jitter | No accumulation; passes reference jitter |
| Typical use | Clock synthesis, CDR | Deskew, multiphase clocks |

### Worked example 4: PLL divider choice

A board crystal gives 100 MHz. The core needs 1.25 GHz. Choose dividers.

```text
N/M = 1250 / 100 = 12.5   → not an integer, so use M = 2, N = 25
PFD comparison frequency = f_ref / M = 100 / 2 = 50 MHz
Check: f_out = 25/2 × 100 MHz = 1250 MHz ✓
Loop bandwidth guideline: ≲ 50 MHz / 10 = 5 MHz
```

## 13.6 I/O interfaces

Pads, ESD structures, drive, input thresholds, slew, and voltage domains must agree with the external environment. A core-library device is not generally safe at an I/O supply voltage.

### The pad ring

Each I/O site has a **bond pad** (or bump), **ESD protection**, an **output driver** and/or **input receiver**, and **level shifters** between the core voltage and the I/O voltage. Pad cells abut in a ring around the die. The ring carries continuous VDD/GND rails for both the I/O and the core supplies. A die is **pad-limited** if the ring of pads, at the minimum pad pitch, needs more perimeter than the core logic needs area. It is **core-limited** otherwise. Flip-chip area I/O largely removes the pad limit.

### Electrostatic discharge (ESD)

A charged human or machine touching a pin can dump kilovolts into it. Thin gate oxide breaks down at a few volts, so every pin needs a discharge path.

- **Human body model (HBM)**: 100 pF charged to the test voltage, discharged through 1.5 kΩ. At 2 kV the peak current ≈ 2000/1500 ≈ 1.3 A and the time constant RC = 150 ns. Other models are the charged-device model (CDM, the chip itself is charged; very fast, high current) and the machine model.
- **Protection structure**: large diodes from the pad to VDD and from GND to the pad clamp the pad within about one diode drop of the rails. A series resistor (a few hundred Ω) and a smaller secondary clamp protect the receiver's gates. A **power clamp** (a big NMOS turned on by an RC edge detector) between VDD and GND gives the ESD current a path when the chip is unpowered. Layout uses wide metal, many contacts, and guard rings to prevent latchup (Chapter 7).
- ESD devices add capacitance (typically around 1 pF), which limits high-speed I/O.

### Output drivers

The driver must charge an off-chip load of several to tens of pF: pad, package, board trace and receiver. Starting from a small core gate, use a **tapered inverter chain** sized by logical effort (Chapter 4): with path effort F = C_load/C_in, the best number of stages is N ≈ log₄ F, each with stage effort F^(1/N) ≈ 4.

Other features:

- **Tristate / bidirectional**: an enable signal drives NAND/NOR pre-drivers so that both output transistors turn off, and the pad becomes an input.
- **Slew-rate control**: turn on the driver's segments in sequence to limit di/dt, which reduces ground bounce (13.3) and EMI.
- **Thick-oxide transistors** for an I/O voltage above the core's oxide rating (for example, 3.3 V or 1.8 V I/O with a 1.0 V core). Core devices on an I/O supply can break down.
- **Programmable drive strength / impedance**, often calibrated against an external precision resistor.

### Input receivers

A receiver translates the external logic levels (VIL, VIH) to the core supply. A **Schmitt trigger** adds hysteresis so a slow or noisy edge does not cause multiple transitions. Inputs often also have weak pull-ups or pull-downs so that a floating pin settles to a known value.

### Level shifting

- **High-to-low** (I/O level into a lower core supply): a thick-oxide inverter powered from the core supply can usually accept the higher input swing.
- **Low-to-high** (core signal to a higher I/O supply): a simple inverter on VDDH fails. A core "1" (VDDL) on its input leaves the PMOS with |VGS| = VDDH − VDDL, which may still conduct, so the output is weak and static current flows. The standard fix is a **cross-coupled PMOS level shifter**: two NMOS pull-downs driven by `in` and `in_b` (both in the VDDL domain), with two cross-coupled PMOS loads on VDDH. Whichever NMOS turns on pulls its node low, which turns on the opposite PMOS, which pulls the other node fully to VDDH and turns its own PMOS off. The result is full swing and no static current. The NMOS must be strong enough to overpower its PMOS while it is still on.

### Transmission lines and termination

When the wire's flight time exceeds roughly a fraction (about 1/4 to 1/6) of the signal edge time, the trace acts as a **transmission line** with characteristic impedance Z0 (often 50 Ω single-ended, 100 Ω differential). A wave reaching a load ZL reflects with coefficient

```text
Γ = (ZL − Z0) / (ZL + Z0)
ZL = Z0 → Γ = 0 (no reflection);  open → Γ = +1;  short → Γ = −1
```

- **Series (source) termination**: put a resistor Rs at the driver so that R_driver + Rs = Z0. The launched wave is half the swing. It doubles at the open receiver (Γ = +1) to the full swing, and the reflection is absorbed at the matched source. This uses no DC power and suits point-to-point links.
- **Parallel (end) termination**: put a resistor Z0 at the receiver to a termination voltage. Nothing reflects, which suits multi-drop buses and the fastest links, but it burns DC current.
- **Differential signalling** (for example LVDS): two complementary lines with a 100 Ω termination across the receiver. It rejects common-mode noise and ground shifts, and a small swing (a few hundred mV) means low power and less EMI.

### Worked example 5: sizing a series termination and a pad driver

(a) A driver with 15 Ω output resistance drives a 50 Ω trace to a high-impedance receiver. The I/O swing is 1.8 V. Choose Rs and find the launched and received voltages.

```text
Rs = Z0 − R_drv = 50 − 15 = 35 Ω
Launched step at the line input = 1.8 × 50 / (15 + 35 + 50) = 0.90 V   (half swing)
At the open receiver: Γ = +1 → 0.90 + 0.90 = 1.80 V   (full swing after one flight time)
Reflection returns to source: Γ_source = (50 − 50)/(50 + 50) = 0 → absorbed ✓
```

Without Rs, the launched step is 1.8 × 50/65 = 1.38 V. At the receiver it rises to 2.77 V (overshoot), and the reflection then bounces back with Γ_source = (15 − 50)/(15 + 50) = −0.54, causing ringing.

(b) The core can drive an input capacitance of 10 fF, and the pad load is 10 pF. F = 10 pF / 10 fF = 1000. N = log₄ 1000 ≈ 4.98, so use 5 stages with stage effort 1000^(1/5) ≈ 3.98. Five inverters invert the signal, so either use the inverted data or choose 4 or 6 stages (stage effort 5.6 or 3.2, both close to optimal).

## 13.7 High-speed communication

An eye diagram shows aggregate timing and voltage opening across received patterns. Termination, equalization, jitter, and channel loss affect errors even when a short link looks good.

### Parallel versus serial links

- **Parallel buses with a common or source-synchronous clock**: the transmitter forwards a strobe alongside the data, so board delay largely cancels. Skew between bits limits the rate.
- **Serial links (SerDes)**: a few high-speed differential lanes, each with its own embedded clock. A **serializer** (parallel-to-serial, multi-phase clocks or a fast mux) drives the lane. At the receiver, **clock and data recovery (CDR)** extracts timing from the data transitions, often with a PLL- or phase-interpolator-based loop, and a **deserializer** converts back. There is no separate clock wire, so lane-to-lane skew does not matter and rates reach tens of Gb/s per lane.

### Key terms

- **Unit interval (UI)**: the duration of one bit, UI = 1 / bit rate.
- **Line coding**: a CDR needs enough transitions, and AC-coupled links need DC balance. **8b/10b** maps each byte to a 10-bit symbol with a bounded run of identical bits and balanced ones and zeros. The cost is 25 % more line bits than payload, so payload = 0.8 × line rate. Newer links use 64b/66b or 128b/130b (about 3 % or 1.5 % overhead) with scrambling.
- **Intersymbol interference (ISI)**: the channel's loss rises with frequency, smearing each bit into its neighbours. **Equalization** undoes this: **transmit pre-emphasis / de-emphasis** (an FIR filter that boosts transitions), receiver continuous-time linear equalizers (CTLE), and decision-feedback equalizers (DFE, which subtract the known tail of previous bits).
- **Eye diagram**: all received bit periods overlaid. The **eye opening** (height in volts, width in time or UI) shows the margin left after noise, ISI and jitter. A wider, taller eye means fewer errors.
- **Bit error rate (BER)**: the fraction of bits received wrong. A typical requirement is ≤ 10⁻¹² or lower. Jitter has a bounded **deterministic** part (ISI, duty-cycle distortion) and an unbounded Gaussian **random** part, so the eye must be judged at the target BER, not from a short capture.

### Worked example 6: link numbers

A 10 Gb/s lane uses 8b/10b coding and needs BER ≤ 10⁻¹².

```text
UI = 1 / 10e9 = 100 ps
Payload rate = 10 Gb/s × 8/10 = 8 Gb/s   (1 GB/s of user data per lane)
Mean time between errors at BER 1e-12 = 1 / (1e-12 × 1e10 bit/s) = 100 s
```

One error every 100 s per lane may be acceptable for a protocol with retry, but not for a raw memory interface. That is why the BER target and link-level error detection are specified together.

## 13.8 Miscellaneous useful circuits

Small support circuits often have nonobvious analog assumptions. Oscillator frequency, reset detectors, or random-source quality must be bounded under the intended supply, process, and operating modes.

- **Ring oscillator**: an odd number N of inverting stages in a loop. A transition must travel around twice per period (once rising, once falling), so f = 1 / (2·N·t_pd). It is the core of many VCOs (make t_pd voltage- or current-controlled) and a standard process monitor, because its frequency tracks gate delay. Its frequency varies widely with process, voltage and temperature, so it is not a precision timebase.
- **Crystal oscillator**: a quartz crystal plus an on-chip inverting amplifier (a Pierce oscillator) gives a frequency accurate to tens of ppm. It is the reference for PLLs.
- **Voltage references (bandgap)**: a diode's VBE falls with temperature by about −2 mV/K (CTAT). The difference of two VBEs at different current densities, ΔVBE = (kT/q)·ln(n), rises with temperature (PTAT) by (k/q)·ln(n) ≈ 0.0862 mV/K × ln(n). Adding VBE + K·ΔVBE with the right K cancels the slopes. The result is near the silicon bandgap voltage, about 1.2–1.25 V, nearly independent of temperature and supply.
- **Current references**: a PTAT current from ΔVBE/R, or a "constant-gm" bias. These are used to bias analog blocks, I/O drivers and charge pumps.
- **Power-on reset (POR)**: detects that VDD has risen above a threshold and holds the chip in reset until supplies and clocks are stable. Brown-out detectors catch dips.
- **Temperature sensors**: PTAT voltage or current compared with a reference. Used for thermal throttling (13.2).
- **True random number generators**: amplify physical noise (thermal noise, jitter between free-running oscillators, metastability) and then post-process it to remove bias. Quality must be checked statistically under all operating conditions, because an attacker may manipulate supply or temperature.
- **Schmitt triggers** for slow or noisy inputs (13.6).

### Worked example 7: ring oscillator and bandgap

(a) A 31-stage ring oscillator has t_pd = 15 ps per stage. f = 1 / (2 × 31 × 15 ps) = 1 / 930 ps ≈ 1.075 GHz.

(b) Bandgap at 300 K. VBE = 0.65 V with slope −2.0 mV/K, and the transistor area ratio is n = 8. Find K for zero temperature coefficient, and VREF.

```text
PTAT slope of K·ΔVBE = K·(k/q)·ln n = K × 0.08617 mV/K × 2.079
Zero TC:   K·ln n × 0.08617 mV/K = 2.0 mV/K  ⇒  K·ln n = 23.2  ⇒  K = 23.2/2.079 ≈ 11.2
kT/q at 300 K = 25.85 mV
VREF = VBE + K·ln n·(kT/q) = 0.65 + 23.2 × 0.02585 ≈ 0.65 + 0.60 = 1.25 V
```

## 13.9 Pitfalls

Do not combine thermal resistances or power/voltage labels without checking the physical network and units. Eye opening is an indicator, not a substitute for BER requirements and model validity.

- **Adding parallel thermal paths as series.** A heat path through the board and one through the lid are in parallel, so combine them as 1/θ = 1/θ₁ + 1/θ₂. Do not add them.
- **Using a datasheet θJA outside its test conditions.** Board copper and airflow can change it by a factor of 2 or more.
- **Forgetting ground.** IR drop and L·di/dt occur on both rails, so the effective supply loss is roughly the sum of both.
- **Treating pins as independent inductors.** Mutual inductance between adjacent same-direction pins makes N pins worse than L/N. Interleaving power and ground pins helps, because opposite currents cancel flux.
- **Mixing up skew and jitter in hold checks.** Skew applies to hold. Cycle-to-cycle jitter mostly does not, because hold compares one edge with itself.
- **Expecting a DLL to multiply frequency**, or a PLL to remove reference jitter at frequencies inside its loop bandwidth.
- **Using core transistors on I/O supplies**, or leaving out the power clamp, so ESD has no path when the chip is unpowered.
- **Termination mismatch.** Series termination works only for a single receiver at the far end. Intermediate loads on a bus see the half-swing step.
- **Judging a link by one short eye capture.** Random jitter is unbounded, so specify BER and extrapolate.

## Summary / cheat sheet

```text
Thermal:   Tj = Ta + P(θJC + θCS + θSA);  parallel paths: 1/θ = Σ 1/θi;  τ = θ·Cth
IR drop:   ΔV = I R;  uniform rail, one-end feed: IR/2;  both ends: IR/8
L di/dt:   V = (L/N_pins)·ΔI/Δt;   bond wire ≈ 1 nH/mm
Decap:     C ≥ I·Δt/ΔV;  f_res = 1/(2π√(LC));  Z_target = ΔV/ΔI;  tank Z ≈ √(L/C)
Clock:     Tc ≥ tpcq + tpd + tsetup + skew + jitter;  tccq + tcd ≥ thold + skew
           P_clk = C V² f;  H-tree: 4^k leaves, zero nominal skew;  grid: low skew, high power
PLL:       f_out = (N/M) f_ref; PFD → charge pump → loop filter (R gives zero) → VCO → ÷N
DLL:       phase detector → charge pump → VCDL; 1st order; same frequency; deskew
ESD HBM:   100 pF, 1.5 kΩ; 2 kV → ≈1.3 A peak, τ = 150 ns
Driver:    N ≈ log4(C_load/C_in), stage effort ≈ 4
Lines:     Γ = (ZL − Z0)/(ZL + Z0);  series term Rs = Z0 − R_drv;  parallel term R = Z0
Links:     UI = 1/bit rate; 8b/10b payload = 0.8 × line rate; errors every 1/(BER·rate) s
Ring osc:  f = 1/(2 N t_pd);  Bandgap ≈ VBE + K·(kT/q)·ln n ≈ 1.2–1.25 V
```

## Practice problems

**P1 (recall).** At 2 W and θJA = 25 °C/W under the modeled system conditions, how far above ambient is junction temperature?

**Solution.** ΔT = P·θJA = 2 × 25 = 50 °C above ambient at steady state. At Ta = 25 °C that gives Tj = 75 °C, matching the paired lab.

**P2 (thermal, parallel paths).** A die dissipates 4 W. Heat leaves through the lid to the air (θ = 20 °C/W) and through the solder balls into the board (θ = 30 °C/W). Ta = 40 °C. Find Tj. Then find the power limit for Tj ≤ 105 °C.

**Solution.** The two paths are in parallel: θ = (20 × 30)/(20 + 30) = 12 °C/W. Tj = 40 + 4 × 12 = 88 °C. Limit: P ≤ (105 − 40)/12 = 5.42 W. (Adding them in series by mistake gives 50 °C/W and Tj = 240 °C, which is wildly wrong.)

**P3 (IR drop).** The paired lab models a 1.0 V supply delivering 2 A through 25 mΩ. What voltage reaches the load? If the path resistance is halved, what changes?

**Solution.** V = 1.0 − 2 × 0.025 = 0.95 V (a 5 % drop). With 12.5 mΩ: V = 1.0 − 0.025 = 0.975 V. The drop halves. Junction temperature is unchanged, because the power in the model is unchanged.

**P4 (ground bounce).** Sixteen outputs switch at once, each with a current step of 30 mA in 1 ns. They share 4 ground pins of 2 nH each (assume no mutual coupling). Estimate the ground bounce. How many ground pins keep it below 100 mV?

**Solution.** V = (L/N_gnd)·(16 × 0.03 A)/1 ns = (2 nH/4) × 0.48 A/ns = 0.5 nH × 0.48e9 A/s = 0.24 V. For ≤ 0.1 V: 2 nH × 0.48e9/N ≤ 0.1 ⇒ N ≥ 9.6, so 10 ground pins. Alternatively, double the edge time to 2 ns and use 5 pins.

**P5 (decap).** A block's current rises by 5 A, and the package needs 1 ns to respond. The 0.9 V supply may droop 3 %. How much local decap is needed? If the non-switching gates nearby contribute 40 nF of symbiotic capacitance, how much explicit decap must be added?

**Solution.** ΔV = 0.03 × 0.9 = 27 mV. C ≥ 5 × 1e-9 / 0.027 = 185 nF. Explicit decap needed ≈ 185 − 40 = 145 nF.

**P6 (clock).** A design has tpcq = 40 ps, tsetup = 25 ps, logic tpd,max = 600 ps, skew 30 ps, jitter 20 ps. What is the maximum frequency? With tccq = 30 ps, thold = 20 ps, what minimum logic delay is required?

**Solution.** Tc ≥ 40 + 600 + 25 + 30 + 20 = 715 ps ⇒ f_max = 1/715 ps ≈ 1.40 GHz. Hold: tcd ≥ thold + skew − tccq = 20 + 30 − 30 = 20 ps.

**P7 (PLL vs DLL).** (a) You need a 2.4 GHz core clock from a 25 MHz crystal. Give N, assuming M = 1. (b) You need four phases at 0°, 90°, 180° and 270° of an existing 800 MHz clock to sample DDR data. Which loop do you use, and why?

**Solution.** (a) N = 2400/25 = 96, giving a PFD frequency of 25 MHz and a loop bandwidth of about 2.5 MHz or less. (b) A DLL. Lock a four-stage delay line to one period (1.25 ns). Each tap is then 312.5 ps (90°) apart. The frequency is unchanged, the loop is first-order and stable, and jitter does not accumulate.

**P8 (termination and links).** (a) A 50 Ω line ends in a 75 Ω load. What fraction of the incident wave reflects? (b) A 5 Gb/s 8b/10b link: what are the UI and the payload rate?

**Solution.** (a) Γ = (75 − 50)/(75 + 50) = 0.2, so 20 % of the incident voltage reflects with the same polarity. (b) UI = 1/5e9 = 200 ps. Payload = 5 × 0.8 = 4 Gb/s.

## Paired lab

IR drop and steady-state thermal headroom. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/13-infrastructure.py)
- [Rust](../examples/rust/13-infrastructure.rs)
