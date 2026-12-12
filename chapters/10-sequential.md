# 10. Sequential Circuit Design

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Write and use the max-delay (setup) and min-delay (hold) inequalities for flip-flops, two-phase transparent latches and pulsed latches, with and without clock skew.
- Explain time borrowing, compute how much is available, and trace data through a latch pipeline cycle by cycle.
- Draw and critique transistor-level latches and flip-flops: transmission-gate, tristate-feedback, C²MOS, TSPC, pulsed latches, semidynamic/hybrid flops and the sense-amplifier flip-flop; say which are static and which dynamic.
- Model metastability, compute synchronizer MTBF, and choose a safe clock-domain-crossing structure.
- State the timing condition for a wave pipeline.

Notation used throughout (all are positive times):

```text
Tc        clock period                 tpw      pulse width (pulsed latch)
tpd       logic propagation delay      tcd      logic contamination (min) delay
tpcq      clock -> Q propagation        tccq     clock -> Q contamination
tpdq      D -> Q propagation (latch     tcdq     D -> Q contamination
          already transparent)
tsetup    setup time                   thold    hold time
tskew     worst clock skew between launching and capturing elements
tnonoverlap  gap between phi1 falling and phi2 rising (two-phase clocks)
```

The older shorthand in this repo, tCQ,max and tCQ,min, is the same thing as tpcq and tccq.

## 10.1 State needs time assumptions

Combinational logic has outputs that depend only on present inputs. A sequential circuit also has *state*, held in storage elements, and the clock decides when that state is allowed to change. The job of a sequencing element is to keep the token of data belonging to cycle k separate from the token belonging to cycle k+1. Without sequencing, a fast path would let the next token overtake the current one (a *race*).

Two kinds of storage element:

- **Latch** (level-sensitive). When its clock is high (for a positive latch) it is *transparent*: Q follows D after tpdq. When the clock falls it becomes *opaque* and holds the last value. Setup and hold are measured around the falling (closing) edge.
- **Flip-flop** (edge-triggered). Q changes only in response to the rising edge, copying the value D had just before it. Setup and hold are measured around the rising edge. A flip-flop is usually two back-to-back latches clocked on opposite phases (master–slave).

Every element has a contract: D must be stable from tsetup before the sampling edge until thold after it. Inside that contract the outputs are guaranteed; outside it the element may produce a wrong value or go metastable (10.6). The *sequencing overhead* is the part of each cycle the sequencing elements eat, so it is unavailable for logic. Reducing overhead and tolerating clock skew are the two forces behind every design choice in this chapter.

**Static vs dynamic storage.** A *static* element keeps its state indefinitely while powered, because a feedback loop actively restores the node. A *dynamic* element stores charge on a floating node, so the value leaks away after some microseconds to milliseconds. Dynamic elements are smaller and faster, but they fail if the clock stops or slows (for example during test or power-down), and they are sensitive to noise and charge sharing.

## 10.2 Timing static paths

Three sequencing methods are compared: flip-flops, two-phase transparent latches (clocks φ1 and φ2, ideally non-overlapping), and pulsed latches (one latch per cycle, transparent for a short pulse tpw just after the rising edge).

### Max-delay (setup) constraints

**Flip-flops.** Launch at the rising edge: data leaves Q at tpcq, goes through logic in tpd and must arrive tsetup before the next rising edge:

```text
tpcq + tpd + tsetup <= Tc        =>   tpd <= Tc - (tsetup + tpcq)
sequencing overhead = tpcq + tsetup
```

**Two-phase latches.** In steady state, data arrives at each latch while it is transparent, so each latch costs only its D→Q delay. One cycle contains two latches and two logic blocks (tpd = tpd1 + tpd2):

```text
2 tpdq + tpd1 + tpd2 <= Tc       =>   tpd <= Tc - 2 tpdq
sequencing overhead = 2 tpdq
```

This assumes data arrives while latches are open. If data arrives before a latch opens, that latch launches at tpcq after its opening edge instead, and the half-cycle boundary matters again. The total for the cycle is still the binding constraint as long as no latch's setup time is violated.

**Pulsed latches.** One latch per cycle. Two cases: data arrives while the latch is open (cost tpdq), or data arrives before the pulse and must satisfy setup to the *falling* edge of the pulse, which comes tpw after the rising edge:

```text
tpd <= Tc - max(tpdq, tpcq + tsetup - tpw)
sequencing overhead = max(tpdq, tpcq + tsetup - tpw)
```

