# 7. Robustness

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Name the sources of variation (supply, temperature, process; die-to-die and within-die; systematic and random) and pick the right process/voltage/temperature corner for a given check (delay, hold, power, noise, ratioed circuits).
- Apply Pelgrom's law to size matched transistors, and explain on-chip variation (OCV) derating.
- Explain each wear-out and failure mechanism (electromigration, self-heating, hot carriers, BTI, TDDB, soft errors, overvoltage/ESD, latchup), what accelerates it, and how a designer prevents it.
- Reproduce the constant-field (Dennard) and constant-voltage scaling tables and use them to predict delay, power and power density.
- Combine independent and correlated variation statistically and compute parametric yield.
- Describe variation-tolerant techniques: adaptive voltage and body bias, redundancy, error correction, and careful matched layout.

## 7.1 Correctness under non-nominal conditions

A circuit is **robust** when it meets its specification (function, timing, power, noise margins) over the whole stated range of operating conditions, over the whole population of manufactured parts, and over the whole intended lifetime. "Works in the nominal simulation" is not the goal: a design is judged on the slowest, leakiest, noisiest, oldest chip it will ship as.

Three kinds of departure from nominal matter:

- **Variability**: chips, and transistors on one chip, differ from each other because of manufacturing (process), and the environment differs over time (supply voltage, temperature). Together: **PVT**.
- **Reliability**: a chip that works today may fail later, through gradual wear-out (aging) or sudden events (a particle strike, an ESD zap, latchup).
- **Scaling**: each new process generation changes which of these effects dominate.

A specification must therefore state its envelope (for example VDD = 1.0 V ± 10%, junction temperature 0–100 °C, 10-year life at a stated duty cycle) and a measurable goal (for example "≥ 99% parametric yield at 1 GHz" or "≤ 100 FIT"). Without stated limits, "robust" cannot be signed off.

## 7.2 Sources of variation

### Supply voltage

The supply seen by a gate differs from the regulator's nominal value because of regulator tolerance, IR drop across the power grid (V = I·R), and inductive L·di/dt noise when current changes quickly (see Chapter 13 for the power network). Designs are usually specified at nominal ± 10%. Lower VDD makes gates slower (less overdrive VDD − Vt); higher VDD makes them faster but raises dynamic power (∝ VDD²), leakage, and stress on oxides.

### Temperature

The **junction** (die) temperature is ambient plus self-heating: Tj = Ta + P·θja, where θja is the junction-to-ambient thermal resistance of the package (°C/W). Common ambient grades: commercial 0 to 70 °C, industrial −40 to 85 °C, military −55 to 125 °C; the die runs hotter.

Temperature has two competing effects on drive current:

- Carrier **mobility falls** as temperature rises, roughly µ ∝ T^(−1.5) (T in kelvin). From 300 K to 400 K mobility drops to (400/300)^(−1.5) ≈ 0.65 of its room value.
- **Threshold voltage falls** as temperature rises, of order 1 mV per kelvin (process-dependent), which *raises* overdrive.

At normal supply voltages mobility wins: **hot is slow**. At low VDD, where VDD − Vt is small, the threshold effect can win and the circuit becomes slowest when cold. This is **temperature inversion**, and it means a low-voltage design must be checked at both temperature extremes. Subthreshold leakage always rises steeply (exponentially) with temperature, because both lower Vt and larger thermal voltage kT/q increase it.

### Process

Manufacturing variation in channel length L, oxide thickness tox, dopant count, line-edge roughness, and wire width/thickness changes Vt, β, and parasitics. Classify each source two ways:

| Classification | Meaning | Example |
|---|---|---|
| Die-to-die (D2D, inter-die, global) | Shifts every device on one die the same way | A wafer whose gate lengths all came out short |
| Within-die (WID, intra-die, local) | Differs between devices on the same die | Two adjacent "identical" transistors with different Vt |
| Systematic | Predictable from layout or position, can be modelled | Lithographic proximity effects, well-proximity effect, STI stress, density-dependent CMP thickness |
| Random | Unpredictable, characterised by a distribution | Random dopant fluctuation (RDF), line-edge roughness |

Within-die variation can also be **spatially correlated**: nearby devices resemble each other more than distant ones (for example a gradient in oxide thickness across the die). Correlation matters because correlated contributions add linearly, whereas independent contributions add root-sum-square (Section 7.5).

