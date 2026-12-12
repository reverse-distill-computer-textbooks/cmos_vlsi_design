# 6. Interconnect

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

**Learning outcomes.** After this chapter you should be able to:

- compute wire resistance from resistivity, sheet resistance and geometry, and wire capacitance from parallel-plate, fringe and coupling components;
- choose between lumped, π and distributed RC models and compute wire delay (0.38RC vs 0.69RC vs Elmore);
- estimate crosstalk noise and delay variation using the Miller coupling factor;
- derive the optimal repeater spacing, size and delay per unit length, and discuss the energy trade-off;
- apply wire engineering (width, spacing, layer, shielding, low swing) and include wires in logical-effort path design.

## 6.1 Why wires matter

**Geometry.** A wire has width w, spacing s to its neighbour, thickness t, and height h above the layer below (dielectric thickness). **Pitch** = w + s. **Aspect ratio** AR = t/w (about 1.5–2.5 in modern copper processes). A metal stack has thin, dense lower layers (local wiring inside cells), intermediate layers (semi-global), and thick, wide top layers (global signals, clock, power), connected by vias.

**Scaling.** When a process shrinks by a factor S, w, s, t and h all shrink by S. Per unit length, R rises by S² while C stays about the same (the ratios t/s and w/h are unchanged). Consequences:

```text
local wire (length also shrinks by S):   R ×S, C ÷S  ⇒  RC unchanged, while gates get faster by S
global wire (length fixed by die size):  R ×S², C same ⇒  RC ×S²  (gets much worse)
```

So wires, especially long global ones, increasingly dominate delay, energy (a large share of dynamic power is wire capacitance, including clock wires) and noise. Placement, routing and repeater planning become architectural decisions.

## 6.2 Models for routed conductors

### Resistance

```text
R = ρ L / (t w) = R□ · (L / w)          R□ = ρ / t  (sheet resistance, Ω per square)
```

L/w is the number of **squares**. Resistivity: bulk copper about 1.7 µΩ·cm, aluminium about 2.8 µΩ·cm; thin copper lines behave worse (2–3 µΩ·cm or more) because of the diffusion-barrier liner (which takes up cross-section but conducts poorly) and electron scattering at surfaces and grain boundaries. **Dishing** in chemical-mechanical polishing thins wide wires. **Contacts and vias** add a few ohms each (contacts to diffusion/poly more); use multiple vias in parallel for reliability and lower R. Resistance rises with temperature (copper about +0.4% per °C).

**Skin effect.** At high frequency current crowds near the conductor surface within the skin depth δ = √(2ρ/(ωμ)). For copper at 1 GHz δ ≈ 2.1 µm, so only wires thicker/wider than a few µm (top-level clocks, power) are affected.

**Electromigration.** High DC current density moves metal atoms, eventually opening or shorting wires; design rules cap the current density (on the order of 1 mA/µm² for copper DC, higher for AC/bidirectional currents). Power and clock wires are sized for it.

### Worked example 6.1 — wire resistance and capacitance

Copper with effective ρ = 2.2 µΩ·cm, t = 0.2 µm, w = 0.1 µm, s = 0.1 µm, dielectric k = 3.0, h = 0.2 µm to planes above and below, length 1 mm.

```text
R□ = 2.2e-8 Ω·m / 0.2e-6 m = 0.11 Ω/□
squares = 1000 µm / 0.1 µm = 10 000          ⇒  R = 1.1 kΩ  (1.1 Ω/µm)
plate C to one plane: ε w / h = 3 · 8.854e-12 · 0.1/0.2 = 13.3 aF/µm
coupling C to one neighbour: ε t / s = 3 · 8.854e-12 · 0.2/0.1 = 53 aF/µm
two planes + two neighbours: 2·13.3 + 2·53 = 133 aF/µm; adding fringe ⇒ ≈ 0.2 fF/µm
C(1 mm) ≈ 0.2 pF
```

Note how coupling to neighbours dominates at minimum pitch.

### Capacitance

- **Parallel plate:** C = ε_ox ε0 w L / h, with ε0 = 8.854 × 10⁻¹² F/m and k = 3.9 for SiO2 (low-k dielectrics about 2.5–3).
- **Fringing:** field lines from the wire sidewalls and top edges add capacitance; for narrow wires fringe is comparable to or larger than the plate term. Empirical formulas or field solvers are used; a dense-pitch wire is about 0.2 fF/µm in many processes, almost independent of the technology node.
- **Coupling (C_adj):** to adjacent wires on the same layer, ∝ t/s, and to crossing wires above and below. Total C = C_gnd (top + bottom) + 2·C_adj for a wire with two neighbours.
- Widening a wire increases plate C slowly; increasing spacing cuts coupling C quickly. Extraction tools compute these from layout.