With a wide enough pulse the overhead is a single tpdq, the lowest of the three methods.

### Min-delay (hold) constraints

The question is: can data launched by the *same* clock edge race through and corrupt the capturing element before its hold time ends?

**Flip-flops.** Both flops see the same edge. The new data reaches the next D at tccq + tcd and must not arrive before thold:

```text
tccq + tcd >= thold              =>   tcd >= thold - tccq
```

Note that Tc does not appear. A hold violation cannot be fixed by slowing the clock; only by adding delay to the short path (or reducing skew).

**Two-phase latches.** The φ1 latch opens on φ1's rise and launches new data. That data must not reach the φ2 latch until thold after the φ2 latch closed, which happened on the *previous* φ2 falling edge, tnonoverlap before φ1 rose. So tccq + tcd ≥ thold − tnonoverlap, and likewise for the other half-cycle:

```text
tcd1, tcd2 >= thold - tccq - tnonoverlap
```

Each half-cycle of logic must satisfy this separately. With non-overlap the right-hand side is often negative, so latch systems need no hold buffers at all; that is their big hold-time advantage.

**Pulsed latches.** The latch stays open for tpw after the rising edge, which extends the hold window by tpw:

```text
tcd >= thold - tccq + tpw
```

Wide pulses therefore trade lower max-delay overhead and more time borrowing for a harder hold constraint. This is the defining compromise of pulsed latches.

### Time borrowing

Because a latch is transparent for a while, a slow logic block can run past the nominal half-cycle boundary and "borrow" time from the next block, provided the next block is short enough to give it back before the cycle ends. Flip-flops present a hard edge, so they allow no borrowing; slack in one stage is wasted and cannot help a neighbour.

Borrowing limits (data must still meet setup before the latch closes):

```text
two-phase latches:  tborrow <= Tc/2 - (tsetup + tnonoverlap)
pulsed latches:     tborrow <= tpw - tsetup
```

Borrowing is also what makes latch designs tolerant of imbalance between pipeline stages and of clock skew (below). Loops that borrow must still satisfy the total-cycle constraint: borrowing moves time inside a cycle, it does not create time.

### Clock skew

Skew is the difference in arrival time of the "same" clock edge at two elements. Assume the worst case in each check: for setup, the capture clock arrives tskew early; for hold, it arrives tskew late.

```text
Flip-flops
  setup: tpd <= Tc - (tpcq + tsetup + tskew)
  hold:  tcd >= thold - tccq + tskew

Two-phase latches
  setup: tpd <= Tc - 2 tpdq                      (skew does not appear: data passes
                                                  through transparent latches)
  hold:  tcd1, tcd2 >= thold - tccq - tnonoverlap + tskew
  borrow: tborrow <= Tc/2 - (tsetup + tnonoverlap + tskew)

Pulsed latches
  setup: tpd <= Tc - max(tpdq, tpcq + tsetup - tpw + tskew)
  hold:  tcd >= thold - tccq + tpw + tskew
  borrow: tborrow <= tpw - (tsetup + tskew)
```

Skew hurts flip-flops on both constraints. For latches, skew only eats into the borrowing budget (and the hold margin): as long as data arrives while latches are transparent, skew is hidden. That *skew tolerance* is the second big reason high-performance designs used latches.

## 10.3 Latches and flip-flops

### Latch circuits

1. **Transmission-gate (TG) latch, dynamic.** A TG controlled by clk and clk_b driving a storage node. Two transistors, but: the output node floats when opaque (dynamic), the input is an unbuffered diffusion connection so noise on D can corrupt it, and the output is not buffered so a load can disturb the stored charge.
2. **Inverting dynamic latch.** TG followed by an inverter: the output is now driven, but the node is still dynamic.
3. **Tristate (clocked-inverter) latch.** Combine the input inverter and TG into one clocked inverter (four-transistor stack). Fewer devices, less diffusion exposed, still dynamic.
4. **Static latch with feedback.** Add a feedback inverter plus a clocked (tristate) feedback element, or a weak keeper. When transparent the feedback is off (clocked) or overpowered (keeper); when opaque the feedback holds the node. Clocked feedback avoids ratioed contention and works at low voltage; a weak keeper is smaller but must be sized so the input can overpower it.
5. **Robust "standard-cell" latch.** Input inverter (protects the TG from input noise and removes the diffusion input), TG, clocked feedback, output inverter (isolates the storage node from output noise). This is the default static latch in cell libraries.

