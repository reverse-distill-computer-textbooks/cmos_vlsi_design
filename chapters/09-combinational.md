# 9. Combinational Circuit Design

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Size static CMOS gates, push bubbles to choose a gate-level implementation, order inputs, and derive the logical effort of asymmetric and skewed gates.
- Choose a P/N ratio and use multiple threshold voltages sensibly.
- Analyse ratioed (pseudo-nMOS) and CVSL gates: output-low level, static power, logical effort.
- Explain dynamic logic: precharge/evaluate, footed and unfooted gates, the monotonicity problem, domino, keepers, charge sharing (with calculation) and dual-rail domino.
- Explain pass-transistor logic (transmission gates, CPL, LEAP) and its threshold-drop and delay issues.
- Recognise circuit pitfalls (ratio failures, leakage, charge sharing, noise, minority-carrier injection, back-gate coupling) and the special issues of SOI and subthreshold design.

Background: logical effort (Chapter 4: d = g·h + p, path effort F = G·B·H, best stage effort F^(1/N)) and the transistor models of Chapter 2. Units below: a unit inverter has nMOS width 1 and pMOS width 2 (mobility ratio µn/µp ≈ 2), input capacitance 3, logical effort 1 and parasitic delay p_inv = 1.

## 9.1 Selecting a circuit style

Many circuits implement the same Boolean function. They differ in speed, area, power (dynamic and static), robustness to noise and variation, and design effort. **Static CMOS** is the default: it is robust (full rail-to-rail outputs, no static current, no timing requirements, good noise margins) and is supported by every tool. Other families are used where a specific advantage justifies their risks: ratioed gates for wide NORs, dynamic logic for speed on critical paths, pass-transistor networks for multiplexers and XORs. Judge a style by the end-to-end path delay and energy it achieves, not by one gate in isolation.

## 9.2 Static, ratioed, pass, and dynamic families

### Static CMOS

**Sizing for unit drive.** Size each gate so that its worst-case pull-down and pull-up resistances equal those of a unit inverter. Transistors in series add resistance, so k series devices each need k times the width.

| Gate | nMOS width | pMOS width | Logical effort g per input | Parasitic p |
|---|---|---|---|---|
| Inverter | 1 | 2 | 1 | 1 |
| NAND n | n | 2 | (n + 2)/3 | n |
| NOR n | 1 | 2n | (2n + 1)/3 | n |
| AOI21 (A·B + C)' | A,B: 2; C: 1 | all 4 | A,B: 2; C: 5/3 | 7/3 |
| AOI22 (A·B + C·D)' | 2 | 4 | 2 | 4 |