**Random dopant fluctuation.** A short channel contains only tens to hundreds of dopant atoms in its depletion region, so the statistical spread in their number gives each transistor a different Vt. The spread is larger for thicker oxide, higher doping, and, above all, smaller area.

### Pelgrom's law (mismatch)

For two identically drawn, adjacent transistors, the difference in threshold voltage is a zero-mean random variable with

```text
σ(ΔVt) = A_Vt / √(W·L)
```

where A_Vt (units mV·µm) is a process constant that scales roughly with oxide thickness (about 1 mV·µm per nm of tox is a frequently quoted ballpark). The same form, with a coefficient A_β, describes relative current-factor mismatch σ(Δβ/β). Conventions differ: some sources quote the σ of a single device's Vt, which is smaller by √2 than the σ of the difference between two devices. Always check which convention a number uses.

Why 1/√(area)? The Vt of a device averages a large number of independent microscopic fluctuations over its gate area; averaging n independent samples reduces the standard deviation by √n, and n ∝ W·L.

Consequence: **halving mismatch costs four times the area**. Matched circuits (sense amplifiers, current mirrors, comparators, SRAM cells) are where Pelgrom's law bites hardest.

### Process corners

Foundries supply device models at **corners** that bound the global (die-to-die) spread, usually about ±3σ. Corners are named by two letters, **nMOS first, then pMOS**, each Typical, Fast or Slow:

| Corner | nMOS | pMOS | Typical use |
|---|---|---|---|
| TT | typical | typical | Nominal behaviour |
| FF | fast | fast | Maximum power and leakage; hold-time and race checks; peak current for EM and IR drop |
| SS | slow | slow | Maximum delay (setup timing, cycle time) |
| FS | fast | slow | Skewed: ratio-sensitive circuits, switching threshold shifted low |
| SF | slow | fast | Skewed: the opposite ratio stress |

A **design corner** combines a process corner with voltage and temperature. Typical pairings (verify against your own circuit, since inversion and leakage can change them):

| Check | Process | VDD | Temperature |
|---|---|---|---|
| Cycle time / setup (worst delay) | SS | low (e.g. −10%) | high (low if temperature inversion) |
| Hold time, races (best delay) | FF | high | low (high if inverted) |
| Dynamic power | FF | high | (matters less) |
| Leakage / standby power | FF | high | high |
| Pseudo-nMOS VOL, keeper, level restorer, SRAM write | FS or SF (whichever weakens the device that must win) | both | both |
| Noise margins of dynamic nodes | FF (leakiest) | high | high |

Skewed corners matter for any circuit where one transistor must overpower another (Chapter 9). A pseudo-nMOS gate's output-low level is worst when the pull-down nMOS is slow and the always-on pull-up pMOS is fast: SF.

### On-chip variation (OCV)

Corners treat the whole die as shifted together, but within one die the launch clock path, capture clock path and data path can differ slightly. Static timing analysis therefore applies **OCV derates**: for a setup check it makes the data path and launching clock path a few percent slower and the capturing clock path a few percent faster (and the reverse for hold). More refined schemes (advanced or location-based OCV, statistical timing) make the derate depend on path depth and distance, because random variation partly averages along a long path while correlated variation does not.

## 7.3 Reliability over life

### Terminology

- **MTTF**, mean time to failure (MTBF for repairable systems).
- **FIT** (failures in time): number of failures per 10⁹ device-hours. A part with constant failure rate λ FIT has MTTF = 10⁹/λ hours.
- **Bathtub curve**: failure rate versus time is high early (**infant mortality**, from latent manufacturing defects), low and flat during **useful life** (random failures), and rising at the end (**wear-out**).
- **Burn-in**: operating parts at elevated voltage and temperature before shipping so that weak parts fail in the factory, not in the field.
- **Accelerated life testing**: stress parts at high voltage, temperature or current, then use a physical model to translate the stress lifetime into a use lifetime.

### Oxide wear-out

