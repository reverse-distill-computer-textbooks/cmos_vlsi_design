# 15. Testing, Debugging, and Verification

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Tell logic verification, manufacturing test and silicon debug apart, and say which tools each uses.
- Use the single stuck-at fault model: derive a test vector for a fault by **excite + propagate** (path sensitization), find a minimal test set for a small circuit, and compute fault coverage.
- Explain controllability and observability, and how scan design, ATPG, BIST and boundary scan improve them.
- Trace an LFSR sequence and a MISR signature by hand, and estimate aliasing probability.
- Compute scan test time and defect level, and describe IDDQ testing, the JTAG TAP, and silicon-debug methods.

## 15.1 Questions at three stages

Verification asks whether the design meets its specification; manufacturing test screens defective instances; silicon debug explains unexpected behavior on built parts. A clean result in one stage does not settle the others.

| Stage | Question | When | Typical tools |
|---|---|---|---|
| **Logic verification** | Is the design (RTL, netlist) correct? | Before tapeout | Simulation, assertions, formal, emulation |
| **Silicon debug** | Why does the first silicon misbehave? Design bug, timing, or electrical? | First parts back | Tester, shmoo plots, scan dumps, probing, FIB |
| **Manufacturing test** | Is *this* die free of manufacturing defects? | Every part shipped | ATE with scan/ATPG patterns, BIST, IDDQ, parametric tests |

A verification bug is in *every* chip. A manufacturing defect is in *some* chips. Verification needs to find every bug, while manufacturing test needs a short, cheap test that catches almost all defective parts.

**Cost of escapes.** A common rule of thumb ("rule of ten") says the cost of finding a fault rises about 10× at each later stage: die, packaged part, board, system, field. That is why chips are tested at **wafer sort** (probe test before dicing, so bad dies are not packaged) and again at **final test** after packaging. Some parts also get **burn-in**: operation at high temperature and voltage to make weak parts fail early ("infant mortality").

**Defect level (DPPM).** If the process yield is Y and the test catches a fraction FC (fault coverage) of faults, a standard estimate (Williams–Brown) of the fraction of *shipped* parts that are defective is

```text
DL = 1 − Y^(1 − FC)
```

Example: Y = 0.7 and FC = 95 % give DL = 1 − 0.7^0.05 = 1.77 % (17,700 defective parts per million). FC = 99 % gives 0.356 % (3,560 DPPM). FC = 99.9 % gives 357 DPPM. Reaching 100 DPPM at this yield needs FC ≈ 99.97 %. This is why test engineers chase the last fraction of a percent of coverage.

## 15.2 Test equipment and fixtures

Fixtures supply power, clock, and stimulus and record observations under reproducible conditions. Account for pin timing, voltage, loading, and calibration so the fixture does not mask the defect.

- **Automatic test equipment (ATE)**: a tester with hundreds to thousands of channels. Each pin can drive programmable levels at programmable times and compare outputs against expected values in a programmable **strobe** window. It has power supplies with current measurement (for IDDQ and IDD) and large vector memory. Testers are expensive, so **test time** per part directly costs money.
- **Probe card** (wafer sort) and **load board / socket** (packaged test) connect tester to die. Their parasitics and the tester's timing accuracy limit at-speed testing.
- **Test program**: the vectors, timing sets, levels and the pass/fail flow, including **binning** of parts by speed or power.
- **Shmoo plot**: pass/fail on a 2-D grid, typically supply voltage against clock period. It shows the operating window and its shape. A wall on the frequency axis suggests a speed path. Failure at *low* frequency suggests leakage or dynamic-node problems. Failure at high voltage suggests hold or race problems.
- **Bench equipment** for labs and debug: logic analyzers, pattern generators, oscilloscopes, and FPGA-based testers.

## 15.3 Logic verification

Use directed scenarios, constrained random, coverage, assertions, and formal checks as complementary evidence. Functional coverage measures exercised cases; it does not prove absence of incorrect behavior.