g = (input capacitance of the gate input)/(input capacitance, 3, of a unit inverter with the same drive). p counts the diffusion width on the output node divided by 3 (the inverter's). NAND gates are better than NOR gates in CMOS because their series transistors are the fast nMOS.

**Bubble pushing.** De Morgan's laws: (A·B)' = A' + B' and (A + B)' = A'·B'. So a NAND is equivalent to an OR with inverted inputs, and a NOR to an AND with inverted inputs. When pushing a bubble through a gate, AND becomes OR and vice versa. Practical rules: static CMOS stages are naturally inverting; a sum-of-products AND-OR becomes NAND-NAND; push bubbles until each stage is a cheap inverting gate, and absorb leftover inversions into the next stage or in the complement of an available signal. Example: F = A·B + C·D can be built as NAND2-NAND2 (two stages), as AOI22 followed by an inverter, or as a single AOI22 if the next stage can use F'. Worked example 4 compares them.

**Input ordering.** In a series stack, the transistor nearest the output is the **outer** input and the one nearest the rail is the **inner** input. Connect the latest-arriving (critical) signal to the outer input. By the time it arrives, the earlier inputs have already discharged the internal nodes, so the late input only discharges the output node through the stack; its effective parasitic delay is lower. Conversely, connecting the critical input innermost forces it to discharge all internal capacitance too.

**Asymmetric gates.** When one input is critical, make its transistor wider and the others narrower so the series resistance still equals one unit. In a NAND2, the condition is 1/w_A + 1/w_B = 1 (in units of the unit nMOS resistance). The critical input gets lower logical effort at the expense of the non-critical one, and of total area and switching capacitance. An extreme case is a reset input that rarely switches: make it as large as needed and the data input close to inverter-like. Worked example 1 sizes one.

**Skewed gates.** A gate that favours one output transition is **skewed**: a **HI-skew** gate has its nMOS shrunk (or pMOS enlarged) to speed the rising output; a **LO-skew** gate speeds the falling output. They are used where only one edge is critical, notably the inverter after a dynamic gate (domino). Logical effort is then defined separately for each edge:

```text
g_u = Cin(skewed gate) / Cin(unskewed inverter giving the same RISING output current)
g_d = Cin(skewed gate) / Cin(unskewed inverter giving the same FALLING output current)
g_avg = (g_u + g_d)/2
```

Derivation for a HI-skew inverter with pMOS 2 and nMOS reduced to 1/2: Cin = 2.5. Rising current comes from pMOS 2, the same as the unit inverter (Cin 3), so g_u = 2.5/3 = 5/6. Falling current comes from nMOS 1/2; the unskewed inverter with nMOS 1/2 has pMOS 1 and Cin 1.5, so g_d = 2.5/1.5 = 5/3. g_avg = 5/4.

| Gate | g_u | g_d | g_avg |
|---|---|---|---|
| HI-skew inverter (P 2, N 1/2) | 5/6 | 5/3 | 5/4 |
| LO-skew inverter (P 1, N 1) | 4/3 | 2/3 | 1 |
| HI-skew NAND2 (P 2, N 1 each) | 1 | 2 | 3/2 |
| LO-skew NOR2 (P 2 each, N 1) | 2 | 1 | 3/2 |

Skewing helps the critical edge (g below the unskewed value) and hurts the other more than it helps, so the average is worse. Use it only when one edge matters.

**P/N ratio.** A 2:1 pMOS:nMOS width gives equal rise and fall resistance, but not minimum average delay. Consider an inverter with nMOS width 1 and pMOS width P driving identical inverters, with mobility ratio r = µn/µp. Load ∝ (1 + P); fall delay ∝ (1 + P)·1; rise delay ∝ (1 + P)·r/P. Average delay ∝ (1 + P)(1 + r/P). Setting the derivative to zero:

```text
d/dP [(1 + P)(1 + r/P)] = (1 + r/P) − (1 + P)·r/P² = 1 − r/P² = 0   ⇒   P_opt = √r
```

For r = 2, P_opt = √2 ≈ 1.4: about 3% faster than P = 2 (worked example 3), with smaller area and power. The optimum is shallow, so designers pick a ratio between √r and r depending on whether they value equal edges (for clock and noise reasons) or minimum average delay and area. When a gate drives a large fixed wire load, the gate's own capacitance matters less and the optimum moves toward equal rise/fall (P → r).

**Multiple threshold voltages.** Processes offer several Vt flavours (for example LVT, SVT, HVT). Lower Vt gives more drive current (faster) but exponentially more subthreshold leakage: each reduction of Vt by S (the subthreshold slope, mV/decade) multiplies leakage by 10. Use low-Vt devices only on critical paths and high-Vt elsewhere; use high-Vt sleep transistors to gate power to idle blocks (MTCMOS, Chapter 5). Mixing Vt also matters for dynamic nodes: low-Vt evaluation transistors leak more and need stronger keepers. Practice problem 8 quantifies this.

### Ratioed circuits: pseudo-nMOS

A **ratioed** gate has a weak, always-on pull-up and a pull-down network that must overpower it. In **pseudo-nMOS** the pull-up is a single pMOS with its gate grounded; the pull-down is the nMOS network of the function. A k-input NOR needs only k + 1 transistors and its input capacitance does not grow with k, making wide NORs (and decoders, PLAs) fast.

Costs:

- **Static power** whenever the output is low, since the pMOS and the pull-down conduct together: P_static = VDD·I_pMOS.
- **VOL > 0**: the output low level is set by the ratio of pull-down to pull-up strength, reducing noise margin. The pull-down must be several times stronger than the pull-up.
- **Slow, weak rising edge**, because the pull-up is deliberately weak.
- **Ratio failure** at skewed corners (slow nMOS, fast pMOS: SF) or low voltage.

**Output low level.** With the pMOS in saturation and the nMOS in the linear region (square law, ignoring λ):

```text
(βp/2)·(VDD − |Vtp|)² = βn·[(VDD − Vtn)·VOL − VOL²/2]
```

Solve the quadratic for VOL (worked example 5).

**Logical effort.** Choose the pMOS to deliver 1/4 of the pull-down's current (a common design choice). A pMOS of width P delivers current like an nMOS of width P/2. With pull-down width N:

```text
Pull-up current = P/2 = N/4
Falling: net current = N − N/4 = 3N/4; equal to a unit inverter's (1) ⇒ N = 4/3, P = 2/3
g_d = Cin/3 = (4/3)/3 = 4/9
Rising: current P/2 = 1/3; the unskewed inverter giving 1/3 has pMOS 2/3, nMOS 1/3, Cin 1
g_u = (4/3)/1 = 4/3
g_avg = (4/9 + 4/3)/2 = 8/9
Parasitic (output diffusion N + P = 2): p_d = 2/3, p_u = 2/1 = 2, p_avg = 4/3
```

For a pseudo-nMOS NOR of any width, each input has nMOS 4/3, so g is the same as for the inverter (g_avg = 8/9), independent of k; parasitic delay grows with k. A pseudo-nMOS NAND2 needs series nMOS of 8/3 each, so g_avg = 16/9: pseudo-nMOS suits NOR, not NAND. Low average logical effort hides the real costs: static power and noise margin.

Variants switch the pull-up off in standby (gate the pMOS with an enable) to remove standby static power.

### Cascode voltage switch logic (CVSL)

CVSL (also called DCVS) is a dual-rail static family. Each gate has two complementary nMOS pull-down networks, one for f and one for f', and two cross-coupled pMOS pull-ups. Inputs and outputs come in both polarities.

```text
        VDD            VDD
         │              │
   ┌─── P1 ───┐   ┌─── P2 ───┐      P1 gate = Y,  P2 gate = Y'
   │          │   │          │
   Y' ────────┘   └──────── Y
   │                         │
 [PDN: f]                 [PDN: f']
   │                         │
  GND                       GND
```

The network implementing f pulls Y' low when f is true; the cross-coupled pMOS then pull Y high and turn off the pull-up on Y'. Example AND2: f-network is A and B in series (on Y'), f'-network is A' and B' in parallel (on Y). Advantages: no static current once settled, both polarities available for free (no inverters), any function including inverting ones. Disadvantages: twice the wiring and pull-down area, and contention during switching: the pull-down must overpower its pMOS until the other side flips, so CVSL is slower than it looks and must be sized as a ratioed circuit.

### Dynamic circuits

A dynamic gate replaces the pull-up network with one clocked pMOS. Operation in two phases:

- **Precharge** (clock φ = 0): the pMOS charges the output (dynamic node) to VDD. A clocked nMOS **foot** transistor at the bottom of the pull-down network is off, so there is no path to ground.
- **Evaluate** (φ = 1): the pMOS turns off and the foot turns on. If the pull-down network conducts, the node discharges; otherwise it floats high, held only by its capacitance.

Advantages: input capacitance is only the nMOS (low logical effort), no contention, the output starts switching once inputs pass Vt (not the inverter midpoint), and no pMOS stacks. Disadvantages: clock load and high activity factor (a node that evaluates low is precharged again every cycle), sensitivity to noise and leakage on the floating node, and timing rules.

**Footed versus unfooted.** The foot prevents a DC path during precharge when inputs are still high. An **unfooted** gate is faster (one fewer series transistor) but its inputs must be low throughout precharge, or precharge must be delayed until they are; domino gates fed by other domino gates can satisfy this.

**Logical effort** (falling output, evaluate phase; the precharge pMOS is clock-driven and does not load the inputs). Size the pull-down stack like a unit inverter's nMOS, counting the foot as one more series device:

| Dynamic gate | Input nMOS width | g |
|---|---|---|
| Inverter, unfooted | 1 | 1/3 |
| Inverter, footed | 2 (foot 2) | 2/3 |
| NAND2, unfooted | 2 | 2/3 |
| NAND2, footed | 3 (foot 3) | 1 |
| NOR2, unfooted | 1 | 1/3 |
| NOR2, footed | 2 (foot 2) | 2/3 |

These are well below the static values (1, 4/3, 5/3). A foot shared by several gates is often made larger, lowering their effort further.

**The monotonicity problem.** During evaluation, a dynamic gate's inputs must be **monotonically rising** (they may go 0→1, never 1→0). A node that has discharged cannot recover until the next precharge. Now cascade two dynamic gates directly: the first gate's output is precharged high and falls during evaluation. At the start of evaluation the second gate sees its input high (the first gate has not finished) and discharges, even if the first gate's output then falls. The error is permanent for that cycle. A dynamic gate's output is monotonically *falling*, which is the wrong direction to drive another dynamic gate.

**Domino logic.** Follow each dynamic gate with a static inverter. The inverter output is low during precharge and can only rise during evaluation, so it can drive the next dynamic gate safely. A chain of domino gates evaluates one after another like falling dominoes. Properties:

- Each domino stage is **non-inverting** (dynamic gate inverts, inverter inverts back), so only monotonic, non-inverting functions (AND, OR, and combinations) can be built directly.
- The inverter is HI-skew, since only its rising output is evaluated: a footed dynamic NAND2 (g = 1) plus HI-skew inverter (g_u = 5/6) has stage-pair effort 5/6, far below two static gates.
- The inverter can be a static gate (for example a NAND2 merging two dynamic nodes: compound domino), giving more logic per stage.
- Inverting functions need either logic restructuring (push the inversion to the inputs, where true and complement are both available from registers) or dual-rail domino.

**Keepers.** The dynamic node floats during evaluate when it should stay high. Leakage through the off pull-down network, charge sharing, and capacitive noise can pull it down. A **keeper** is a small pMOS from VDD to the dynamic node, gated by the domino inverter's output: while the node is high, the inverter output is low and the keeper is on, replacing lost charge. When the pull-down network genuinely discharges the node, it must fight the keeper until the inverter switches and turns the keeper off. So keeper sizing is a ratio problem: strong enough to beat worst-case leakage and noise (FF corner, high temperature, low-Vt), weak enough not to slow or prevent evaluation (slow nMOS, fast pMOS). A keeper of roughly a tenth of the pull-down strength is a typical starting point; a long-channel keeper keeps its strength low without large capacitance. A **full keeper** adds an nMOS to also hold a low node (needed when the clock may stop with the node low).

**Charge sharing.** Consider a dynamic NAND2: output node X (capacitance Cx) precharged to VDD, and the internal node Y between the two series nMOS (capacitance Cy), left at 0 V from an earlier cycle. In evaluate, the top input A rises while the bottom input B stays low. The pull-down should not conduct, but the top transistor connects X to Y and the charge on Cx redistributes. Two cases (Vt is the threshold of the top transistor, with its gate at VDD; body effect ignored):

```text
Case 1 (Cy small): Y charges only until the top transistor cuts off at Vy = VDD − Vt.
        Charge balance: Cx·(VDD − Vx) = Cy·(VDD − Vt)
        Vx = VDD − (Cy/Cx)·(VDD − Vt)              valid if Vx ≥ VDD − Vt
Case 2 (Cy large): the nodes equalise before cutoff.
        Vx = Vy = VDD·Cx/(Cx + Cy)                 valid if Vx < VDD − Vt
Boundary: Cy/Cx = Vt/(VDD − Vt)
```

If Vx falls below the switching threshold of the domino inverter, the output glitches high, which the next stage cannot undo. Remedies: a keeper (restores the node, but slowly if the droop is large), **secondary precharge** transistors that precharge internal nodes as well (removing the charge deficit at the cost of clock load and diffusion capacitance), ordering inputs to keep big internal nodes discharged, and keeping Cx large relative to internal capacitance. Worked example 6 calculates both cases.

**Dual-rail domino.** Build each function and its complement as two domino gates driven by dual-rail inputs, for example f = A·B (series A_h, B_h) and f' = A' + B' (parallel A_l, B_l). Exactly one of the two outputs rises in each evaluation, so any function (including XOR and inversion, which become free by swapping rails) can be built; the pair also signals completion. Costs: about twice the area and wiring, and high power, because one dynamic node of each pair discharges and must be recharged every cycle (activity 1 per pair).

**Other dynamic families.** Multiple-output domino shares a pull-down network between several outputs (common in carry chains). NP (zipper) logic alternates n-type dynamic stages with p-type dynamic stages (precharged low, pMOS evaluation) to avoid the inverters, at the cost of slow pMOS networks. Footless domino uses delayed precharge clocks so that inputs are low before precharge begins.

### Pass-transistor circuits

A pass transistor connects its source and drain when on, passing a signal rather than driving it from a rail.

- An nMOS passes a strong 0 but a **weak 1**: the output rises only to VDD − Vtn, where the transistor cuts off (body effect makes Vtn larger at that source voltage).
- A pMOS passes a strong 1 but a weak 0 (output falls only to |Vtp|).
- A **transmission gate** (nMOS and pMOS in parallel, complementary gates) passes both levels fully but needs both control polarities and has more capacitance.

Consequences of a degraded high (VDD − Vt): a downstream inverter's pMOS is not fully off, so it draws static current and switches slowly; and if a degraded signal drives the *gate* of another nMOS pass transistor, its output can reach only VDD − 2Vt. Drops do not accumulate through a chain of source-to-drain connections with gates at VDD, but they do through gate connections. Series pass transistors also slow down quadratically: a chain of N stages each of resistance R and node capacitance C has Elmore delay R·C·N(N + 1)/2, so long chains need buffers every few stages (practice problem 6).

**Complementary pass-transistor logic (CPL).** Dual-rail nMOS-only pass networks compute f and f'; each output drives a restoring inverter, and cross-coupled pMOS level restorers (each node's pMOS gated by the opposite node) pull the weak high fully to VDD. Pass networks are compact for multiplexers and XOR/XNOR (useful in adders and multipliers). Drawbacks: dual-rail wiring, threshold drop limits low-voltage operation, and the level restorers create a ratio constraint.

**LEAP (lean integration with pass transistors).** Single-rail nMOS pass networks, each followed by an output inverter with a feedback pMOS **level restorer** from the inverter output back to the inverter input. When the pass network delivers VDD − Vt, the inverter output goes low, turning on the restorer, which pulls the node to VDD and stops the inverter's static current. The restorer must be weak enough that the pass network can pull the node low against it (a ratio constraint that worsens at low VDD, where VDD − Vt approaches the inverter threshold). LEAP was used in cell libraries designed for pass-transistor synthesis.

## 9.3 Failure mechanisms

The circuit pitfalls a designer must check, beyond logical correctness:

- **Threshold drops.** Pass transistors and source followers lose Vt. Results: slow edges, static current in receivers, failure at low VDD. Fix with transmission gates or level restorers.
- **Ratio failures.** Any circuit where one device must overpower another (pseudo-nMOS, keepers, level restorers, CVSL, SRAM write, feedback in latches) can fail at a skewed corner (FS/SF) or low voltage. Simulate at those corners with margin.
- **Leakage.** Subthreshold, gate and junction leakage discharge dynamic nodes and latches; worst at high temperature, fast corner, low Vt. Bound the time a dynamic node may float (minimum clock frequency) or add keepers.
- **Charge sharing.** Section 9.2; also occurs in latches and multiplexers whose internal nodes connect to a storage node.
- **Power supply noise.** IR drop and L·di/dt reduce the effective VDD (slower) and shift ground between gates; a dynamic node referenced to a noisy ground can be falsely discharged when its driver's ground bounces. Robust power grids and decoupling (Chapter 13) and noise checks on sensitive nodes.
- **Capacitive coupling (crosstalk).** A switching neighbour couples charge onto a victim; a floating dynamic node can be pulled below the inverter threshold. Shield or space sensitive wires, keep dynamic nodes short.
- **Hot spots.** Local power concentration raises local temperature, slowing and aging circuits there.
- **Minority-carrier injection.** If a diffusion node is driven below ground (or above VDD) by inductive ringing or coupling, its junction forward-biases and injects minority carriers into the substrate. Nearby dynamic nodes or memory cells can collect them and lose charge. Keep sensitive nodes away from I/O and ringing nodes; use guard rings.
- **Back-gate coupling.** A floating dynamic node connected to the gate of a transistor in a downstream static gate couples through that transistor's gate-to-channel capacitance: when the downstream gate's internal node switches, charge couples back onto the dynamic node and disturbs it. Check coupling to every node connected to a dynamic node.
- **Diffusion input noise sensitivity.** When a signal drives the source/drain (diffusion) of a pass transistor rather than a gate, noise on that signal that dips below ground can turn the "off" pass transistor on (its Vgs exceeds Vt) and corrupt the node behind it, for example a latch's storage node. Drive diffusion inputs from local, clean drivers.
- **Process sensitivity.** Circuits that depend on matching or particular ratios work at TT but fail at corners or with mismatch. Prefer robust circuits unless the gain is worth the verification.

## 9.4 Other choices

- **Differential circuits**: CVSL and its pass-gate variants, and differential pass-transistor logic, give both polarities at the cost of wiring.
- **Sense-amplifier logic**: small-swing differential signals evaluated by a clocked sense amplifier (cross-coupled latch) that amplifies them to full swing. Fast and low-energy on high-capacitance buses and in memories (Chapter 12), but needs careful timing and matching.
- **BiCMOS**: bipolar output stages for heavy loads, important historically, little used now.
- **Hybrids**: for example a transmission-gate multiplexer feeding a restoring inverter, or static logic around a few domino critical paths.

| Family | Static power | Robustness | Speed | Area / transistor count | Design effort |
|---|---|---|---|---|---|
| Static CMOS | none (leakage only) | best | baseline | baseline | lowest |
| Pseudo-nMOS | yes when output low | ratio-sensitive, reduced NML | fast wide NOR, slow rise | small | moderate |
| CVSL | none | ratio-sensitive | moderate | dual-rail, larger | moderate |
| Domino | none, but high activity and clock power | noise/leakage/charge sharing | fastest | small pull-down, plus clocking | high |
| Dual-rail domino | as domino, higher | as domino | fast, any function | about 2× domino | high |
| CPL / LEAP | none if restored | threshold drop, ratio of restorer | good for mux/XOR | compact | moderate |

## 9.5 Silicon-on-insulator

In **SOI** the transistors sit in a thin silicon film on a buried oxide (BOX) instead of in the bulk wafer.

Benefits: much smaller source/drain junction capacitance (diffusions sit on oxide), so gates are faster or lower-power; no latchup (no pnpn path through a substrate); less charge collected from particle strikes (lower soft-error rate); and, in stacks, reduced body effect because each body can float with its source.

**Partially depleted (PD) SOI** has a film thicker than the depletion region, leaving a neutral, **floating body** under the channel. **Fully depleted (FD) SOI** has a film so thin that it is entirely depleted, which removes most floating-body effects and allows back-gate biasing through the thin BOX (companion material: FD-SOI became common after the book's era).

PD-SOI design issues:

- **History effect.** The floating body's voltage depends on recent switching (charged by junction leakage and impact ionisation, discharged by switching coupling and forward-biased junctions), so Vt and delay depend on the circuit's past activity, by several percent. Timing must cover both extreme body states.
- **Parasitic bipolar effect.** Source, body and drain form a lateral npn transistor. If a transistor's source, drain and body have all sat high for a long time (body charged up) and the source is then pulled low quickly, the body–source junction forward-biases and the parasitic bipolar transistor conducts briefly even with the gate off. In a dynamic gate this can discharge the dynamic node through "off" devices. Remedies: predischarge (or keep low) internal stack nodes, keepers, and avoid long-held pass-transistor configurations.
- **Self-heating.** The BOX conducts heat poorly, so the channel runs hotter.
- **Body ties** connect the body to a fixed voltage where needed (analog, matched or sensitive devices), at an area cost.

## 9.6 Below-threshold operation

When VDD < Vt, transistors operate in **subthreshold** (weak inversion), where current is exponential in gate voltage:

```text
Ids = I0 · exp((Vgs − Vt)/(n·vT)) · (1 − exp(−Vds/vT)),   vT = kT/q ≈ 25.9 mV at 300 K, n ≈ 1.3–1.6
```

On-current (Vgs = VDD) and off-current (Vgs = 0) have the ratio Ion/Ioff = exp(VDD/(n·vT)), independent of Vt. Gate delay ∝ C·VDD/Ion grows exponentially as VDD falls, so subthreshold logic is very slow (kHz to tens of MHz). It suits applications where energy per operation, not speed, matters: sensors, medical implants, wearables.

**Minimum-energy point.** Energy per operation has a dynamic part α·C·VDD², which falls as VDD falls, and a leakage part VDD·Ioff·T_cycle, which rises at low VDD because the cycle time T grows exponentially and leakage acts for longer. Their sum has a minimum, typically a few hundred mV, near or below Vt. Model: N gates of total capacitance C, activity α, logic depth L_d (cycle T = L_d·t_gate with t_gate = c·VDD/Ion):

```text
E / C = VDD² · [α + L_d · exp(−VDD/(n·vT))]
```

With α = 0.1, L_d = 20, n·vT = 38.8 mV (n = 1.5), a numerical minimum gives VDD ≈ 0.232 V; at the minimum about a third of the energy is leakage. Operating at 0.30 V costs about 21% more energy, at 0.15 V about 44% more. Lower activity (more idle gates) or deeper logic moves the optimum up (α = 0.05 gives 0.267 V), because leakage weighs more. The theoretical floor for a CMOS inverter's supply is about 2·ln 2·vT ≈ 36 mV at room temperature (n = 1).

Design issues:

- **Variation** is amplified: delay ∝ exp(−Vt/(n·vT)), so σ(Vt) = 20 mV gives σ(ln delay) ≈ 0.5; delays vary several-fold. Use larger devices, avoid minimum lengths, and add margin or adaptive control.
- **Ratioed and contention circuits fail**: keepers, level restorers, pseudo-nMOS and standard 6T SRAM writes rely on strength ratios that are exponential in Vt mismatch. Use contention-free latches, 8T or other robust SRAM cells, and static CMOS.
- **Stacks**: Ion/Ioff of a gate degrades with many parallel leaking devices (wide NOR, mux, bitline), so limit fan-in and parallel leakage paths.
- **Temperature**: current rises exponentially with temperature, so delay varies strongly.

Near-threshold operation (VDD slightly above Vt) is a common compromise: most of the energy saving with far less speed loss (companion material).

## 9.7 Pitfalls

- **Equal truth tables do not imply equal behaviour.** Dynamic and static versions of a function differ in timing rules, noise sensitivity and glitches; check both edges and input orderings.
- **Feeding a dynamic gate from a falling or glitching signal** breaks monotonicity; every dynamic input must be from domino outputs or stable before evaluation.
- **Using average logical effort for a skewed gate whose bad edge matters.**
- **Sizing keepers at TT only**: check leakage at FF/hot and evaluation fight at SF.
- **Forgetting static power** in pseudo-nMOS outputs that sit low for long periods.
- **Driving pass-transistor gates with degraded signals** (VDD − 2Vt).
- **Ignoring wire loads and input slopes** when ranking styles; benchmark the whole path.

## 9.8 Historical perspective

nMOS logic was entirely ratioed (depletion-load pull-ups); CMOS replaced it in the 1980s because static power became intolerable. Domino logic, introduced in the early 1980s, powered the fastest microprocessors through the 1990s and early 2000s, but its power, noise sensitivity and design cost made it recede as power limits tightened and variation grew. Pass-transistor families such as CPL appeared in arithmetic units in the 1990s. Subthreshold operation, studied since the 1970s for watches, revived in the 2000s for sensor nodes. Each family's popularity follows technology, CAD support and power constraints, so rankings from an old process should be rechecked with modern characterization.

## Worked examples

### Example 1: Asymmetric NAND2

Input A is critical. Size the nMOS so that A's transistor has width 1.5. What width must B's nMOS have, and what are the logical efforts?

```text
Series resistance must equal unit:  1/w_A + 1/w_B = 1  ⇒  1/1.5 + 1/w_B = 1  ⇒  w_B = 3
pMOS stays 2 each (parallel; each alone must match the unit pMOS)
g_A = (1.5 + 2)/3 = 7/6 ≈ 1.17      g_B = (3 + 2)/3 = 5/3 ≈ 1.67
Symmetric NAND2: g = 4/3 for both (sum 8/3 = 2.67); asymmetric sum = 17/6 = 2.83
```

A's effort drops from 1.33 to 1.17 (12% less); B pays more, and total input capacitance grows slightly.

### Example 2: LO-skew NOR2

Start from the unit NOR2 (nMOS 1, pMOS 4 each) and halve the pMOS to 2 each. Find g_u, g_d and g_avg.

```text
Cin = 1 + 2 = 3
Falling: one nMOS of width 1, same as the unit inverter (Cin 3)        ⇒ g_d = 3/3 = 1
Rising: two pMOS of 2 in series ≡ one pMOS of width 1.
        Unskewed inverter with pMOS 1 has nMOS 1/2, Cin 1.5              ⇒ g_u = 3/1.5 = 2
g_avg = (1 + 2)/2 = 3/2      (unskewed NOR2: g = 5/3 for both edges)
```

The falling edge improves from 5/3 to 1, the rising edge worsens to 2.

### Example 3: Best P/N ratio

With r = µn/µp = 2, compare average delay of inverters with P = 2 and P = √2 driving copies of themselves.

```text
Average delay ∝ (1 + P)(1 + r/P)
P = 2:    3 × 2 = 6.00
P = 1.414: 2.414 × 2.414 = 5.83     ⇒ 2.9% faster, and 19% less total width (2.41 vs 3)
```

For r = 2.5, P_opt = 1.58 and the gain over P = 2.5 is 4.8%.

### Example 4: Bubble pushing and path choice

Implement F = A·B + C·D with path electrical effort H = 6 (no branching). Compare (a) NAND2–NAND2, (b) AOI22–inverter, (c) a single AOI22 producing F' when the next stage can accept it.

```text
(a) G = (4/3)(4/3) = 16/9, P = 2 + 2 = 4, F = G·H = 10.67
    D = 2·F^(1/2) + P = 2 × 3.27 + 4 = 10.53
(b) G = 2 × 1 = 2, P = 4 + 1 = 5, F = 12
    D = 2 × 3.46 + 5 = 11.93
(c) one stage: D = G·H + P = 2 × 6 + 4 = 16
```

NAND–NAND wins at H = 6. The single complex gate loses here because one stage is carrying an effort of 12; it would win only for small H (it has fewer stages and lower parasitic delay when H is near 1).

### Example 5: Pseudo-nMOS output low level and static power

VDD = 1.0 V, Vtn = |Vtp| = 0.3 V, square-law devices, βn = 4·βp, βp = 100 µA/V². Find VOL, the static current, and the static power of 1000 such gates with outputs low half the time.

```text
(βp/2)(0.7)² = 4βp·[0.7·VOL − VOL²/2]
0.245 = 4(0.7·VOL − 0.5·VOL²)  ⇒  2·VOL² − 2.8·VOL + 0.245 = 0
VOL = [2.8 − √(2.8² − 4·2·0.245)]/4 = (2.8 − 2.425)/4 = 0.094 V
Check: nMOS linear since VOL < Vgs − Vtn = 0.7 V; pMOS saturated since VDD − VOL > 0.7 V ✓

I_static = (βp/2)(VDD − |Vtp|)² = 50 µA/V² × 0.49 V² = 24.5 µA   ⇒  24.5 µW per low gate
1000 gates, low 50% of the time: 500 × 24.5 µW = 12.3 mW
```

With βn = 2βp, VOL rises to 0.205 V, eroding the low noise margin: the ratio must be large.

### Example 6: Charge sharing

A dynamic NAND2 has Cx = 30 fF, VDD = 1.0 V, Vt = 0.3 V. The internal node starts at 0 V; A rises, B stays low. Find Vx for Cy = 6 fF and Cy = 15 fF. The domino inverter switches at 0.6 V.

```text
Boundary: Cy/Cx = Vt/(VDD − Vt) = 0.3/0.7 = 0.43  (Cy = 12.9 fF)

Cy = 6 fF (below boundary) → Case 1:
    Vx = 1.0 − (6/30)(0.7) = 0.86 V   (≥ 0.7 ✓, top transistor cut off with Vy = 0.7 V)
Cy = 15 fF (above boundary) → Case 2:
    Case-1 formula would give 0.65 V < 0.7 V: inconsistent, so the nodes equalise:
    Vx = 1.0 × 30/45 = 0.667 V
```

Both stay above the 0.6 V threshold, but the 15 fF case leaves only 67 mV of margin before noise or leakage, too little. In Case 2 the node stays above 0.6 V only while Cy ≤ Cx(1/0.6 − 1) = 20 fF. A keeper or a secondary precharge transistor on the internal node is needed for the larger Cy.

## Common mistakes and exam traps

- Logical effort counts input capacitance relative to an inverter of **equal drive**, not equal size.
- For skewed gates, use g_u for a rising-output arc and g_d for a falling one, not the average.
- Pseudo-nMOS g looks small (8/9) but the gate burns static power and has VOL > 0.
- A dynamic gate's output cannot drive another dynamic gate directly; domino stages are non-inverting.
- Check which charge-sharing case applies before using a formula.
- An nMOS pass gate's high output is VDD − Vt (larger Vt with body effect), and a degraded signal on a pass gate's *gate* gives VDD − 2Vt.
- Optimum P/N ratio for average delay is √(µn/µp), not µn/µp.

## Summary / cheat sheet

```text
Unit inverter: N 1, P 2, Cin 3, g 1, p 1
NAND n: g (n+2)/3, p n     NOR n: g (2n+1)/3, p n     AOI21: g 2 (AND inputs), 5/3; AOI22: g 2, p 4
Bubble pushing: (AB)' = A'+B', (A+B)' = A'B'; AND-OR → NAND-NAND
Input order: latest input nearest the output
Asymmetric NAND2: 1/wA + 1/wB = 1
Skew: HI-skew inv 5/6, 5/3, 5/4 | LO-skew inv 4/3, 2/3, 1 | HI NAND2 1, 2, 3/2 | LO NOR2 2, 1, 3/2  (g_u, g_d, avg)
P/N optimum for average delay: P = √r
Multi-Vt: leakage × 10 per S of Vt reduction
Pseudo-nMOS (pull-up 1/4): N 4/3, P 2/3; g_d 4/9, g_u 4/3, avg 8/9 (NOR any width); static power when low
CVSL: dual-rail PDNs + cross-coupled pMOS; no static power, contention
Dynamic g (falling): unfooted inv 1/3, footed inv 2/3, footed NAND2 1, footed NOR2 2/3
Monotonicity: inputs may only rise during evaluate → domino = dynamic + HI-skew inverter
Keeper: weak pMOS fed by inverter output; ratio between leakage and evaluate fight
Charge sharing: case 1 Vx = VDD − (Cy/Cx)(VDD − Vt); case 2 Vx = VDD·Cx/(Cx+Cy); boundary Cy/Cx = Vt/(VDD−Vt)
Pass gates: nMOS weak 1 (VDD−Vt), pMOS weak 0, TG full swing; chain delay ∝ N(N+1)/2
SOI: low Cdiff, no latchup; PD floating body: history effect, parasitic bipolar, self-heating
Subthreshold: I ∝ exp((Vgs−Vt)/(n vT)); Ion/Ioff = exp(VDD/(n vT)); min energy ~0.2–0.4 V
```

## Practice problems

**1.** Derive the logical effort and parasitic delay of a NAND3 and a NOR3. Which would you use to build a 3-input AND driving a large load, and why?

**Solution.** NAND3: nMOS 3 in series, pMOS 2 in parallel; Cin = 5, g = 5/3; output diffusion = 3 (top nMOS) + 3 × 2 (pMOS) = 9, p = 3. NOR3: nMOS 1, pMOS 6 in series; Cin = 7, g = 7/3; output diffusion = 3 × 1 + 6 = 9, p = 3. Build AND3 as NAND3 followed by an inverter (path G = 5/3), not NOR3 with inverted inputs (G = 7/3 plus input inverters). NAND is preferred because its series devices are nMOS.

**2.** Redesign the pseudo-nMOS inverter with the pull-up delivering 1/3 (instead of 1/4) of the pull-down current, still matching a unit inverter's falling current. Find N, P, g_d, g_u, g_avg, and state the trade-off.

**Solution.** P/2 = N/3 and N − N/3 = 2N/3 = 1 ⇒ N = 3/2, P/2 = 1/2 ⇒ P = 1. g_d = (3/2)/3 = 1/2. Rising current 1/2 corresponds to an unskewed inverter with pMOS 1, nMOS 1/2, Cin 1.5, so g_u = 1.5/1.5 = 1. g_avg = 3/4 (versus 8/9). The gate is faster on average, but its stronger pull-up raises VOL (smaller low noise margin) and increases static current (P doubled from 2/3 to 1, so about 1.5× the static power).

**3.** A dynamic NAND3 has Cx = 24 fF and two internal nodes of 6 fF each, both at 0 V. The top two inputs rise; the bottom stays low. VDD = 1.0 V, Vt = 0.3 V. Find Vx. How small must the total internal capacitance be to keep Vx ≥ 0.8 V?

**Solution.** Total Cy = 12 fF, Cy/Cx = 0.5 > 0.43, so Case 2: Vx = 24/36 = 0.667 V (Case 1 would give 1 − 0.5 × 0.7 = 0.65 V < 0.7 V, inconsistent). For Vx ≥ 0.8 V we must be in Case 1: 1 − (Cy/24)(0.7) ≥ 0.8 ⇒ Cy ≤ 24 × 0.2/0.7 = 6.9 fF. Secondary precharge on the internal nodes, or a keeper, would be needed with 12 fF.

**4.** A designer cascades two footed dynamic AND-OR gates directly (no inverters) and finds the second gate's output wrong whenever the first gate evaluates low. Explain, and give two fixes. How would you implement F = (A·B)' in domino?

**Solution.** The first gate's output is precharged high and falls only after its pull-down discharges it. At the start of evaluation the second gate sees that input still high and discharges; when the input later falls, the second gate cannot recharge until the next precharge, so its output stays wrong. This violates the rule that dynamic inputs may only rise during evaluation. Fixes: insert a static inverter after each dynamic gate (domino); or use NP (zipper) logic with alternating p-type dynamic stages; or clock the stages on different phases so inputs are stable before evaluation. (A·B)' is inverting, so in domino use dual-rail: F = A' + B' computed from the complement rails (parallel A_l, B_l pull-down), with A·B computed on the other rail if needed; or push the inversion back to the registers that supply A and B.

**5.** VDD = 1.0 V and Vt = 0.3 V for all nMOS (ignore body effect). Node X is driven to VDD through an nMOS pass transistor whose gate is at VDD. X then drives the gate of a second nMOS pass transistor that passes VDD to node Y. Find the high levels of X and Y, and what happens if X drives an inverter instead.

**Solution.** X rises until the first transistor's Vgs = Vt: VX = 1.0 − 0.3 = 0.7 V. The second transistor has gate at 0.7 V, so Y rises only to 0.7 − 0.3 = 0.4 V (VDD − 2Vt), probably below a receiver's switching threshold. If X drives an inverter, its pMOS sees Vgs = 0.7 − 1.0 = −0.3 V, right at its threshold, so it is not fully off: static current flows and the inverter's output low is degraded. A level restorer or transmission gate fixes this; body effect would make the drop larger in practice.

**6.** Eight transmission gates in series each have effective resistance 2 kΩ, with 3 fF at each intermediate and output node, driven by an ideal source. Find the Elmore delay (use 0.69·Elmore for the 50% point). Then compare breaking the chain into two groups of 4 or four groups of 2 with non-inverting buffers of 15 ps delay between groups (treat each buffer as an ideal source for the next group).

**Solution.** RC = 6 ps. Unbuffered: 0.69 × 6 × 8 × 9/2 = 149 ps. Two groups of 4: each 0.69 × 6 × 4 × 5/2 = 41.4 ps; total 2 × 41.4 + 15 = 97.8 ps. Four groups of 2: each 0.69 × 6 × 3 = 12.4 ps; total 4 × 12.42 + 3 × 15 = 94.7 ps. Buffering cuts delay by over a third because delay grows quadratically with chain length; the optimum group size here is 2–3 (it scales as √(t_buffer/RC)).

**7.** A subthreshold design has Vt = 0.35 V and n·vT = 38.8 mV. (a) By what factor does gate delay increase if VDD drops from 0.30 V to 0.25 V? (b) Using the energy model of Section 9.6 with α = 0.1 and L_d = 20, is 0.25 V above or below the minimum-energy point, and roughly how much energy does it cost relative to the optimum?

**Solution.** (a) t ∝ VDD/exp((VDD − Vt)/(n·vT)). Ratio = (0.25/0.30) × exp(0.05/0.0388) = 0.833 × 3.63 = 3.0. Delay triples for a 50 mV drop. (b) The optimum is about 0.232 V, so 0.25 V is just above it; E ∝ V²(0.1 + 20·e^(−V/0.0388)) gives E(0.25) ≈ 1.02 × E_min (within a few percent, because the minimum is flat), whereas 0.30 V costs about 21% more.

**8.** In a process with subthreshold slope 90 mV/decade, low-Vt devices have Vt 100 mV below high-Vt devices. By what factor does a low-Vt gate leak more? If 10% of a block's gates are made low-Vt, how does the block's leakage compare with an all-high-Vt block?

**Solution.** Factor = 10^(100/90) = 12.9. Block leakage relative to all-HVT = 0.9 × 1 + 0.1 × 12.9 = 2.19, more than double, for speeding up only the critical 10%. Using low-Vt everywhere would multiply leakage by 12.9, which is why low-Vt cells are restricted to critical paths.

## Check yourself

Why can two complementary static gates and a domino gate implement the same function but require different protocol checks? Dynamic evaluation has a precharge/evaluate timing contract. The domino version also requires monotonically rising inputs during evaluation, enough precharge time, a keeper sized against leakage and noise, and a charge-sharing check; the static version needs none of these.

## Paired lab

Dynamic precharge, evaluate, and restore. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/09-combinational.py)
- [Rust](../examples/rust/09-combinational.rs)