**Hot carriers (HCI).** Carriers accelerated by the high lateral field near the drain can gain enough energy to be injected into the gate oxide, where they become trapped and damage the Si–SiO₂ interface. The device's Vt rises and its current falls, so circuits slow over the years. Electrons are more prone than holes, so nMOS devices degrade more. Damage accrues while the transistor carries large current with a high drain voltage, for example a fast input edge driving a heavily loaded output (the gate is fully on while the drain is still high). It is worse at high VDD and, unusually, at low temperature (longer mean free path). Designers limit HCI by bounding VDD, avoiding grossly unbalanced edge rates on heavily loaded nodes, and including the expected degradation in end-of-life timing margins.

**Bias temperature instability (BTI).** A pMOS held with its gate low (Vgs negative, i.e. turned on) at high temperature gradually develops a larger |Vt|: **NBTI** (negative BTI). Removing the stress lets it partly recover, so a device held on statically for years ages more than one toggling with 50% duty cycle. With high-k gate dielectrics, nMOS devices show the analogous **PBTI**. Effects: slower gates, and drift in matched pairs (an SRAM cell or sense amp that always holds the same value ages asymmetrically). Mitigations: margin, periodically flipping stored values, avoiding long static stress on critical pMOS devices.

**Time-dependent dielectric breakdown (TDDB).** Under a sustained electric field, the oxide slowly accumulates defects until a conducting path forms through it: first **soft breakdown** (a leakage increase), then **hard breakdown** (a short). Lifetime falls steeply with oxide field and temperature. TDDB is the main reason the maximum allowed VDD of a process is limited, and why thin-oxide core transistors cannot be connected directly to higher I/O voltages.

### Interconnect wear-out

**Electromigration (EM).** High current density in a wire transfers momentum from electrons to metal atoms ("electron wind"). Atoms drift in the electron-flow direction, leaving **voids** (which open the wire) at one end and **hillocks** (which can short to neighbours) at the other. Lifetime follows **Black's equation**:

```text
MTTF = A · J^(−n) · exp(Ea / (k·T))
```

with J the current density, n ≈ 2 typically, Ea an activation energy (roughly 0.5–0.7 eV for aluminium, larger, about 0.8–1.0 eV, for copper), k = 8.617×10⁻⁵ eV/K and T in kelvin. EM depends on the **average (DC) current**: a wire whose current flows equally in both directions (most signal wires) is far less susceptible than a unidirectional one (power and ground wires, a driver that only sources current). Foundries specify a maximum DC current density per layer at a reference temperature; widen wires and add vias to stay under it. Copper is much more resistant than aluminium, and very short wires are protected by back-stress (the Blech effect).

**Self-heating.** Current dissipates I²R in the wire, and the heat raises wire temperature, which accelerates EM. Heating depends on the **RMS current**, so bidirectional signal wires that escape EM limits can still be limited by J_rms. Self-heating also matters for transistors in SOI and FinFET devices, where the channel is thermally isolated.

### Soft errors

A **soft error** is a stored bit flipped by radiation; the hardware is undamaged. Sources:

- **Alpha particles** from trace radioactive impurities (uranium, thorium, lead-210) in package materials and solder bumps.
- **High-energy neutrons** from cosmic-ray showers, which strike silicon nuclei and produce charged fragments. The rate rises sharply with altitude.
- **Thermal neutrons** captured by boron-10 (historically in BPSG dielectric), producing an alpha particle and a lithium ion.

The ionisation track deposits charge; if the charge collected at a storage node exceeds its **critical charge** Qcrit ≈ C_node·VDD, the node flips. As nodes shrink, C and VDD fall, so Qcrit falls. Error rate is reported in FIT per megabit. Defences: error-correcting codes on memories (SECDED Hamming codes correct one bit and detect two per word), parity, interleaving bits so one strike hits different words, radiation-hardened storage cells (more capacitance, or dual-interlocked cells such as DICE), triple modular redundancy for critical logic, and SOI, which collects less charge.

### Overvoltage failure

Too much voltage destroys devices outright: oxide breakdown (near-instantaneous at fields around 10 MV/cm), punch-through of short channels, and junction breakdown. The classic cause is **electrostatic discharge (ESD)**: a charged person or machine touching a pin can apply thousands of volts. Every I/O pad therefore has protection: diodes to VDD and GND that clamp the pad within about a diode drop of the rails, series resistance, and supply clamps that dump the ESD current (Chapter 13). Overvoltage also arises when chips with different supply voltages talk to each other; thin-oxide devices must never see the higher voltage.

### Latchup