**C²MOS (clocked CMOS) latch.** A clocked inverter: from VDD, a PMOS driven by D, a PMOS driven by clk_b, an NMOS driven by clk, an NMOS driven by D, to ground. A C²MOS master–slave flip-flop is insensitive to clock overlap: while clk and clk_b are both high (1–1 overlap) only the NMOS clock devices conduct, so each stage can only pull *down*. Data would need a pull-down in the master followed by a pull-up in the slave to race through two inverting stages, and the pull-up is disabled. The mirror argument covers 0–0 overlap. The protection holds only if clock edges are reasonably sharp.

**TSPC (true single-phase clock) latches and flip-flop.** These use only clk, never clk_b, which removes the inverter-generated skew between complementary clocks. A TSPC flip-flop is built from about 9–11 transistors arranged as dynamic stages that are alternately precharged and evaluated. TSPC is fast and compact but dynamic, sensitive to slow clock edges and charge sharing, and harder to characterize. It is used in high-speed dividers and prescalers.

### Flip-flop circuits

**Conventional master–slave flip-flop.** A negative latch (master, transparent when clk is low) followed by a positive latch (slave, transparent when clk is high). Before the edge the master tracks D; at the rising edge the master closes and the slave opens, passing the captured value to Q. Its setup time is the master's setup; tpcq is the slave's clock-to-Q. Two hazards:

- *Clock overlap.* If clk and clk_b overlap because of the local clock inverter delay, both latches can be partly on and data can race through. Careful design keeps the hold time near zero or slightly negative.
- *Overhead.* tpcq + tsetup is roughly two latch delays.

**Pulsed latch.** A plain latch clocked by a short pulse. A pulse generator ANDs clk with a delayed, inverted copy of clk (for example through three inverters), giving a pulse about three inverter delays wide on each rising edge. The pulse can be generated locally per latch (good pulse shape, more power) or shared by a group of latches (less power, but pulse width varies with load and wire).

**Pulsed (hybrid) flip-flops.** These build the pulse into a flip-flop so it captures on a narrow window. The Hybrid Latch Flip-Flop (HLFF) and the Klass semidynamic flip-flop (SDFF) have a dynamic first stage that evaluates during the short window after clk rises, followed by a static output stage. They have soft edges (small or negative setup time, so some borrowing) and low overhead, but a hold time about equal to the pulse width. SDFF also lets you fold logic (for example an OR or a mux) into the dynamic first stage nearly for free.

**Sense-amplifier flip-flop (SAFF).** The first stage is a precharged differential sense amplifier (StrongARM-latch style): while clk is low both internal outputs precharge high; on the rising edge the amplifier compares D and D_b and one side discharges, so the cross-coupled devices regenerate it to a full rail. These set/reset pulses then drive an SR latch that holds Q for the rest of the cycle. Advantages: works with small input swing (differential), very small setup and hold, low clock load. Disadvantage: the SR latch adds delay (classic versions are asymmetric between rising and falling outputs; improved latches fix this).

**Differential flip-flops.** Differential inputs and outputs (from dual-rail logic) avoid a local inverter; the SAFF is the main example.

### Resettable, enabled and logic-merged elements

- **Synchronous reset:** AND (or NOR) the reset into the D input; it takes effect at the next edge. Adds delay to the data path only.
- **Asynchronous reset:** replace the inverters in *both* master and slave forward and feedback paths with NAND/NOR gates so reset forces the state immediately, whatever the clock. Removing reset must meet *recovery* and *removal* times, which play the roles of setup and hold.
- **Enable:** either a 2:1 mux in front of D that recirculates Q when disabled (always safe, adds a mux delay to the data path), or clock gating (saves power, but the gated clock must be glitch-free. The standard gater latches the enable while clk is low and ANDs it with clk, so the enable cannot change while clk is high).
- **Logic in the latch:** muxes, ANDs or a domino gate can be merged into the first stage of a latch or SDFF, removing a gate delay from the critical path.

### Static vs dynamic summary