- **Testbench**: drives stimulus into the design under test (DUT) and checks outputs against a **golden reference model** (for example a C or Python model, or expected vectors), ideally *self-checking* so that a regression reports pass/fail automatically (Appendix A).
- **Directed tests**: hand-written cases for features and corner cases (overflow, empty/full, reset in mid-operation).
- **Constrained random**: random legal stimulus finds unexpected interactions that humans do not think of. It needs a reference model or **checkers** to judge correctness.
- **Coverage**: *code coverage* (lines, branches, toggles, FSM states and transitions exercised) and *functional coverage* (has each specified scenario happened?). Coverage shows what was *not* tested. 100 % coverage still does not prove correctness, because a covered line can compute the wrong answer while nobody checks.
- **Assertions**: properties written into the RTL (for example "grant is one-hot", "req is followed by ack within 4 cycles"). They catch a bug where it happens, not many cycles later at an output.
- **Formal verification**: **equivalence checking** proves that two representations (RTL vs netlist, pre- vs post-ECO) compute identical functions. **Model checking** proves that an assertion holds for *all* possible input sequences, or gives a counterexample trace. It is exhaustive, but limited to modest design sizes.
- **Emulation / FPGA prototyping**: runs millions of times faster than simulation, so real software (an OS boot) can run before tapeout.
- **Regression**: rerun the whole test suite on every change. Track the bug rate. A falling rate of new bugs is one sign that the design is ready for tapeout.
- **Timing** is verified separately by **static timing analysis**, not by functional simulation (Chapters 10 and 14).

## 15.4 Silicon diagnosis

Start with a reproducible signature and separate functional, timing, power, and board causes. Compare multiple units and operating points, preserving version and environmental context.

First-silicon problems fall into categories:

- **Logic bugs**: failure at every voltage and frequency, on every part.
- **Speed paths**: failure only above some frequency, getting worse at low voltage or high temperature.
- **Hold/race problems**: failure at *any* frequency. Sometimes worse at high voltage, or with skew.
- **Electrical problems**: noise, IR drop, coupling, leakage, charge sharing on dynamic nodes. These often depend on the data pattern or on low frequency.
- **Manufacturing defects** in some parts only.

Methods:

1. **Reproduce** with a minimal failing pattern. **Compare** several parts (one part or all?), voltages and temperatures. A shmoo plot is the first tool.
2. **Scan dump**: stop the clock at a chosen cycle, shift out every flip-flop through the scan chains, and compare with simulation to locate the first divergent state. **Clock stretching** (lengthening one chosen cycle) identifies which cycle's path is too slow.
3. **On-chip debug features**: trace buffers, performance counters, built-in logic analyzers, clock-control registers, and JTAG access to internal state.
4. **Physical probing**: laser voltage probing or time-resolved photon emission through the back of the die, e-beam probing, and thermal imaging to find hot spots or shorts.
5. **Focused ion beam (FIB) edits**: cut and deposit metal on a die to test a proposed fix before paying for new masks.
6. **Fixes**: metal-only ECO (cheap, a few masks, especially if spare cells were placed in advance), full respin, or a software or microcode workaround.

## 15.5 Manufacturing fault models

A stuck-at model fixes an internal net high or low. A detecting vector must excite a difference and propagate it to an observation. Transition and physical defects may require other models.

Real defects (opens, shorts, bridges, missing contacts) are too varied to enumerate. A **fault model** is an abstraction that is simple enough for ATPG and fault simulation, but correlates well with real defects.

### Single stuck-at model

Each net may be **stuck-at-0 (SA0)** or **stuck-at-1 (SA1)**. Only one fault is assumed at a time. A circuit with n nets has 2n single faults. The model is surprisingly effective: a test set with high stuck-at coverage also catches most real defects.