In bulk CMOS, the p⁺ source of a pMOS, its n-well, the p-substrate, and the n⁺ source of an nMOS form a **pnpn** structure: a vertical pnp bipolar transistor (p⁺ source / n-well / p-substrate) and a lateral npn (n-well / p-substrate / n⁺ source), connected as a thyristor (SCR).

```text
VDD ─ p+ (pMOS source)
         │  emitter
        PNP   base = n-well ── R_well ── VDD (well tap)
         │  collector
   p-substrate ── R_sub ── GND (substrate tap)
         │  base of NPN
        NPN   collector = n-well
         │  emitter
GND ─ n+ (nMOS source)
```

If some event injects current into the substrate or well (an I/O pin overshooting a rail, a supply transient, a radiation strike), the drop across R_well or R_sub can forward-bias a base–emitter junction. Each transistor's collector current then supplies the other's base current; when the loop gain β_npn·β_pnp exceeds about 1, the structure latches into a low-impedance state that shorts VDD to GND. It stays latched until power is removed, and the current can melt metal.

Prevention reduces R_well, R_sub and the bipolar gains:

- Place **substrate taps** (p⁺ to GND) and **well taps** (n⁺ to VDD) generously and close to transistors, so injected current cannot develop a forward-biasing voltage.
- Surround large or I/O transistors with **guard rings**: a p⁺ ring tied to GND around nMOS devices and an n⁺ ring in the well tied to VDD around pMOS devices. The rings collect stray carriers before they reach the parasitic bases.
- Separate nMOS and pMOS devices in I/O circuits, which see the largest injection.
- Process measures: epitaxial layers on heavily doped substrates and retrograde wells reduce resistance; SOI eliminates the pnpn path altogether.

## 7.4 Scaling beyond ideal assumptions

### Transistor scaling

Let S > 1 be the scale factor between generations (historically about √2 ≈ 1.4 per node, so area halves). **Constant-field (Dennard) scaling** shrinks all dimensions and voltages by 1/S and raises doping by S, so electric fields stay constant. **Constant-voltage scaling** shrinks dimensions but keeps voltages fixed (doping must rise by S² to keep depletion widths scaled).

The derivation uses the long-channel model I ∝ β(VDD − Vt)² with β = µCox·W/L and Cox = ε/tox; gate capacitance C = Cox·W·L; gate delay τ ∝ R·C with R = VDD/I; switching energy C·VDD².

| Quantity | Relation | Constant field (Dennard) | Constant voltage |
|---|---|---|---|
| L, W, tox, wire pitch | | 1/S | 1/S |
| VDD, Vt | | 1/S | 1 |
| Substrate doping NA | | S | S² |
| β = µ·(ε/tox)·W/L | | S | S |
| Saturation current Ids | β(VDD − Vt)² | 1/S | S |
| Effective resistance R | VDD/Ids | 1 | 1/S |
| Gate capacitance C | (ε/tox)·W·L | 1/S | 1/S |
| Gate delay τ | R·C | 1/S | 1/S² |
| Clock frequency f | 1/τ | S | S² |
| Switching energy per gate E | C·VDD² | 1/S³ | 1/S |
| Switching power per gate P | E·f | 1/S² | S |
| Area per gate A | | 1/S² | 1/S² |
| Power density | P/A | 1 | S³ |
| Current density | Ids/A | S | S³ |

Dennard scaling is the ideal: faster, lower energy, and constant power density. Constant-voltage scaling gives even faster gates but power density explodes as S³, which is why voltages had to come down. In practice neither held exactly: velocity saturation limits current gain; and from roughly the 90 nm generation onward VDD stalled near 1 V because Vt could not keep falling. The subthreshold slope is at best about 60 mV/decade at room temperature (typically 80–100 mV/decade in real devices), so every 100 mV of Vt reduction multiplies leakage by roughly 10×. Gate oxide also could not thin further without excessive tunnelling (until high-k dielectrics). The result: power density rose, clock frequencies plateaued, and designs moved to multiple cores, power gating and dynamic voltage scaling (Chapter 5).

### Interconnect scaling

If wire width, spacing and thickness all scale by 1/S, resistance per unit length ∝ 1/(w·t) rises by S², while capacitance per unit length (set by ratios of dimensions) stays roughly constant.