| Element | Static? | Clock phases | Notes |
|---|---|---|---|
| TG / tristate latch, no feedback | dynamic | clk, clk_b | smallest; fails if clock stops |
| Robust latch with clocked feedback | static | clk, clk_b | library default |
| C²MOS latch / flop | dynamic (static with feedback) | clk, clk_b | tolerant of clock overlap |
| TSPC | dynamic | clk only | fast, needs sharp edges |
| Pulsed latch | static or dynamic | pulse | lowest overhead, hold = +tpw |
| HLFF / SDFF | semidynamic | clk (internal pulse) | soft edge, logic merge, long hold |
| SAFF | first stage dynamic, SR latch static | clk | small swing in, tiny setup/hold |

## 10.4 Implementation methodology

**Choosing a sequencing method.**

- *Flip-flops*: easiest to design, verify and synthesize (one edge, standard static timing analysis). They pay the full overhead tpcq + tsetup, add skew to both constraints, and need hold buffers on short paths. They are the default in ASICs.
- *Two-phase latches*: lower overhead (2 tpdq), skew tolerance, time borrowing, and nearly hold-free operation with non-overlapping clocks. The cost is two clock phases to distribute, twice as many latches, and more complex timing analysis because borrowing crosses stage boundaries.
- *Pulsed latches*: the lowest overhead (one tpdq), some borrowing and skew tolerance, and only one latch per cycle. The cost is a severe hold constraint, the difficulty of producing a clean pulse across process corners, and more verification.

Use characterized elements, audit resets and clock enables, and define timing exceptions (multicycle, false paths) conservatively, since a wrong exception hides a real failure.

**Low-power sequential elements.** Clock power is often 20–40% of chip power, because the clock toggles every cycle and has high activity. Techniques: clock gating (above); smaller clock loads per element (pulsed latches, SAFF); *dual-edge-triggered* flip-flops, which capture on both edges so the clock runs at half frequency for the same data rate; and conditional capture, where an element skips its internal transitions when D equals Q.

**Two-phase timing types (a verification discipline).** Give every signal a suffix that records when it is stable, and let tools check that latches and logic connect legally:

- `_s1`: stable throughout φ1 (for example the output of a φ2 latch, which is opaque during φ1). `_s2`: stable throughout φ2.
- A φ1 latch takes `_s1` inputs and produces `_s2` outputs; a φ2 latch takes `_s2` and produces `_s1`.
- Combinational logic keeps the type of its inputs; mixing `_s1` and `_s2` inputs in one gate is illegal.
- `_q1` / `_q2` are qualified (gated) clocks: φ1 ANDed with an `_s1` signal, so the gate cannot glitch while φ1 is high.
- `_v1` / `_v2` mark signals that are only guaranteed valid around the end of a phase (for example domino outputs).

These rules catch half-cycle paths and glitchy gated clocks by name, before any timing analysis is run.

## 10.5 Sequencing dynamic logic

Domino gates precharge while clk is low and evaluate while clk is high. Once a domino node has discharged it cannot recover until the next precharge, so inputs must be *monotonically rising* during evaluation, and a gate's inputs must not fall during evaluation.

**Traditional domino pipeline.** Domino blocks clocked by clk are followed by latches that hold the result while the blocks precharge, and a second bank of domino on clk_b evaluates while the first precharges. Each half-cycle pays a latch delay and a clock-skew margin, and the evaluation must finish before the phase ends because there is no time borrowing across a hard edge. The overhead is roughly 2 tpdq + 2 tskew per cycle, which is large relative to fast domino logic.

**Skew-tolerant domino (opportunistic time borrowing).** Remove the latches and use overlapping clock phases (two phases with overlap, or four phases φ1…φ4 each delayed a quarter-cycle). Because the next phase starts evaluating *before* the previous phase begins precharging, data flows from phase to phase without latches. Requirements:

- The overlap between phases must exceed the clock skew plus a hold time, so each gate's inputs are still valid when it evaluates.
- Each gate's precharge must finish before its evaluation phase begins again.

This removes nearly all sequencing overhead, tolerates skew, and lets time be borrowed across phase boundaries. Its costs are generating and distributing the overlapping phases, and careful verification.

**Storage lifetime.** Dynamic nodes lose charge through subthreshold and junction leakage, so there is a *maximum* time a node may float (sets a minimum clock frequency unless keepers are added). The minimum race bounds from 10.2 still apply. Keepers, which are weak PMOS devices fed back from the domino output, make the nodes static at some speed cost.

## 10.6 Clock-domain crossings

### Metastability

A bistable element has a third, unstable equilibrium Vm (about VDD/2 for a cross-coupled inverter pair). If D changes inside the aperture around the clock edge, the latch can start near Vm. Linearizing around Vm, the deviation grows exponentially:

```text
V(t) - Vm = (V(0) - Vm) * exp(t / tau)        tau = C / G  (node capacitance over
                                                small-signal transconductance of the loop)
```

The closer V(0) is to Vm, the longer the output takes to reach a valid logic level, without bound. If D changes uniformly at random relative to the clock, the probability that the output has not resolved within an extra time t' beyond its normal tpcq is

```text
P(tDQ > tpcq + t') = (T0 / Tc) * exp(-t' / tau)
```

where T0 is an aperture constant characteristic of the element (a few tens of ps). A synchronizer fails when the extra resolution time needed exceeds the resolution time tr available. If the asynchronous input changes N times per second, each change gives one chance to fail, so

```text
MTBF = 1 / (N * P(failure)) = Tc * exp(tr / tau) / (N * T0)
```

The exponential means a few extra τ of resolution time buys orders of magnitude of MTBF. Metastability can be made improbable but never impossible.

### Simple (two-flop) synchronizer

The first flop samples the asynchronous input and may go metastable. The second flop samples the first one a full cycle later. The resolution time available is

```text
tr = Tc - tpcq - tsetup        (no logic between the two flops)
```

Any combinational logic between the flops subtracts directly from tr, so the rule is: no logic between synchronizer flops. A third flop adds roughly another Tc - tpcq - tsetup of resolution time (a standard approximation). Synchronizer flops should have a small τ (high gain, low capacitance), which ordinary minimum-size cells do not always provide.

### Communicating between asynchronous domains

- **Single-bit level or slow control:** two-flop synchronizer.
- **Pulse or event:** convert to a toggle or level, synchronize, then edge-detect in the receiving domain. A narrow pulse can be missed entirely.
- **Multi-bit data:** never synchronize each bit independently; bits can resolve on different cycles and form a value that never existed. Use either
  - a **handshake**: hold the data stable, send a single REQ bit through a synchronizer, wait for a synchronized ACK (four-phase: REQ↑, ACK↑, REQ↓, ACK↓). Correct but slow (several cycles per transfer); or
  - an **asynchronous FIFO**: dual-ported memory with a write pointer in the write domain and a read pointer in the read domain. Each pointer is converted to **Gray code** before it is synchronized into the other domain to compute full or empty. Only one bit changes per increment, so a pointer sampled mid-change is either the old or the new value, both safe (pessimistic) for full/empty.

**Common synchronizer mistakes:** independent synchronization of a bus; logic (glitches) before or between synchronizer flops; fanning one asynchronous signal out to several synchronizers, which can disagree; forgetting that a synchronizer adds latency so a handshake protocol must tolerate it.

**Arbiters.** An arbiter decides which of two asynchronous requests came first. It uses a cross-coupled NAND pair (an SR latch) followed by a *metastability filter*, which holds both grants low until the latch outputs differ by more than a threshold voltage. The arbiter may take arbitrarily long to decide, but it never grants both.

**Degrees of synchrony:** synchronous (same clock); *mesochronous* (same frequency, unknown but fixed phase, so a one-time phase alignment works); *plesiochronous* (nearly the same frequency, so phase drifts slowly and an occasional slip or elastic buffer is needed); *periodic* (different but known frequencies, so a safe sampling time can be predicted); *asynchronous* (no relationship, so a full synchronizer is needed).

## 10.7 Wave pipelines

A wave pipeline launches new data into a combinational block before the previous wave has reached the output, relying on the spread of path delays rather than registers to keep waves apart. Let the block (including launch clock-to-Q) have delays between tmin and tmax. Wave k is launched at k·Tc and is stable at the output from k·Tc + tmax until (k+1)·Tc + tmin, when the next wave's fastest path arrives. Sampling at a fixed latency TL after launch needs

```text
TL >= tmax + tsetup
TL + thold <= Tc + tmin
=>  Tc >= (tmax - tmin) + tsetup + thold   (+ skew and jitter terms, roughly 2 tskew)
```

The cycle time depends on the *difference* between the longest and shortest paths, not on tmax. The number of waves in flight is about TL/Tc. Practical difficulty: tmax − tmin must stay small across process, voltage, temperature and data-dependent delay, which needs balanced paths (padding short paths) and tight variation control. Wave pipelining has been used in a few memory and multiplier designs but rarely in general logic.

## 10.8 Pitfalls