**Deriving a test (path sensitization).** To detect net x stuck-at-v, a vector must:

1. **Excite (activate)** the fault: drive x to the *opposite* value v̄ in the good circuit, so good and faulty circuits differ at x. Write that difference as **D** (good 1 / faulty 0) or **D̄** (good 0 / faulty 1).
2. **Propagate** the difference to an output: every gate on the path from x to an output must have its other inputs at **non-controlling** values (1 for AND/NAND, 0 for OR/NOR), so that the gate passes D or D̄ through.
3. **Justify**: find primary input values that set all of those required internal values consistently, without contradiction.

Faults that no vector can detect are **redundant** (untestable). They indicate logic that could be removed.

### Worked example 1: complete test set for Y = A·B + C

Nets: A, B, C, n1 = A·B, Y = n1 + C. There are 5 nets and 10 single stuck-at faults.

```text
Fault       Excite            Propagate                Detecting vectors (ABC)
A SA0       A=1               B=1 (AND), C=0 (OR)      110
A SA1       A=0               B=1, C=0                 010
B SA0       B=1               A=1, C=0                 110
B SA1       B=0               A=1, C=0                 100
n1 SA0      n1=1 (A=B=1)      C=0                      110
n1 SA1      n1=0              C=0                      000, 010, 100
C SA0       C=1               n1=0 (not A=B=1)         001, 011, 101
C SA1       C=0               n1=0                     000, 010, 100
Y SA0       Y=1               (is an output)           001, 011, 101, 110, 111
Y SA1       Y=0               (is an output)           000, 010, 100
```

Choose vectors to cover every row:

- 110 is the *only* vector for A SA0, B SA0 and n1 SA0. It also covers Y SA0.
- 010 is the only vector for A SA1. It also covers n1 SA1, C SA1 and Y SA1.
- 100 is the only vector for B SA1.
- C SA0 still needs one of 001, 011 or 101. Pick 001.

**Minimal test set: {110, 010, 100, 001}.** That is 4 vectors instead of 8 exhaustive ones, with 10/10 = 100 % stuck-at coverage. Exhaustive search (checked in Python) confirms that no 3-vector set works, and that exactly three 4-vector sets exist (differing only in the C SA0 vector).

Notice the **equivalent faults**: A SA0, B SA0 and n1 SA0 have identical tests, because any AND input SA0 forces the output to 0. **Fault collapsing** keeps one fault per equivalence class, which shrinks the fault list that ATPG must handle. For a k-input AND, its inputs' SA0 faults are equivalent to the output's SA0. For OR, inputs' SA1 are equivalent to output SA1. For NAND, inputs' SA0 are equivalent to output SA1.

### Other fault models

- **Stuck-open (CMOS-specific)**: a transistor that never conducts. In a NAND2 with the pMOS on input A open, the vector A=0, B=1 leaves the output *floating*: it holds its previous value, so the gate behaves sequentially. The test needs a **two-pattern sequence**: first initialise the output to 0 (A=B=1), then apply A=0, B=1 and expect 1. The faulty gate still shows 0.
- **Stuck-short / bridging faults**: two nets shorted together, or a transistor always on. Often there is a static path from VDD to GND, giving an intermediate voltage and **elevated quiescent current**. That makes IDDQ testing effective (15.6).
- **Delay faults**: the logic is correct but too slow. The **transition fault** model has slow-to-rise or slow-to-fall at a node. The **path delay** model covers excessive delay along a whole path. Both need two-pattern tests applied **at speed**: launch a transition, then capture one cycle later. They matter increasingly in nanometer processes.
- **Fault coverage** = detected faults / total faults (sometimes with untestable faults removed from the denominator, called **test coverage**). A **fault simulator** computes it by simulating each fault against the vector set. Production targets are often ≥ 95–99 % stuck-at plus high transition coverage.

## 15.6 Design for testability