- **Local wires** (length shrinks by 1/S with the logic they connect): R_wire ∝ S²·(1/S) = S, C_wire ∝ 1/S, so wire RC stays constant while gate delay improves by 1/S. Relative to gates, local wires get S times worse, but they remain short enough to be tolerable.
- **Global wires** (length set by die size, which does not shrink): RC ∝ (R per length)·(C per length)·l² rises by S² or more. Global wires need repeaters, wider and thicker top-metal layers, or pipelining (Chapter 6).

Foundries respond by keeping upper-layer wires thick, adding metal layers, and using copper and low-k dielectrics.

### Roadmaps and design impact

The International Technology Roadmap for Semiconductors (ITRS) projected the process parameters industry planned around. Design consequences of scaling, which the rest of the book keeps returning to: leakage becomes a first-order power component; wires rather than gates dominate delay over long distances; variability grows as devices contain fewer atoms; reliability margins shrink; and design productivity must rise to use billions of transistors.

## 7.5 Statistical analyses

### Random-variable toolkit

For a random variable X with mean µ and standard deviation σ:

- For a sum Y = X₁ + X₂: µ_Y = µ₁ + µ₂ and σ_Y² = σ₁² + σ₂² + 2ρσ₁σ₂, where ρ is the correlation coefficient (−1 ≤ ρ ≤ 1).
  - Independent (ρ = 0): variances add, so σ's add root-sum-square.
  - Fully correlated (ρ = 1): σ's add linearly.
- Scaling: σ(aX) = |a|·σ(X).
- The **normal (Gaussian)** distribution is the usual model for sums of many small effects (central limit theorem). Fraction within ±1σ, ±2σ, ±3σ of the mean: 68.27%, 95.45%, 99.73%. One-sided tail above +3σ: 0.135%.
- If X is normal, e^X is **log-normal**, with mean e^(µ + σ²/2), larger than the median e^µ. Leakage is ∝ exp(−Vt/(n·kT/q)), so a Gaussian Vt gives log-normal leakage, and the average leakage of many devices exceeds the leakage of a nominal device.

### Path delay statistics

A logic path of N stages has delay D = Σ dᵢ. Split each stage's variation into a global part (shared by all stages, fully correlated) with σ_g per stage and a local random part (independent) with σ_r per stage:

```text
µ_D  = N·µ_d
σ_D² = (N·σ_g)² + N·σ_r²
```

The random part grows only as √N, so relative random variation σ/µ falls as 1/√N for deep paths. The global part grows as N and does not average away. This is exactly the point of the paired lab.

### Yield

**Parametric yield** is the fraction of parts meeting a performance specification, e.g. Y = P(D ≤ T_clk) = Φ((T_clk − µ_D)/σ_D), where Φ is the standard normal cumulative distribution. Chips have many near-critical paths, and the chip works only if all of them pass. For M independent paths each passing with probability p, Y_chip = p^M. So the chip's delay distribution shifts upward as more paths become critical, and each path needs far better than 3σ margin.

**Functional (defect) yield**, companion material here, is often modelled with the Poisson model Y = exp(−A·D₀), with die area A and defect density D₀. A 1 cm² die at 0.5 defects/cm² yields e^(−0.5) ≈ 61%.

### Corners versus Monte Carlo

Corner analysis simulates a few named extremes; it is cheap and deterministic but can be pessimistic (all parameters at their worst together) or optimistic (it ignores local mismatch, and the worst point of a complicated circuit may not be a corner). **Monte Carlo** simulation draws device parameters from statistical models (global plus local mismatch, with correlations) and simulates many samples (Chapter 8). It reveals distributions, but a few hundred samples cannot resolve rare tails: estimating a 10⁻⁶ failure rate needs millions of samples or specialised methods (importance sampling, extrapolation from fitted tails). Never present the 99th percentile of a 100-sample run as a guaranteed yield.

### Where variation hurts

Delay spread (frequency binning: parts are sorted and sold by speed), leakage spread (a factor of several between fast and slow dies), mismatch in sense amplifiers and SRAM cells (read/write failures), and minimum operating voltage. Circuits that rely on ratios or matching are most sensitive.

## 7.6 Tolerant design

**Guardbanding** (designing at worst-case corners with margin) is simple but leaves performance unused on typical parts. Tolerant techniques try to recover it.

### Adaptive control