### Inductance

Inductance matters for wide, low-resistance wires with fast edges (clock spines, buses on top metal, package). A common criterion is that inductive effects are significant for a line of length l when

```text
t_r / (2√(L'C'))  <  l  <  (2/R')·√(L'/C')        (per-unit-length R', L', C')
```

i.e. the line is long enough that time of flight is comparable with the rise time, yet resistive damping has not taken over. Example: R′ = 0.02 Ω/µm, L′ = 0.5 pH/µm, C′ = 0.2 fF/µm, t_r = 20 ps: Z0 = √(L′/C′) = 50 Ω, propagation speed 1/√(L′C′) = 10⁸ m/s; lower bound 20 ps / (2 × 10 fs/µm) = 1 mm, upper bound (2/0.02) × 50 = 5 mm. Lines of 1–5 mm need transmission-line analysis. Return-current path design (nearby power/ground lines) controls inductance.

### Choosing a model

| Model | Use when |
|---|---|
| lumped C | wire R ≪ driver R (short wires): just add C_wire to the load |
| lumped RC | crude; overestimates delay of a distributed wire |
| π model (C/2 – R – C/2) | good Elmore model for one segment; π3 (three segments) is more accurate |
| distributed RC | long resistive wires: step response 50% at 0.38 RC |
| transmission line (RLC) | wide, fast, low-loss wires (criterion above) |

## 6.3 Delay, energy, and noise

**Distributed RC delay.** A wire of length l with resistance r and capacitance c per unit length has R_w = r l and C_w = c l. Driven by an ideal step at one end, the far-end 50% delay is

```text
t_pd ≈ 0.38 R_w C_w = 0.38 r c l²        (exact diffusion-equation result)
Elmore of the distributed line: 0.5 R_w C_w   (each element dR sees the C downstream: ∫ r(l−x) c dx = rcl²/2)
lumped RC (all R then all C): 0.69 R_w C_w
```

Delay grows as l², which is why long wires are broken by repeaters.

With a driver of resistance R_d and a load C_L, a widely used estimate (Bakoglu-style) is

```text
t_pd ≈ 0.69 R_d (C_w + C_L) + R_w (0.38 C_w + 0.69 C_L)
```

In the effective-resistance convention of chapter 4 (where Elmore is the delay), use the π model: t_pd ≈ R_d(C_w + C_L) + R_w(C_w/2 + C_L).

### Worked example 6.2 — delay of a 1 mm wire

Using example 6.1 (R_w = 1.1 kΩ, C_w = 0.2 pF), driver R_d = 500 Ω, load C_L = 20 fF.

```text
intrinsic: R_w C_w = 220 ps;  0.38 RC = 83.6 ps;  Elmore 0.5 RC = 110 ps;  lumped 0.69 RC = 152 ps
with driver and load:
  0.69·500·220f = 75.9 ps
  1100·(0.38·200f + 0.69·20f) = 1100·89.8f = 98.8 ps
  t_pd ≈ 174.7 ps
```

**Energy.** Each full-swing transition on a wire costs C_w VDD² per charge/discharge cycle, like a gate (chapter 5). At 0.2 fF/µm and 1 V, 1 mm costs 0.2 pJ per cycle; energy scales linearly with length.

**Crosstalk and the Miller coupling factor (MCF).** A coupling capacitance C_adj between victim and aggressor carries current proportional to the rate of change of the voltage *difference* across it. For delay, replace C_adj by an effective capacitance to ground k·C_adj:

| Aggressor behaviour | ΔV across C_adj | MCF k |
|---|---|---|
| switches in the same direction at the same time | 0 | 0 |
| quiet | VDD | 1 |
| switches in the opposite direction | 2 VDD | 2 |

C_eff = C_gnd + k·C_adj (per neighbour). For a coupling-dominated wire, delay can vary by about 3× between best and worst case, which timing tools must bound (switching windows decide whether neighbours can overlap).

**Crosstalk noise on a quiet victim.** If the victim is floating (dynamic node), an aggressor step ΔV_agg couples through a capacitive divider:

```text
ΔV_victim = C_adj / (C_gnd,v + C_adj) · ΔV_agg
```

If the victim is actively driven, its driver restores it; the peak noise is reduced:

```text
ΔV_victim = C_adj / (C_gnd,v + C_adj) · 1 / (1 + k) · ΔV_agg
k = τ_aggressor / τ_victim = R_agg (C_gnd,a + C_adj) / (R_vic (C_gnd,v + C_adj))
```

A strong victim driver (small R_vic, large k) keeps noise small. Noise can cause functional failure of dynamic logic and latches (chapter 7) and must be checked against noise margins.

### Worked example 6.3 — crosstalk noise

Victim and aggressor: C_adj = 0.08 fF/µm, C_gnd,v = 0.12 fF/µm (same for the aggressor), VDD = 1.0 V.

```text
floating victim:  0.08 / 0.20 = 0.40 VDD = 400 mV         (dangerous for dynamic nodes)
driven victim, aggressor driver twice as strong (R_agg = R_vic/2): k = 0.5
   ΔV = 0.40 / 1.5 = 0.267 VDD
driven victim, victim driver 4× stronger (R_agg = 4 R_vic): k = 4
   ΔV = 0.40 / 5 = 0.08 VDD
```

## 6.4 Engineering routes

**Width, spacing and layer.** Wider wires lower R (∝ 1/w) but add plate capacitance and take tracks; extra spacing reduces coupling C and crosstalk. Thick upper layers have low R□ and are reserved for long wires, clocks and power. A common rule is to route long wires at about double width and double spacing when tracks allow.

**Repeaters.** Splitting a long wire into N segments with an inverter (repeater) at each boundary makes delay linear in length instead of quadratic.

Derivation (Elmore with a π model per segment). Repeater of size W (relative to a unit inverter of resistance R, input capacitance C, output diffusion C_p), segment length l, wire r and c per unit length:

```text
t_seg = (R/W)·(c l + W(C + C_p)) + r l·(c l/2 + W C)
      = R c l / W + R(C + C_p) + r c l²/2 + r l W C
delay per unit length:  t_seg / l = R c / W + R(C + C_p)/l + r c l/2 + r W C

∂/∂W = 0:  −R c / W² + r C = 0          ⇒  W_opt = √(R c / (r C))
∂/∂l = 0:  −R(C + C_p)/l² + r c/2 = 0   ⇒  l_opt = √(2 R (C + C_p) / (r c))

at the optimum:  (t/l)_min = (2 + √(2(1 + C_p/C))) · √(R C r c)
```

With C_p = C (p_inv = 1) this is 4√(RC·rc) = 4√(τ·rc), where τ = RC for the unit inverter, i.e. about 1.8√(FO4 · rc) since FO4 = 5τ. Notice that l_opt does not depend on the repeater size, and that at the optimum the repeater and wire delay terms balance.

**Energy trade-off.** Optimal repeaters are large and numerous; repeater capacitance can equal or exceed the wire capacitance. The delay minimum is flat, so smaller, more widely spaced repeaters save a lot of energy for a small delay penalty (see example 6.4). Repeaters also need via stacks down to the substrate and placement sites, which complicate floorplans; **staggering** repeaters on adjacent wires reduces worst-case coupling.

### Worked example 6.4 — repeater design

Unit inverter: R = 6 kΩ, C = C_p = 0.5 fF (τ = RC = 3 ps, FO4 = 15 ps). Wire: r = 0.5 Ω/µm, c = 0.2 fF/µm. Line length 5 mm.

```text
W_opt = √(R c/(r C)) = √(6000 · 0.2f / (0.5 · 0.5f)) = √4800 = 69
l_opt = √(2 R (C + C_p)/(r c)) = √(2·6000·1f / (0.5·0.2f)) = √120 000 = 346 µm
(t/l)_min = 4 √(R C r c) = 4 √(3 ps · 0.1 fF·Ω/µm²) = 69.3 ps/mm
5 mm: 5000/346 = 14.4 segments → 14 segments: 346.5 ps (15 gives 346.5 ps too: flat optimum)
unrepeated 5 mm, intrinsic only: 0.38 · (0.5·5000 Ω)(0.2f·5000) = 0.38 · 2500 Ω · 1 pF = 950 ps
```

Repeaters cut the delay almost 3× (even before counting the unrepeated driver). Energy trade: using repeaters 0.7× the optimal size spaced 1.3× farther apart increases delay by only 5% while cutting repeater capacitance per unit length to 54% of the optimal design's (numbers checked by evaluating the t/l expression above).

**Crosstalk control.** Increase spacing; insert **shields** (VDD/GND wires between signals) to make k = 1 and stop noise, at the cost of tracks; route sensitive signals orthogonally on adjacent layers; **stagger repeaters** or **twist/swizzle** bus bits so a victim sees each aggressor in both polarities, averaging the coupling; use differential signalling.