Scan shifts internal state in and out to improve controllability and observability; ATPG chooses vectors for a fault model. Scan adds area and creates test clock/power constraints.

### Controllability and observability

- **Controllability** of a node: how easily the tester can set it to 0 or to 1 from the primary inputs.
- **Observability**: how easily a change at the node can be seen at a primary output.

Nodes deep inside sequential logic are poorly controllable and observable. Setting a counter's high bit might take 2^(n−1) clocks, and a state machine may need a long sequence to reach a state. Test-generation effort for sequential circuits explodes. DFT techniques add hardware to make internal nodes directly controllable and observable. Formal measures exist (for example SCOAP scores, companion material) to guide test-point insertion.

**Ad hoc DFT**: add test points (extra control inputs or observation outputs) at hard nodes. Partition large blocks with muxes so each can be tested alone. Avoid asynchronous logic, combinational feedback loops and redundant logic. Make every flip-flop initialisable by reset.

### Scan design

Replace each flip-flop with a **scan flip-flop**: a 2:1 multiplexer in front of D, selected by **scan enable (SE)**.

```text
            SE
             |
  D  ──────┤0 \
           │ MUX ├──── D_ff ──[FF]── Q ──→ to logic and to next flop's SI
  SI ──────┤1 /
```

- SE = 0: normal operation, D_ff = D.
- SE = 1: the flops form a **scan chain** shift register (SI ← previous flop's Q), with the chip's scan-in and scan-out pins at the ends.

With **full scan**, every flop is in a chain. The sequential test problem then becomes a combinational one: each flop output is effectively a primary input (controllable by shifting) and each flop input is effectively a primary output (observable by capturing and shifting out). Combinational ATPG can then reach high coverage.

**Test procedure for each pattern:**

1. SE = 1: **shift in** the pattern over L clock cycles (L = chain length). At the same time, shift *out* the previous pattern's captured response.
2. Apply the primary-input values. SE = 0: pulse **one capture clock**. The flops capture the combinational logic's response.
3. SE = 1: shift out the response, overlapped with the next pattern's shift-in, and compare with the expected values.

```text
Test cycles ≈ (P + 1)·L + P        (P patterns, chain length L; shift-out of each overlaps next shift-in)
```

Split the flops into **multiple parallel chains** to cut L (limited by the number of scan pins, or extended with on-chip compression). **Partial scan** puts only some flops in chains, to save area and delay at the cost of harder ATPG. Costs of scan: mux area (often 5–10 % overall), mux delay in the D path, extra routing and pins, and high switching power during shift, so shift is usually done at a lower clock rate. For at-speed delay tests, a **launch-off-capture** or **launch-off-shift** scheme applies two fast clocks.

### Worked example 2: scan test time

A block has 2,000 scan flops. ATPG produced 500 patterns. The scan clock is 50 MHz.

```text
One chain:   L = 2000 → cycles = 501 × 2000 + 500 = 1,002,500 → 1,002,500 / 50 MHz = 20.05 ms
Ten chains:  L = 200  → cycles = 501 × 200 + 500  = 100,700   → 2.01 ms
```

Ten chains cut tester time by about 10×. At a few cents per tester-second per part, over millions of parts, that is real money.

### Automatic test pattern generation (ATPG)

ATPG finds a vector for each fault in the (collapsed) list automatically, using the excite/propagate/justify idea of 15.5:

- **D-algorithm**: propagates D/D̄ forward through a D-frontier and justifies required values backward, backtracking on conflicts.
- **PODEM**: searches only over primary-input (and scan-flop) assignments, simulating forward. This needs less backtracking.
- **Typical flow**: first apply a batch of random patterns, which cheaply detect the easy faults. Fault-simulate them, then target each remaining fault deterministically. After each new vector, fault-simulate to drop every other fault it also detects. Finally **compact** the pattern set. Faults that are proved untestable are reported as redundant.

### Built-in self-test (BIST)

BIST puts the pattern generator and response checker **on chip**, so the chip tests itself at full speed with little tester support. That is useful for memories, for in-field self-test, and for blocks with few pins.

**Linear-feedback shift register (LFSR)** as a pseudo-random pattern generator: a shift register whose input is the XOR of selected taps. With a **primitive** feedback polynomial, an n-bit LFSR cycles through all 2^n − 1 nonzero states before repeating. The all-zero state locks up, so the seed must be nonzero.

### Worked example 3: 3-bit LFSR sequence

State Q0 Q1 Q2. Each clock: Q0 ← Q1 ⊕ Q2, Q1 ← Q0, Q2 ← Q1 (taps at stages 2 and 3, a primitive degree-3 feedback). Seed 111.

```text
clk  Q0 Q1 Q2    next Q0 = Q1⊕Q2
 0    1  1  1        1⊕1 = 0
 1    0  1  1        1⊕1 = 0
 2    0  0  1        0⊕1 = 1
 3    1  0  0        0⊕0 = 0
 4    0  1  0        1⊕0 = 1
 5    1  0  1        0⊕1 = 1
 6    1  1  0        1⊕0 = 1
 7    1  1  1   ← back to the seed: period 7 = 2³ − 1, every nonzero state visited once
```

(Verified by Python simulation.) A poor tap choice gives a shorter cycle. For example, a 4-bit register with Q0 ← Q1 ⊕ Q3 has period 6 instead of 15 (see P6).

**Multiple-input signature register (MISR)** for response compaction: an LFSR in which each stage also XORs in one bit of the circuit's output every clock. After all patterns, the n-bit **signature** is compared with the expected signature from simulation. Any error changes the signature unless it happens to **alias**. For a long random-like error stream, the aliasing probability is about 2^(−n), so a 32-bit MISR aliases with probability around 2.3 × 10⁻¹⁰.

### Worked example 4: 3-bit MISR signature

Update rule, with output bits I0 I1 I2 each clock: Q0 ← Q1 ⊕ Q2 ⊕ I0, Q1 ← Q0 ⊕ I1, Q2 ← Q1 ⊕ I2. Seed 000. The good circuit produces outputs 101, 011, 110, 010.

```text
clk  input   Q0 = Q1⊕Q2⊕I0   Q1 = Q0⊕I1   Q2 = Q1⊕I2    state
 0                                                     000
 1   101     0⊕0⊕1 = 1        0⊕0 = 0      0⊕1 = 1      101
 2   011     0⊕1⊕0 = 1        1⊕1 = 0      0⊕1 = 1      101
 3   110     0⊕1⊕1 = 0        1⊕1 = 0      0⊕0 = 0      000
 4   010     0⊕0⊕0 = 0        0⊕1 = 1      0⊕0 = 0      010   ← good signature
```

Now let a defect flip one output bit at clock 2 (011 → 001):

```text
 2   001     0⊕1⊕0 = 1        1⊕0 = 1      0⊕1 = 1      111
 3   110     1⊕1⊕1 = 1        1⊕1 = 0      1⊕0 = 1      101
 4   010     0⊕1⊕0 = 1        1⊕1 = 0      0⊕0 = 0      100   ← differs from 010: detected
```

Enumerating every one of the 4,095 nonzero error patterns over these four 3-bit outputs shows that 511 of them alias. 511/4095 ≈ 0.125 = 2⁻³, as predicted.

**BILBO** (built-in logic block observer): a register that can be configured as a normal register, a scan chain, an LFSR pattern generator or a MISR. That lets the logic between registers be self-tested.

**Memory BIST**: memories use deterministic **march tests** rather than random patterns, because these target cell, address-decoder and coupling faults. Example (companion material): March C−, {⇕(w0); ⇑(r0, w1); ⇑(r1, w0); ⇓(r0, w1); ⇓(r1, w0); ⇕(r0)}, which takes 10N operations for N words. Here ⇑ means ascending addresses and ⇓ descending. Redundant rows and columns can then be swapped in to repair failing cells.

### IDDQ testing

In a defect-free static CMOS circuit, a quiescent (non-switching) state draws only leakage current. Bridging faults, gate-oxide shorts and stuck-on transistors create a VDD-to-GND path, so the quiescent supply current (**IDDQ**) rises by orders of magnitude. IDDQ testing applies a few vectors, waits for switching to settle, and measures the current. A handful of vectors catches many defects that have no logical effect (yet), so it is also a reliability screen. **Limitation**: in deep-submicron processes, normal subthreshold and gate leakage per chip is large and varies widely from part to part. A defect's extra microamps are then hard to separate from milliamps of normal leakage. Delta-IDDQ (comparing vectors) and testing at low temperature help. Designs must also avoid intentional static current (pull-ups, analog bias) or switch it off in IDDQ mode.

## 15.7 Boundary test

Boundary scan places controllable and observable cells near I/O to test board connectivity using a serial access path. It is not the same as complete internal functional validation.

**IEEE 1149.1 (JTAG)** standardises a test port so that boards full of chips can be tested for opens and shorts in the solder joints and traces, without bed-of-nails probing.

- **Test access port (TAP)** pins: **TCK** (test clock), **TMS** (test mode select), **TDI** (data in), **TDO** (data out), and optionally **TRST** (asynchronous reset). Chips on a board are daisy-chained TDO → TDI, with TCK and TMS shared.
- **TAP controller**: a 16-state FSM driven by TMS at each TCK rising edge. It has a data-register column (Select-DR-Scan, Capture-DR, Shift-DR, Exit1-DR, Pause-DR, Exit2-DR, Update-DR) and a matching instruction-register column, plus Test-Logic-Reset and Run-Test/Idle. Holding **TMS = 1 for five TCK cycles** reaches Test-Logic-Reset from any state. From Run-Test/Idle, the TMS sequence 1, 0, 0 enters Shift-DR, and 1, 1, 0, 0 enters Shift-IR.
- **Instruction register (IR)** selects which data register sits between TDI and TDO.
- **Data registers**: the **boundary scan register** (one cell per I/O pin, able to capture the pin value or drive it), the **bypass register** (1 bit, to shorten the chain through chips not being tested), optionally **IDCODE** (a 32-bit manufacturer and part ID), and user-defined registers (often used for internal scan access, debug and configuration).
- **Instructions**: **BYPASS** (all 1s in the IR), **SAMPLE/PRELOAD** (snapshot the pins during normal operation, or load values to drive later), **EXTEST** (drive outputs from the boundary register, capture inputs: tests board interconnect), optionally **INTEST** (apply values to the core from the boundary cells), **IDCODE**.
- **Board interconnect test**: load EXTEST patterns into chip 1's output cells, update to drive the board nets, capture in chip 2's input cells, shift out and compare. A net that reads a constant value suggests an open or a short to a rail. Two nets that always read the same value suggest a short between them. Counting-sequence patterns give each net a unique code so that shorts are diagnosed with about log₂(N) patterns.

The JTAG port is also widely used for chip debug (15.4) and for programming FPGAs and flash.

## 15.8 Small-lab testing

Have a known-good fixture, power-on sequence, quick sanity patterns, and recorded expected outputs before a lab session. Use staged checks to isolate board setup from design behavior.

In a university or small-company lab, chips (often multi-project-wafer prototypes in small quantities) are tested on a bench without ATE. Typical setup: a test board with a socket, adjustable supplies with current meters, a clock source, and an FPGA board or a microcontroller as a low-cost tester that applies vectors and compares responses. Logic analyzers and scopes are used for observation.

A good order of work:

1. **Visual and continuity checks.**
2. **Power-up with current limiting.** An abnormal supply current is the first sign of a short or latchup.
3. **Simplest functions first**: the scan chain shifts and returns the right bits, JTAG IDCODE reads back, and a ring oscillator (a built-in process monitor) runs.
4. **Functional vectors at low speed**, then a shmoo of voltage and frequency.

Design the chip for this lab from the start. Bring out scan and debug pins, add observable test structures, and avoid relying on fast I/O you cannot measure. Prepare simulated expected outputs before the chips arrive, so the results can be judged immediately.

## 15.9 Pitfalls

A vector that toggles a node is not sufficient unless its fault effect reaches an observation. High modeled fault coverage does not imply every real-world defect is detected.

- **Excite without propagate.** Setting a node to the opposite value is only half a test. Every side input along the path must be non-controlling.
- **Forgetting reconvergent fanout.** A fault effect that splits and recombines can cancel itself. Check the whole path, not just one gate.
- **Treating 100 % code coverage as proof** of correctness, or stuck-at coverage as proof that every defect is caught (delay, bridging and stuck-open faults need their own tests).
- **All-zero LFSR seed.** An XOR-feedback LFSR stuck at 0 stays at 0 forever.
- **Ignoring scan-shift power.** Every flop toggling during shift can draw more power than functional mode, causing IR drop and false failures (Chapter 13).
- **X sources in BIST.** An unknown value (uninitialised memory, floating bus) that reaches a MISR corrupts the signature, so X-sources must be blocked.
- **Using IDDQ thresholds from old processes** on a leaky modern chip.
- **Confusing JTAG boundary scan with internal scan.** Boundary scan tests the pins and the board. Internal scan chains test the core logic. They may share the TAP.

## Summary / cheat sheet

```text
Stages:      verification (design bugs) · manufacturing test (defects) · silicon debug
Stuck-at:    2 faults/net; test = excite (opposite value) + propagate (non-controlling side inputs) + justify
             D = good1/faulty0;  AND/NAND non-controlling 1;  OR/NOR non-controlling 0
Coverage:    FC = detected/total;  defect level DL = 1 − Y^(1−FC)
Stuck-open:  two-pattern test (initialise, then switch);  delay faults: at-speed launch/capture
Scan FF:     mux(SE ? SI : D) → D-FF;  cycles ≈ (P+1)·L + P
LFSR:        primitive taps → period 2^n − 1; seed ≠ 0
MISR:        LFSR + XOR of outputs; aliasing ≈ 2^−n
IDDQ:        quiescent current screen for shorts; weakened by high leakage
JTAG:        TCK TMS TDI TDO (TRST); 16-state TAP; TMS=1 ×5 → reset
             BYPASS, SAMPLE/PRELOAD, EXTEST, (INTEST), IDCODE
```

## Practice problems

**P1 (recall).** In a NAND, how can you observe an input stuck low?

**Solution.** Drive both inputs high and check that the output is low. If either input is stuck low, the gate sees a 0 and the output stays high. A=B=1 is the only vector that both excites the fault (the input must be 1 in the good circuit) and propagates it (the other input must be non-controlling, 1).

**P2 (lab circuit).** n = NAND(A, B), Y = n·C. Which vector detects n stuck-at-1? Why does A=B=1, C=0 not detect it?

**Solution.** Excite: n must be 0 in the good circuit, so A = B = 1. Propagate through the AND: C = 1 (non-controlling). Only ABC = 111 works. The good output is 0·1 = 0 and the faulty output is 1·1 = 1. With C = 0, the AND output is 0 in both circuits: the fault is excited but **masked**, as the paired lab shows.

**P3 (test set).** For Y = (A + B)·C, list the faults on A, B, C, n1 = A + B and Y, and find a minimal test set.

**Solution.** A SA0: A=1, B=0 (OR non-controlling), C=1 → 101. A SA1: A=0, B=0, C=1 → 001. B SA0: 011. B SA1: 001. n1 SA0: n1=1, C=1 → 011, 101, 111. n1 SA1: 001. C SA0: C=1, n1=1 → 011, 101, 111. C SA1: C=0, n1=1 → 010, 100, 110. Y SA0: any Y=1. Y SA1: any Y=0. The forced vectors are 101 (A SA0), 011 (B SA0) and 001 (A SA1, B SA1, n1 SA1). C SA1 needs one of 010, 100, 110. Minimal set {101, 011, 001, 110}: 4 vectors, 100 % coverage. (This is the dual of worked example 1.)

**P4 (defect level).** A process yields 80 %. What fault coverage is needed for at most 500 DPPM?

**Solution.** 1 − 0.8^(1−FC) ≤ 5 × 10⁻⁴ ⇒ (1 − FC)·ln 0.8 ≥ ln(1 − 5 × 10⁻⁴) ⇒ (1 − FC) ≤ (−5.001 × 10⁻⁴)/(−0.2231) = 2.24 × 10⁻³ ⇒ FC ≥ 99.78 %.

**P5 (scan).** A design has 12,000 flops and 16 scan-in/scan-out pin pairs, with 800 patterns at a 25 MHz shift clock. Estimate the test time. What dominates?

**Solution.** Balanced chains: L = 12000/16 = 750. Cycles ≈ 801 × 750 + 800 = 601,550. Time = 601,550/25 MHz ≈ 24.1 ms. Shifting dominates (the 800 capture cycles are negligible), which is why more chains or on-chip compression pay off.

**P6 (LFSR).** A 4-bit LFSR updates Q0 ← Q2 ⊕ Q3, Q1 ← Q0, Q2 ← Q1, Q3 ← Q2, seeded with 1000. List the states until it repeats. Then repeat with Q0 ← Q1 ⊕ Q3. Which is maximal-length?

**Solution.** First rule: 1000, 0100, 0010, 1001, 1100, 0110, 1011, 0101, 1010, 1101, 1110, 1111, 0111, 0011, 0001, then back to 1000. Period 15 = 2⁴ − 1, so it is maximal-length. Second rule: 1000, 0100, 1010, 0101, 0010, 0001, then back to 1000. Period 6, not maximal (the feedback polynomial is not primitive). This short cycle would leave most patterns unused in BIST. (Both verified by simulation.)

**P7 (stuck-open).** In a CMOS NOR2 (Y = NOT(A + B)), the nMOS driven by A is stuck open. Give a two-pattern test and explain why a single vector cannot work.

**Solution.** The A nMOS is the only pull-down path when A=1, B=0. In the faulty gate that vector leaves Y floating at its previous value. Test: first apply A=B=0 (Y=1 in both circuits, which initialises Y high), then A=1, B=0. The good gate gives 0. The faulty gate floats and keeps 1. A single vector cannot work because the faulty output depends on the previous state. The fault turns the gate into a dynamic memory element. If the vector before it had driven Y to 0, the fault would be hidden.

**P8 (JTAG).** You must check that pin 7 of chip U1 connects to pin 3 of chip U2 on a board. Which instruction do you load, and what is the procedure? What does SAMPLE/PRELOAD give you that EXTEST does not?

**Solution.** Load **EXTEST** into both chips (any others in the chain get BYPASS). Shift a pattern so that U1's boundary cell for pin 7 drives 1, then Update-DR so the pin drives the net. Capture-DR in U2 latches pin 3, then shift out and check for 1. Repeat with 0 to catch a stuck-at-1 or a short to VDD. SAMPLE/PRELOAD captures pin values *during normal functional operation* without disturbing the chip, which is useful for debug. It also preloads safe values into the boundary register before EXTEST takes control of the pins.

## Paired lab

Stuck-at fault detection and masking. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/15-testing.py)
- [Rust](../examples/rust/15-testing.rs)

See also the [HDL appendix and scan-register RTL exercise](appendix-a-hdl.md).