- Increasing the period cannot fix a simple same-edge hold violation: Tc does not appear in the flip-flop hold inequality.
- Two independently synchronized data bits can emerge on different cycles.
- Using a "zero-skew" timing check on a real chip: skew adds to both flop constraints.
- Choosing a pulse width only for speed: every ps of tpw is a ps added to the hold requirement.
- Counting on time borrowing across a loop whose total delay exceeds Tc − 2tpdq: borrowing accumulates every cycle until a setup fails (see Example 2).
- Leaving dynamic latches in a design that will be clock-stopped for test or low-power modes.
- Putting a gate (or a "harmless" inverter chain with glitches) between synchronizer flops.
- Gating clocks with a plain AND of clk and an enable that can change while clk is high, which produces runt pulses.

## 10.9 Industrial sequencing case comparison

High-performance processor implementations illustrate that latch and flop choices depend on microarchitecture, clocks, CAD effort, and circuit family. Compare timing intent and implementation constraints rather than transplanting product-specific schemes. Historically, very high-frequency custom designs moved from two-phase latches (skew tolerance, borrowing) toward pulsed latches and pulsed flip-flops as cycle times shrank to a few tens of gate delays, because overhead per cycle became the dominant cost. Synthesized ASICs mostly use flip-flops because timing tools and test methods are built around them. When you meet a published scheme, list: elements used, number of clock phases, overhead per cycle, hold strategy, how skew is budgeted, and how scan/test is inserted. Then judge whether those constraints hold in your design.

## Worked examples

### Example 1: comparing the three methods at Tc = 500 ps

Elements: tpcq = 50, tccq = 35, tsetup = 40, thold = 25 ps; latch tpdq = 55 ps; pulsed latch tpw = 80 ps; two-phase clocks with 50% duty and tnonoverlap = 0.

```text
                       zero skew                         tskew = 40 ps
Flip-flops
  max logic   500 - (40 + 50)            = 410 ps        500 - (40+50+40)      = 370 ps
  min logic   25 - 35                    = -10 -> none   25 - 35 + 40          = 30 ps
Two-phase latches
  max logic   500 - 2*55                 = 390 ps        unchanged             = 390 ps
  min logic   25 - 35 - 0                = -10 -> none   25 - 35 - 0 + 40      = 30 ps (each half)
  borrow      250 - (40 + 0)             = 210 ps        250 - (40 + 0 + 40)   = 170 ps
Pulsed latches (tpw = 80)
  max logic   500 - max(55, 50+40-80=10) = 445 ps        500 - max(55, 50)     = 445 ps
  min logic   25 - 35 + 80               = 70 ps         25 - 35 + 80 + 40     = 110 ps
  borrow      80 - 40                    = 40 ps         80 - (40 + 40)        = 0 ps
```

Reading the table: with skew, the flops lose 40 ps of logic time, while latches and pulsed latches lose nothing on max delay (skew only eats their borrowing). Pulsed latches give the most logic time but demand at least 110 ps of contamination delay on every path under skew, so many hold buffers. Latches at zero non-overlap also need 30 ps contamination under skew. A 50 ps non-overlap would remove that requirement (25 − 35 − 50 + 40 = −20), at the cost of 50 ps of borrowing.

### Example 2: tracing time borrowing through two-phase latches

Tc = 500 ps; φ1 latch L1 transparent 0–250 ps, φ2 latch L2 transparent 250–500 ps (repeating). tpcq = 50, tpdq = 55, tsetup = 40. Path: L1 → logic A → L2 → logic B → L1.

Case (a): A = 280 ps, B = 70 ps (total 350 ≤ Tc − 2tpdq = 390).

```text
L1 opens at 0, data already waiting -> Q at 0 + tpcq        = 50
arrives at L2: 50 + 280                                     = 330  (L2 opened at 250: borrows 80 ps;
                                                                    must be <= 500 - 40 = 460, OK)
L2 output: 330 + tpdq                                       = 385
arrives at L1: 385 + 70                                     = 455  (before L1 reopens at 500)
next cycle: L1 Q at 500 + 50 = 550, identical pattern every cycle -> steady state, works.
```

Case (b): A = 380 ps, B = 70 ps (total 450 > 390).

```text
cycle 0: L1 Q 50 -> L2 arrives 430 (OK, <= 460) -> Q 485 -> L1 arrives 555 (L1 open since 500)
cycle 1: L1 Q 555 + 55 = 610 -> L2 arrives 990 > 1000 - 40 = 960  -> SETUP FAILURE
```