**Low-swing signalling.** Driving a long wire through a small swing V_swing instead of VDD cuts energy from C VDD² to about C VDD V_swing (charge still comes from VDD), e.g. 1 pF at VDD = 1 V and 0.1 V swing: 0.1 pJ instead of 1 pJ, plus the cost of a sense-amplifier receiver and reduced noise margin. Often used for buses and memory bitlines (chapter 12).

**Other options:** pipelining long wires (insert flip-flops when the wire exceeds a cycle), current-mode or transmission-line signalling on top metal.

## 6.5 Combining wires and logical effort

A wire is a fixed capacitance (it does not scale with the gates) plus resistance.

- **Short wires (R_w negligible):** add C_wire to the load of the driving stage. On a branch, the branching effort becomes b = (C_on + C_off + C_wire)/C_on; at the path output, H = (C_load + C_wire)/C_in.
- **Wire-dominated paths:** if C_wire ≫ gate capacitances the path splits into two problems: stages before the wire are sized to drive C_wire (large H), and stages after it start from whatever receiver size the wire can afford. Because b depends on the gate sizes you are solving for, iterate: guess sizes, compute b, resize.
- **Long resistive wires:** add the wire term R_w(C_w/2 + C_L) to the path delay; if it is comparable to a stage delay, widen the wire or insert repeaters (6.4). Logical effort with lumped wire C is then optimistic.

### Worked example 6.5 — a path driving a wire

A NAND2 with input capacitance 4 fF must produce an AND output driving a wire of 150 fF that ends at a 30 fF receiver. Unit inverter: 1 fF input, R = 3 kΩ (τ = 3 ps). Wire resistance 200 Ω.

```text
H = (150 + 30)/4 = 45;  G = 4/3 (NAND2) · 1 (inverters) = 4/3;  F = 60;  N̂ = log4 60 ≈ 3
AND polarity needs NAND2 + odd number of inverters: N = 2 or 4
N = 2: D = 2·60^(1/2) + 2 + 1      = 18.5 τ
N = 4: D = 4·60^(1/4) + 2 + 1+1+1  = 16.1 τ  ⇒ choose 4 stages, f̂ = 2.78
sizes backwards (input C in fF): last inverter 180/2.78 = 64.7; then 23.2; then 8.35; NAND2 (4/3)(8.35)/2.78 = 4.0 ✓
gate delay: 16.1 τ = 48 ps
wire resistance term: R_w (C_w/2 + C_L) = 200 Ω · (75 + 30) fF = 21 ps
last-stage driver resistance: 3 kΩ / 64.7 = 46 Ω  ≪ 200 Ω
```

Total ≈ 69 ps; the wire's own RC adds about 44% that logical effort with a lumped wire would miss. Since the wire resistance is already four times the driver's, making the driver bigger cannot help much; a wider wire (lower R_w) or a repeater would.

## 6.6 Pitfalls

- Length alone does not predict delay: layer, width, vias, neighbours (MCF), receiver load and topology all matter.
- Using lumped RC (0.69RC) for a distributed wire overestimates delay; using lumped C alone for a long wire underestimates it.
- Wire delay ∝ l²: doubling an unbuffered wire quadruples its intrinsic RC (the driver and load terms grow more slowly).
- Ignoring coupling: a "0.1 fF/µm" ground-only estimate can be off by 2–3× for minimum-pitch wires.
- Over-repeating: delay-optimal repeaters waste energy and area; back off.
- Shields must be well tied to the supply; floating or noisy shields do not shield. Shields are not a substitute for extraction.
- Wide wires suffer CMP dishing and slotting rules; very wide wires may need to be split.

## Common mistakes and exam traps

- R = ρL/(tw): resistance depends on thickness *and* width; sheet resistance already contains t.
- Count squares as L/w, not w/L.
- MCF is 0 for same-direction switching and 2 for opposite (for delay); quiet neighbour is 1.
- In the repeater optimum, l_opt is independent of W, and W_opt is independent of C_p.
- Distributed RC: 0.38 RC (true 50%), 0.5 RC (Elmore), 0.69 RC (lumped). State which you use.

## Cheat sheet