- **Adaptive supply voltage (AVS)** and **dynamic voltage and frequency scaling (DVFS)**: measure each chip's speed (with a replica critical path or ring-oscillator monitor) and set VDD just high enough. A fast, leaky die runs at lower VDD; a slow die gets more voltage.
- **Adaptive body bias (ABB)**: forward body bias lowers Vt to speed up a slow die; reverse body bias raises Vt to cut leakage of a fast die. Effectiveness shrinks in deeply scaled bulk devices.
- **In-situ error detection** (for example Razor-style flip-flops with a delayed shadow latch): run aggressively, detect occasional timing errors and replay. This removes margin for rare worst cases at the cost of recovery logic.

### Fault tolerance

- **Redundancy**: spare rows and columns in memories replace defective ones after test (Chapter 12); spare cores.
- **Error detection and correction codes**: parity, SECDED ECC, for soft errors and marginal cells.
- **Triple modular redundancy (TMR)**: three copies and a majority voter, used where an error is unacceptable (space, safety).

### Robust circuit and layout practice

- Use larger W·L for matched devices (Pelgrom) and avoid minimum-size devices where matching matters.
- Matched layout: same orientation, common-centroid or interdigitated placement to cancel gradients, dummy devices at array edges, matched devices close together.
- Prefer circuits that do not depend on ratios (static CMOS over pseudo-nMOS) where margins are thin, and verify ratioed ones at skewed corners.
- Include aging in end-of-life timing; budget EM with worst-case current.

## 7.7 Pitfalls

- **Assuming hot is always slow.** At low VDD temperature inversion makes cold the slow corner. Check both extremes.
- **Checking only the slow corner.** Hold violations appear at FF/high V/low T; leakage at FF/high T; ratio failures at FS/SF. A design passes only when every check passes at its own worst case.
- **Dividing correlated variation by √N.** Global variation adds linearly along a path.
- **Using minimum-size transistors in matched circuits.** Mismatch ∝ 1/√(area).
- **Treating a small Monte Carlo run as a yield guarantee.** Rare tails need many samples or better statistics.
- **Forgetting that EM is set by average current and self-heating by RMS current.** Power rails are EM-limited; bidirectional signal wires are mostly heating-limited.
- **Omitting well and substrate taps** to save area. Latchup is catastrophic and can be triggered by ordinary I/O overshoot.
- **Stacking all worst cases without thought.** Independent extremes rarely coincide, and stacking them can waste a large fraction of performance; but correlated extremes do coincide.

## 7.8 Historical perspective

Early MOS chips were checked by testing after manufacture; as integration grew, reliability became something budgeted during design. Latchup plagued early CMOS until tapping rules, epitaxial wafers and guard rings tamed it. Alpha-particle soft errors were discovered in 1970s DRAMs and traced to radioactive packaging materials. Dennard's 1974 constant-field scaling paper guided three decades of progress, until supply voltage stopped scaling in the mid-2000s and power and variability became central constraints. Comparing generations honestly requires knowing which model, corner and assumptions produced each number.

## Worked examples

### Example 1: Sizing a matched pair with Pelgrom's law

A process has A_Vt = 2.0 mV·µm (difference convention). A sense-amplifier input pair uses W = 0.1 µm, L = 0.05 µm. What is σ(ΔVt), and what area gives σ(ΔVt) = 10 mV?

```text
W·L = 0.1 × 0.05 = 0.005 µm²
σ(ΔVt) = 2.0 / √0.005 = 2.0 / 0.0707 = 28.3 mV

Target 10 mV:  √(W·L) = 2.0 / 10 = 0.2 µm  ⇒  W·L = 0.04 µm²
Area ratio = 0.04 / 0.005 = 8
```

Each device needs 8 times the area (for example W = 0.4 µm, L = 0.1 µm). Even then, a sense amplifier designed to a 6σ offset budget must tolerate 6 × 10 = 60 mV of input offset.

### Example 2: Statistical path delay and yield

A 16-stage path has 25 ps mean stage delay, a local random σ_r = 2 ps per stage, and a global σ_g = 1 ps per stage (fully correlated). Find the path's σ, the yield at a 430 ps clock, and the clock needed for a 3σ (99.87%) yield on this path.