The first cycle looked fine because borrowing hid the problem; the debt grows by 450 − 390 = 60 ps every cycle until a setup fails. A static timing tool must analyze loops of latches over the whole cycle, which is exactly the Tc − 2tpdq constraint.

### Example 3: synchronizer MTBF

A flop has τ = 20 ps, T0 = 20 ps and tpcq + tsetup = 80 ps. The receiving clock is 1 GHz (Tc = 1 ns) and the asynchronous input changes N = 10⁷ times per second.

```text
Two-flop synchronizer: tr = 1000 - 80 = 920 ps
  MTBF = Tc * exp(tr/tau) / (N * T0)
       = 1e-9 * exp(46) / (1e7 * 20e-12)
       = 1e-9 * 9.50e19 / 2e-4  = 4.7e14 s   (about 15 million years)

Same flop but 600 ps of logic before the second flop: tr = 320 ps
  MTBF = 1e-9 * exp(16) / 2e-4 = 1e-9 * 8.89e6 / 2e-4 = 44 s
```

The same hardware drops from millions of years to under a minute between failures, because tr went from 46τ to 16τ. To reach MTBF = 10⁹ s (about 30 years) here you need tr ≥ τ·ln(MTBF·N·T0/Tc) = 20 ps × ln(2×10¹⁴) ≈ 659 ps.

## Common mistakes and exam traps

- Writing the flip-flop hold check with Tc in it, or "fixing" hold by lowering frequency.
- Adding skew to the latch max-delay constraint. It belongs in the latch hold check and borrowing limit, not in Tc − 2tpdq.
- Forgetting the + tpw in the pulsed-latch hold check, or the − tpw in its setup term.
- Using tpcq where tccq belongs: max-delay uses propagation delays, min-delay uses contamination delays.
- Treating a dynamic latch as static: it loses state when the clock stops.
- Claiming a third synchronizer flop eliminates metastability; it only multiplies MTBF.
- Synchronizing a binary counter's bits separately instead of Gray-coding them.
- Forgetting that two-phase latch hold must be checked for *each* half-cycle block (tcd1 and tcd2), not their sum.

## Cheat sheet

```text
                 MAX DELAY (setup)                         MIN DELAY (hold)                 BORROW
Flops            tpd <= Tc - (tpcq + tsetup + tskew)       tcd >= thold - tccq + tskew      0
2-phase latches  tpd <= Tc - 2 tpdq                        tcd1,2 >= thold - tccq           Tc/2 - (tsetup
                                                                   - tnonoverlap + tskew      + tnonoverlap + tskew)
Pulsed latches   tpd <= Tc - max(tpdq,                     tcd >= thold - tccq + tpw        tpw - (tsetup + tskew)
                          tpcq + tsetup - tpw + tskew)               + tskew
Overhead: flop tpcq+tsetup > latches 2 tpdq > pulsed latch tpdq (wide pulse)
Metastability: P = (T0/Tc) e^(-t'/tau);  MTBF = Tc e^(tr/tau) / (N T0);  tr = Tc - tpcq - tsetup
Wave pipeline: Tc >= (tmax - tmin) + tsetup + thold (+ skew/jitter)
Static = feedback restores state; dynamic = floating charge, needs minimum clock rate
C2MOS: overlap-tolerant; TSPC: one clock, dynamic; SAFF: sense amp + SR latch
```

## Check yourself

**1. (Recall.)** With tCQ,min = 20 ps, tPath,min = 10 ps, tHold = 45 ps, what changes if you slow the clock?

**Solution.** Nothing for hold. The zero-skew flop hold check is tccq + tcd ≥ thold, i.e. 20 + 10 = 30 ≥ 45, which fails by 15 ps whatever Tc is. Slowing the clock only increases setup slack. Fix it by adding at least 15 ps of delay to the short path (or by using an element with a smaller hold time).

**2. (Flops with skew.)** tpcq = 60, tccq = 40, tsetup = 30, thold = 50, tskew = 25 ps. The longest path has tpd = 700 ps and the shortest tcd = 30 ps. Find the maximum clock frequency and check hold.

**Solution.** Tc ≥ tpd + tpcq + tsetup + tskew = 700 + 60 + 30 + 25 = 815 ps, so fmax = 1/815 ps ≈ 1.23 GHz. Hold requires tcd ≥ thold − tccq + tskew = 50 − 40 + 25 = 35 ps. Since 30 < 35 the short path fails by 5 ps; insert ≥ 5 ps of buffering on it (this does not touch the critical path).