```text
R = ρL/(tw) = R□·L/w;   R□ = ρ/t;   Cu ≈ 1.7 (bulk) to 2–3 (thin) µΩ·cm
C = C_gnd + 2 C_adj (×MCF);  plate εwL/h;  coupling ∝ t/s;  dense wire ≈ 0.2 fF/µm
distributed wire: t50 = 0.38 rcl²;  with driver: 0.69 R_d (C_w + C_L) + R_w(0.38 C_w + 0.69 C_L)
crosstalk: ΔV = C_adj/(C_gnd + C_adj) · ΔV_agg · 1/(1+k),  k = τ_agg/τ_vic
repeaters: W = √(Rc/(rC));  l = √(2R(C+C_p)/(rc));  t/l = (2 + √(2(1+C_p/C)))√(RCrc)
skin depth δ = √(2ρ/(ωμ)) ≈ 2 µm in Cu at 1 GHz
low swing energy ≈ C·VDD·V_swing
```

## Practice problems

**1.** A copper wire (ρ = 2.2 µΩ·cm) is 0.3 µm thick, 0.15 µm wide and 2 mm long. Find R□ and R.
**Solution.** R□ = 2.2 × 10⁻⁸ / 0.3 × 10⁻⁶ = 0.0733 Ω/□. Squares = 2000/0.15 = 13 333. R = 0.0733 × 13 333 = 978 Ω.

**2.** If a uniform unbuffered RC wire doubles in length, what happens to its intrinsic RC product?
**Solution.** R and C each double, so RC quadruples (delay ∝ l²); the source and load contributions need not.

**3.** A 1 mm wire has C_gnd = 0.1 fF/µm and C_adj = 0.05 fF/µm to each of two neighbours. Find the effective capacitance when (a) both neighbours switch with it, (b) both are quiet, (c) both switch opposite. What is the ratio of wire-dominated delays?
**Solution.** (a) 0.1 + 2(0)(0.05) = 0.1 fF/µm → 100 fF. (b) 0.1 + 2(1)(0.05) = 0.2 → 200 fF. (c) 0.1 + 2(2)(0.05) = 0.3 → 300 fF. Delays scale 1 : 2 : 3.

**4.** A dynamic node (floating when evaluated high) has 15 fF to ground and 5 fF coupling to a full-swing 1.0 V aggressor. How large is the noise bump? What if the victim were driven by a gate with the same time constant as the aggressor?
**Solution.** Floating: 5/(15 + 5) × 1.0 = 0.25 V. Driven with k = 1: 0.25/2 = 0.125 V.

**5.** Unit inverter R = 4 kΩ, C = C_p = 0.75 fF; wire r = 0.4 Ω/µm, c = 0.18 fF/µm. Find optimal repeater size, spacing and delay for a 10 mm line, and compare with the unrepeated intrinsic delay.
**Solution.** W = √(4000 · 0.18 / (0.4 · 0.75)) = √2400 = 49. l = √(2 · 4000 · 1.5f / (0.4 · 0.18f)) = √166 667 = 408 µm. t/l = 4√(RC·rc) = 4√(3 ps × 0.072 fF·Ω/µm²) = 58.8 ps/mm → 588 ps for 10 mm with about 24–25 repeaters. Unrepeated intrinsic: 0.38 × (4 kΩ)(1.8 pF) = 2.74 ns, so repeaters are about 4.7× faster.

**6.** A gate's output drives an on-path gate of 10 fF and, through a 40 fF wire, an off-path gate of 10 fF. What is the branching effort? Why might it need iteration?
**Solution.** b = (10 + 40 + 10)/10 = 6. If the on-path gate size is itself being chosen by the sizing, b changes when it changes (the wire stays fixed), so resize and recompute until consistent.

**7.** A process shrinks all wire dimensions by S = 1.4 (a typical node step). How do RC delays of a local wire whose length also shrinks, and of a 5 mm global wire, change?
**Solution.** Per unit length R grows by S² = 1.96 while C stays constant. Local wire: length ÷1.4, so R ×1.4 and C ÷1.4 → RC unchanged (but gates got faster, so relatively worse). Global wire: RC ×1.96, nearly doubling, so repeaters or thicker top-metal wires become necessary.

**8.** A 1 pF bus line at VDD = 1.0 V toggles every cycle at 500 MHz (α = 0.5). Compare full-swing and 0.15 V low-swing power.
**Solution.** Full swing: α C VDD² f = 0.5 × 1 pF × 1 × 500 MHz = 250 µW. Low swing: α C VDD V_swing f = 0.5 × 1 pF × 1.0 × 0.15 × 500 MHz = 37.5 µW (plus receiver/sense amplifier power), about 6.7× less.

## Paired lab

Distributed RC wire scaling. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/06-interconnect.py)
- [Rust](../examples/rust/06-interconnect.rs)