```text
µ_D       = 16 × 25 = 400 ps
σ_random  = 2 × √16 = 8 ps
σ_global  = 16 × 1  = 16 ps
σ_D       = √(8² + 16²) = √320 = 17.9 ps

Yield at 430 ps: z = (430 − 400)/17.9 = 1.68  ⇒  Φ(1.68) = 0.953 (95.3%)
3σ clock: 400 + 3 × 17.9 = 453.7 ps
```

The global term dominates even though its per-stage σ is half the random term's: 16 ps versus 8 ps. If the chip has 100 such independent paths each at 99.9% yield, chip yield is 0.999¹⁰⁰ ≈ 90.5%. A 99% chip yield needs each path at 0.99^(1/100) = 99.99%, about 3.7σ.

### Example 3: Electromigration acceleration (Black's equation)

A test stresses copper lines at 250 °C with twice the use current density. In use the line runs at 105 °C. Take n = 2 and Ea = 0.9 eV. How long must the stressed lines survive to demonstrate a 10-year life?

```text
AF = (J_stress/J_use)^n · exp[(Ea/k)·(1/T_use − 1/T_stress)]
   = 2² · exp[(0.9/8.617e−5)·(1/378.15 − 1/523.15)]
   = 4 · exp(7.66) ≈ 8.4 × 10³

10 years = 87,660 h  ⇒  stress time = 87,660 / 8,448 ≈ 10.4 h
```

Note the strong temperature dependence: at Ea = 0.9 eV, merely cooling the wire from 105 °C to 85 °C multiplies its life by about 4.7.

### Example 4: Scaling one generation

Scale a design by S = √2. Under Dennard scaling, gate delay becomes 0.71×, energy per switch 0.35×, power per gate 0.50×, and power density stays 1×. Under constant-voltage scaling, delay becomes 0.50× but power per gate rises 1.41× and power density 2.83×. The second pattern is what made power the limiting constraint once VDD stopped scaling.

## Common mistakes and exam traps

- Corner letters are **nMOS first**: FS means fast nMOS, slow pMOS.
- σ(ΔVt) of a *pair* is √2 larger than σ(Vt) of one device; read the convention.
- In the scaling table, *power density* (not power) stays constant under Dennard scaling; *energy* per switch falls as 1/S³.
- FIT counts failures per 10⁹ device-hours summed over a population; a long single-part MTTF does not mean failures are rare in a big fleet.
- Latchup needs both bipolar transistors turned on; the fix is low tap resistance (taps, guard rings), not larger transistors.
- NBTI is a pMOS effect under negative gate bias (device on), worse at high temperature; HCI is mainly an nMOS effect, worse at low temperature.

## Summary / cheat sheet

```text
Corners: TT FF SS FS SF (nMOS letter first). Setup: SS, low V, hot (or cold if inverted).
         Hold: FF, high V, cold. Leakage: FF, high V, hot. Ratioed: FS/SF.
Temperature: µ ∝ T^-1.5, Vt falls ~1 mV/K; hot = slow except at low VDD (inversion).
Pelgrom:     σ(ΔVt) = A_Vt/√(WL)   (halve σ ⇒ 4× area)
Path:        σ_D² = (N σ_g)² + N σ_r²
Yield:       Y = Φ((T − µ)/σ);  M independent paths: Y = p^M;  Poisson defects: e^(−A D0)
FIT:         failures per 1e9 device-hours; MTTF = 1e9/FIT hours
Black:       MTTF = A J^-n exp(Ea/kT), n≈2; EM ~ average J, self-heating ~ RMS J
Wear-out:    HCI (nMOS, high Vds + current, cold), NBTI (pMOS on, hot, partial recovery),
             TDDB (oxide field, limits VDD)
Soft error:  Qcrit ≈ C·V; alpha (package), neutrons (cosmic), B-10 thermal neutrons; ECC/parity/DICE/TMR
Latchup:     pnpn SCR; loop gain >1; taps + guard rings + epi/retrograde wells/SOI
Dennard (1/S dims and V): τ 1/S, f S, E 1/S³, P 1/S², P/A 1
Const-V:     τ 1/S², f S², E 1/S, P S, P/A S³
Wires:       R/len S², local RC 1, global RC ≥ S²
```

## Practice problems

**1.** For each check, give the process corner, voltage and temperature: (a) maximum leakage, (b) hold time on a flop-to-flop path with no logic, (c) whether a pseudo-nMOS NOR output can still pull below the next gate's switching threshold.