**3. (Two-phase latches.)** Tc = 1000 ps, tpdq = 60, tsetup = 40, tccq = 45, thold = 30, tnonoverlap = 50, tskew = 20 ps. Find the logic time per cycle, the borrowing limit and the hold requirement.

**Solution.** Max logic per cycle = Tc − 2tpdq = 1000 − 120 = 880 ps (skew does not enter). Borrowing limit = Tc/2 − (tsetup + tnonoverlap + tskew) = 500 − 110 = 390 ps. Hold: tcd ≥ 30 − 45 − 50 + 20 = −45 ps, so every half-cycle block meets hold even with zero logic. The non-overlap paid for that hold immunity with 50 ps of borrowing.

**4. (Choosing a pulse width.)** A pulsed-latch design has tpdq = 50, tpcq = 45, tsetup = 35, tccq = 30, thold = 20 ps, zero skew, and its shortest path is tcd = 60 ps. What range of tpw gives minimum overhead without hold fixes, and how much borrowing does the widest choice give?

**Solution.** Overhead = max(tpdq, tpcq + tsetup − tpw) = max(50, 80 − tpw); it reaches its minimum of 50 ps when tpw ≥ 30 ps. Hold: 60 ≥ 20 − 30 + tpw ⇒ tpw ≤ 70 ps. So 30 ≤ tpw ≤ 70 ps. At tpw = 70 ps, borrowing = tpw − tsetup = 35 ps. In practice choose a little under 70 ps to leave margin for pulse-width variation.

**5. (Synchronizer depth.)** Same flop as Example 3 (τ = T0 = 20 ps, tpcq + tsetup = 80 ps, N = 10⁷/s) but the receiver runs at 2 GHz. Is a two-flop synchronizer adequate? What about three flops?

**Solution.** Tc = 500 ps, tr = 420 ps = 21τ. MTBF = 0.5×10⁻⁹ × e²¹ / (10⁷ × 20×10⁻¹²) = 0.5×10⁻⁹ × 1.32×10⁹ / 2×10⁻⁴ ≈ 3.3×10³ s, under an hour: unacceptable. A third flop gives tr ≈ 2 × 420 = 840 ps = 42τ: MTBF ≈ 0.5×10⁻⁹ × e⁴² / 2×10⁻⁴ ≈ 4.3×10¹² s ≈ 1.4×10⁵ years. Use three flops (or a flop with smaller τ).

**6. (Circuits.)** Why does a robust static latch put an inverter on both its input and its output, and why is a C²MOS flip-flop tolerant of clock overlap?

**Solution.** The input inverter means D drives a gate, not the transmission-gate diffusion, so noise on D cannot inject charge into the storage node, and the latch presents a known input load. The output inverter means the load and any noise on Q cannot disturb the storage node. C²MOS: during 1–1 overlap only the NMOS clock devices conduct, so every stage can only pull down; propagating a change through two inverting stages needs a pull-down then a pull-up, so data cannot race through master and slave together. The same argument with PMOS devices covers 0–0 overlap.

**7. (Wave pipelining.)** A multiplier array has tmax = 2.0 ns and tmin = 1.6 ns including launch. tsetup + thold = 0.1 ns and skew allowance 2 × 0.05 ns. What is the minimum wave-pipelined cycle, and about how many waves are in flight?

**Solution.** Tc ≥ (2.0 − 1.6) + 0.1 + 0.1 = 0.6 ns, versus about 2.1 ns as a conventional single-stage pipeline. With TL ≈ tmax + tsetup ≈ 2.05 ns, roughly TL/Tc ≈ 3.4, so 3–4 waves are in the array at once.

**8. (CDC design.)** A 4-bit write pointer crosses into a read clock domain to generate "FIFO empty". Why must it be Gray-coded first?

**Solution.** In binary, an increment such as 0111 → 1000 changes all four bits; synchronizers may resolve some bits old and some new, producing for example 1111, a pointer far from either true value, which could falsely declare the FIFO non-empty and read garbage. In Gray code exactly one bit changes per increment, so the sampled value is either the old or the new pointer. Both give a correct (at worst slightly pessimistic) empty flag.

## Paired lab

Setup versus hold slack. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/10-sequential.py)
- [Rust](../examples/rust/10-sequential.rs)