**Solution.** (a) FF, high VDD, high temperature: low Vt, high drain voltage and hot devices all maximise subthreshold leakage. (b) FF, high VDD, low temperature (the fastest data path, so the most likely race); also check the clock-skew direction that makes the capture clock late. (c) SF: the pull-down nMOS is slow and the always-on pMOS load is fast, raising VOL the most; check at both voltage and temperature extremes since the ratio changes with them.

**2.** A microcontroller has a failure rate of 20 FIT. Each car contains 200 of them, and a fleet has 1000 cars. (a) What is the MTTF of one chip? (b) How many chip failures per year occur across the fleet?

**Solution.** (a) MTTF = 10⁹/20 = 5×10⁷ h ≈ 5,700 years. (b) The fleet holds 200 × 1000 = 2×10⁵ chips, so its failure rate is 2×10⁵ × 20×10⁻⁹ = 4×10⁻³ failures per hour. Over 8,766 h/year that is about 35 failures per year, one every 250 hours. A long individual MTTF does not mean failures are rare in a large population.

**3.** Explain why a chip latched up during an overshoot test on an I/O pin, and list three layout fixes.

**Solution.** The pin was driven above VDD (or below GND), forward-biasing the pMOS drain–well (or nMOS drain–substrate) diode and injecting current into the well or substrate. That current flowing through the well or substrate resistance forward-biased the base–emitter junction of one parasitic bipolar transistor, whose collector current turned on the other; with pnpn loop gain above 1 the structure latched VDD to GND. Fixes: guard rings (p⁺ to GND around I/O nMOS, n⁺ to VDD around I/O pMOS); more and closer well/substrate taps; greater spacing between I/O nMOS and pMOS; clamp diodes that steer the injected current to the rails before it reaches the core.

**4.** Under constant-voltage scaling with S = 1.4, by what factor do gate delay, power per gate and power density change? Why was this unsustainable?

**Solution.** Delay ∝ 1/S² = 0.51; power per gate ∝ S = 1.4; power density ∝ S³ = 2.74. Repeating this each generation multiplies power density by about 2.7 per generation; within a few generations the chip cannot be cooled. Voltage scaling (Dennard) was needed to keep power density constant.

**5.** Vt has σ = 30 mV across devices, and the subthreshold slope corresponds to n·kT/q = 38.8 mV. By what factor does the mean leakage of a large population exceed the leakage of a nominal-Vt device?

**Solution.** I ∝ exp(−Vt/(n·vT)), so ln I is normal with σ_ln = 30/38.8 = 0.774. For a log-normal variable, mean/median = exp(σ_ln²/2) = exp(0.299) = 1.35. Average leakage is 35% higher than the nominal transistor's, even though the Vt distribution is symmetric, because the low-Vt tail leaks exponentially more than the high-Vt tail saves.

**6.** A 10-stage path has mean stage delay 40 ps, σ_g = 2 ps per stage (correlated) and σ_r = 3 ps per stage (independent). A colleague computes σ_D = √10·√(2² + 3²) = 11.4 ps. Correct the calculation and give the clock for a 3σ path yield.

**Solution.** The global part adds linearly: σ_global = 10 × 2 = 20 ps; σ_random = 3√10 = 9.49 ps; σ_D = √(400 + 90) = 22.1 ps. µ_D = 400 ps, so the 3σ clock is 400 + 66.4 = 466.4 ps. The colleague's 11.4 ps would set the clock at 434 ps, which is only z = 34/22.1 = 1.54, about 94% yield on this path.

**7.** A signal wire carries a symmetric square-wave current of ±2 mA, while a power strap carries a steady 1 mA. Which is the EM concern and which the self-heating concern?

**Solution.** The signal wire's average current is zero, so EM (driven by the net, average current) is minimal; but its RMS current is 2 mA, so self-heating (I²R) limits it. The power strap's average current is 1 mA in one direction, so EM limits it; size its width and vias to keep the DC current density below the foundry's limit.

## Check yourself

If process variation affects all pipeline stages coherently, may you divide its standard deviation by √N? Not as though each contribution were independent. Correlated (global) components add linearly with N; only independent components add root-sum-square, which is where the √N reduction comes from (worked example 2 and problem 6).

## Paired lab

Correlated versus independent path spread. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/07-robustness.py)
- [Rust](../examples/rust/07-robustness.rs)
