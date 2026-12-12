# 1. Introduction

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Use the switch model of nMOS and pMOS transistors, including which logic level each passes strongly and which it degrades.
- Build any single-stage static CMOS gate (inverter, NAND, NOR, AOI/OAI compound gates) from a Boolean expression, and check it with a truth table.
- Explain pass transistors, transmission gates, tristate buffers, multiplexers, latches and flip-flops at transistor level, and count their transistors.
- Read and draw stick diagrams, order gate inputs with an Euler path so diffusion is shared, and convert λ-based dimensions to real area.
- Describe the design hierarchy (behavioural, structural, physical) and the steps from architecture to tested, packaged chip, using a small multicycle MIPS-style processor as the running example.

## 1.1 How integration changed design

Discrete systems made assembly and interconnection expensive. Integrated fabrication made transistor count cheap relative to package pins, board wiring, and verification. That is why digital architecture and fabrication must be studied together, even when most transistors come from a library.

Key milestones you should be able to place in order:

| Period | Event | Why it matters |
| --- | --- | --- |
| 1947 | Point-contact transistor at Bell Labs | Solid-state switch replaces the vacuum tube |
| 1958–59 | Integrated circuit (Kilby; Noyce's planar process) | Many devices and their wires made in one sequence of steps |
| 1963 | CMOS logic proposed | Complementary pair draws almost no static current |
| 1970s | nMOS microprocessors and memories | MOS density beats bipolar logic |
| 1980s on | CMOS becomes dominant | nMOS and bipolar static power become intolerable as transistor counts grow |

**Moore's law** is an observation (1965, revised in 1975) that the number of transistors that can be economically placed on a chip doubles roughly every two years. It has been driven mainly by shrinking the minimum feature size by about 0.7× per process generation, which halves the area per transistor (0.7² ≈ 0.5). Smaller transistors were also faster and used less energy per switching event, so for decades scaling improved cost, speed and power together. (Chapter 7 treats scaling rules; Chapter 3 treats manufacturing.)

**Why CMOS won:** a static CMOS gate in steady state has no conducting path from supply to ground, so static power is ideally zero; its outputs swing fully from 0 to VDD; and it is *ratioless* (logically correct for any transistor sizes), which makes it robust.

## 1.2 Road map from switches to systems

A transistor model supports gate reasoning, gate models support paths, and timing/power models support architecture. Work at the lowest level needed to answer a question; a switch model is fine for Boolean topology but not noise margin.

The book climbs this ladder: device physics (Ch 2) and manufacturing (Ch 3); delay, power, wires and robustness (Ch 4–7); simulation (Ch 8); combinational and sequential circuit design (Ch 9–10); datapath, memory and special subsystems (Ch 11–13); methodology and test (Ch 14–15). Chapter 1 previews all of it at the switch level.

## 1.3 MOS transistor as a controlled path

Gate potential changes channel conduction. NMOS transmits a strong zero; PMOS transmits a strong one. Their complementary strengths explain both static CMOS and the use of parallel devices in transmission gates.

**Structure.** A MOSFET has four terminals: gate (g), source (s), drain (d) and body (b). The gate is a conductor (polysilicon or metal) separated from the silicon by a thin insulating oxide. An **nMOS** transistor has heavily doped n-type (n+) source and drain regions in a p-type body; a **pMOS** transistor has p+ source/drain in an n-type body (an n-well). The device is physically symmetric: for nMOS the *source* is whichever of the two terminals is at the lower voltage; for pMOS it is the higher one. nMOS bodies are tied to GND and pMOS bodies to VDD so that the source/drain-to-body diodes stay reverse-biased.

**Switch model** (logic 1 = VDD, logic 0 = GND):

| Device | Gate = 0 | Gate = 1 | Passes 0 | Passes 1 |
| --- | --- | --- | --- | --- |
| nMOS | OFF (open) | ON (closed) | strong (0 V) | degraded (VDD − Vtn) |
| pMOS | ON | OFF | degraded (\|Vtp\|) | strong (VDD) |

*Why degraded?* An nMOS conducts only while its gate-to-source voltage exceeds its threshold Vt. If the gate is at VDD and the device tries to pull its other terminal up, that terminal becomes the source; once it reaches VDD − Vt the gate-source voltage equals Vt and the transistor turns off. Pulling down, the source stays at 0 V, VGS = VDD throughout, and the output reaches 0 V. The pMOS case is the mirror image. Chapter 2 adds the body effect, which makes the drop larger than the nominal Vt.

## 1.4 CMOS networks and logic

For NAND2, two series NMOS devices pull down only at A=B=1; parallel PMOS devices pull up otherwise. Construct a dual by exchanging series and parallel. A transmission gate is not regenerative, whereas an inverter restores logic levels. Latches retain state using feedback.

### General structure of a static CMOS gate

A **pull-down network** (PDN) of nMOS transistors connects the output Y to GND; a **pull-up network** (PUN) of pMOS transistors connects Y to VDD. The four possible output states:

| PUN | PDN | Y |
| --- | --- | --- |
| OFF | OFF | Z (floating, high impedance) |
| OFF | ON | 0 |
| ON | OFF | 1 |
| ON | ON | X (contention: a supply-to-ground path, illegal in static CMOS) |

In **static CMOS** exactly one network conducts for every input combination, so Y is always 0 or 1. This requires the PUN to be the **conduction complement** (dual) of the PDN.

**Series/parallel rules.**

- nMOS in series conduct when *all* gates are 1 (AND); in parallel when *any* gate is 1 (OR).
- pMOS in series conduct when *all* gates are 0; in parallel when *any* gate is 0.

So if the PDN conducts when F = 1, then Y = F̅. By De Morgan, the dual network (series ↔ parallel) built from pMOS conducts exactly when F = 0.

**Inverter:** one pMOS from VDD to Y, one nMOS from Y to GND, both gates on A; Y = A̅. **NAND2:** nMOS in series, pMOS in parallel; Y = (A·B)̅. **NOR2:** nMOS in parallel, pMOS in series; Y = (A + B)̅. A k-input NAND or NOR uses 2k transistors.

**Single-stage static CMOS gates are always inverting** (negative-unate): a rising input can only turn nMOS on and pMOS off, so it can only pull the output down. Non-inverting functions (AND, OR, buffers) need two stages, e.g. AND2 = NAND2 + inverter (6 transistors).

### Constructing a gate from a Boolean expression

1. Write the function as Y = F̅, where F is built from AND and OR of uncomplemented inputs.
2. PDN: each AND becomes nMOS in series, each OR becomes nMOS in parallel (recursively).
3. PUN: take the dual (swap series and parallel) using pMOS with the same inputs.
4. If F needs complemented literals, add input inverters (or rearrange with De Morgan).
5. Check with a truth table that exactly one network conducts for every input.

**Compound gates** implement an AND-OR-INVERT (AOI) or OR-AND-INVERT (OAI) expression in one stage. Names list group sizes: AOI21 is Y = (A·B + C)̅; AOI22 is Y = (A·B + C·D)̅; OAI21 is Y = ((A + B)·C)̅; OAI22 is Y = ((A + B)·(C + D))̅. Each uses 2 transistors per input (AOI22: 8). One compound gate is usually smaller and faster than the equivalent NAND/NOR network, but very tall series stacks (more than about four) become slow (Ch 4, Ch 9).

### Pass transistors and transmission gates

A single nMOS or pMOS used as a switch in the signal path is a **pass transistor**; it passes one level badly. A **transmission gate** (TG) is an nMOS and a pMOS in parallel with complementary controls (EN on the nMOS gate, EN̅ on the pMOS gate). When EN = 1 both are on and the TG passes 0 and 1 strongly in either direction; when EN = 0 both are off. A TG is **not restoring**: its output is only as good as its input and its resistance adds delay, so long chains of TGs need buffering.

### Tristates

A tristate buffer drives Y = A when EN = 1 and leaves Y floating (Z) when EN = 0. It lets several drivers share a bus, with at most one enabled at a time.

- A TG alone is a non-restoring tristate.
- A **tristate inverter** stacks four transistors: from VDD, pMOS(A) then pMOS(EN̅) to Y; from Y, nMOS(EN) then nMOS(A) to GND. When EN = 0 both middle devices are off and Y floats; when EN = 1 it is an inverter. It restores the level and isolates the input from the bus.

### Multiplexers

A 2:1 mux computes Y = S̅·D0 + S·D1. Implementations (all counts include the inverter that makes S̅):

| Implementation | Transistors | Restoring? | Output |
| --- | --- | --- | --- |
| Two TGs (S̅ enables D0, S enables D1) | 4 + 2 = 6 | No | Y |
| Two tristate inverters sharing the output | 8 + 2 = 10 | Yes | Y̅ |
| AOI22 on (D0, S̅, D1, S) | 8 + 2 = 10 | Yes | Y̅ |
| Three NAND2 gates | 12 + 2 = 14 | Yes | Y |

Larger muxes are trees of 2:1 muxes or k TG branches driven by decoded one-hot selects.

### Latches and flip-flops

- A **D latch** is *level-sensitive*. A positive latch is **transparent** while CLK = 1 (Q follows D) and **opaque** while CLK = 0 (Q holds the last value).
- A simple latch is a TG controlled by CLK followed by an inverter, plus a **feedback** path: a second inverter and a clocked TG or tristate inverter enabled when CLK = 0. The two-inverter loop is *bistable* and holds the state statically; without it the value sits on a capacitance and leaks away (a dynamic latch).
- A **D flip-flop** is *edge-triggered*: it samples D at the rising clock edge. Build it as a **master–slave** pair: a negative latch (transparent when CLK = 0) followed by a positive latch (transparent when CLK = 1). While CLK = 0 the master follows D and the slave holds; at the rising edge the master closes, capturing D, and the slave opens, passing that value to Q. Q changes only just after rising edges.
- Pitfalls: if CLK and CLK̅ overlap (both partly high because of inverter delay), both latches can be briefly transparent and data can race through; this is avoided with careful clocking or two non-overlapping clock phases. Data must be stable for a **setup time** before and a **hold time** after the sampling edge (Ch 10).

## 1.5 Translating a circuit to layout

MOS geometry involves wells, active regions, gates, contacts, and metal. A stick diagram describes adjacency/topology rather than finalized dimensions; use it to plan diffusion sharing, then verify against real design rules.

**Inverter cross-section.** A p-type substrate holds the nMOS (n+ diffusions); an n-well holds the pMOS (p+ diffusions). A polysilicon gate crosses each active region on thin gate oxide; thick field oxide (today shallow trench isolation) separates devices. Every well needs a **well tap** (n+ contact to VDD) and the substrate needs **substrate taps** (p+ contact to GND); they set the body voltages and help prevent latch-up (Ch 7). A transistor exists wherever poly crosses diffusion.

**Masks.** A minimal process needs masks for n-well, polysilicon, n+ diffusion, p+ diffusion, contacts and metal; real processes use many more (Ch 3).

**λ-based design rules.** Dimensions are expressed in λ, half the minimum drawn feature size, so the minimum gate length is 2λ. A 180 nm process has λ = 90 nm. A representative simplified rule set for hand layout (always check a real process's rule deck):

- Metal and diffusion: minimum width 4λ, spacing 4λ.
- Polysilicon: width 2λ; poly must extend 2λ beyond active where it forms a gate and stay 1λ away from active where no transistor is wanted.
- Contacts: 2λ × 2λ, surrounded by 1λ of the layers above and below.
- Polysilicon and contacts: 3λ spacing from other polysilicon or contacts.
- n-well: surrounds pMOS by 6λ and stays 6λ away from nMOS.

With 4λ wires and 4λ spaces, one **wiring track** has an 8λ pitch, which gives a quick way to estimate cell sizes by counting tracks.

**Standard-cell gate layout.** VDD rail along the top, GND rail along the bottom, pMOS row in the n-well near VDD, nMOS row near GND, and each input as a vertical poly line crossing both rows (so the nMOS and pMOS for one input share a gate). Adjacent transistors **share** source/drain diffusion, which saves area and capacitance. Diffusion is unbroken only if the inputs can be ordered so that one path traverses every transistor of the PDN graph and the *same order* traverses every transistor of the PUN graph: a common **Euler path**.

**Stick diagrams** draw each layer as a line (diffusion, poly, metal; contacts as crosses) to show topology and ordering without dimensions. Draw one before laying out to choose input order and contact positions.

## 1.6 Partitioning across abstraction levels

Behavior says what, structure says how components connect, and physical design says where. Establish interfaces before optimizing components. A clean RTL hierarchy helps debugging even if synthesis does not preserve it physically.

**Abstraction levels:** architecture → microarchitecture → logic → circuit → physical layout. Each level hides detail from the one above.

**Three design domains** (often drawn as the Gajski–Kuhn Y-chart): behavioural (what it does: algorithms, RTL), structural (what it is built from: blocks, gates, transistors and their connections), physical (where it is: floorplans, cells, polygons).

**Structured design principles:**

- **Hierarchy**: divide into modules, submodules and cells until each piece is understandable.
- **Regularity**: reuse a few identical blocks (bit slices, memory cells, standard cells).
- **Modularity**: well-defined interfaces and behaviour so blocks can be designed and verified independently.
- **Locality**: keep connections short and hide internal details; register module outputs so timing stays local.

## 1.7 A multicycle core as a worked architecture

A simple MIPS-style core can reuse the ALU for address generation and arithmetic in separate cycles. Reuse saves duplication but adds muxes and control states. Start with explicit cycle tables covering fetch, decode, execute, memory, and writeback.

The running example is a small subset of the MIPS instruction set (R-type arithmetic/logic such as add, sub, and, or, slt; addi; a load and a store; beq; j), implemented as a **multicycle** processor:

- **Datapath**: program counter (PC), one memory shared by instructions and data, instruction register (IR), register file, one ALU, and non-architectural registers that hold values between cycles (memory data, register operands, ALU result). Muxes choose the ALU inputs (PC or a register; a register, the PC increment, a sign-extended immediate or a branch offset) and the register-file write data (ALU result or memory data).
- **Controller**: a finite-state machine. Typical states: Fetch (read the instruction, PC ← PC + 4 using the ALU); Decode (read registers; the otherwise idle ALU precomputes the branch target); then per-instruction states: memory address, memory read, write-back of loaded data, memory write; R-type execute and ALU write-back; branch compare; jump.

The book's example deliberately uses a narrow datapath, so fetching one 32-bit instruction can take several cycles; the principle is the same. The trade-off: reusing one ALU and one memory saves hardware and lets the clock period be set by one short step rather than a whole instruction, at the cost of more muxes, more state registers and several cycles per instruction (CPI > 1).

## 1.8 Logic implementation

Specify signal widths, reset values, memory handshakes, and state transitions. RTL syntax expresses hardware concurrency; a software-looking loop may generate simultaneous logic, not repeated clock cycles.

Start from the **top-level interface** (clock, reset, memory address, write data, read data, write enable), then draw a **block diagram** that separates the *datapath* (regular, bit-sliced, often hand-placed) from the *controller* (irregular logic synthesised from an FSM description). Describe blocks in a hardware description language (SystemVerilog or VHDL, Appendix A). A parameterised 2:1 multiplexer:

```systemverilog
module mux2 #(parameter WIDTH = 8)
  (input  logic [WIDTH-1:0] d0, d1,
   input  logic             s,
   output logic [WIDTH-1:0] y);
  assign y = s ? d1 : d0;   // continuous assignment: combinational hardware
endmodule
```

## 1.9 Circuit choices

A Boolean gate, a library cell, and a transistor network need not have one-to-one correspondence. Use cells appropriate to physical constraints, then check loading and edge rates rather than ranking implementations by gate count.

The mux table in Section 1.4 is the standard illustration: the TG mux has the fewest transistors but does not restore levels and is slow through long chains; the AOI22 mux is compact and restoring but inverting; the NAND version is largest. The right choice depends on the load, the needed output polarity, and whether a restoring stage follows. Transistor widths set drive strength: a common convention makes pMOS about twice as wide as nMOS to compensate for lower hole mobility, and widens series transistors so a gate drives like a unit inverter (Ch 2 RC model, Ch 4).

## 1.10 Physical realization

Floorplan memories/macros first, provision power, place cells, distribute clocks, and route signals. Early estimates are iterative because placement and routing change path parasitics.

- **Floorplan**: block shapes, positions and pins; memories and the datapath first because they are large and regular.
- **Slice plan** for a datapath: one row per bit, each functional unit occupying the same pitch in every bit (**pitch matching**), so buses run straight across.
- **Standard cells**: fixed-height cells placed in rows with shared power rails and routed automatically, versus **custom** layout for dense, critical blocks.
- **Area estimation**: count transistors or tracks, multiply by an area per transistor or by the 8λ pitch, then add routing overhead; refine as the design matures.
- **Power and clock**: a grid of VDD/GND wires; a clock network designed for low skew (Ch 13).

## 1.11 Establishing correctness

Simulate expected behavior, use assertions to check temporal contracts, compare netlists against intent, and run physical and timing checks. Each answers a different question; none alone makes a chip correct.

| Check | Question it answers |
| --- | --- |
| Functional simulation with a testbench | Does the RTL do what the specification says for these tests? |
| Equivalence checking | Is the synthesised or hand netlist logically the same as the RTL? |
| Design-rule check (DRC) | Is every layout shape manufacturable under the rules? |
| Layout-versus-schematic (LVS) | Does the layout's extracted connectivity match the schematic? |
| Static timing analysis | Are setup and hold constraints met at every corner? |
| Power, IR drop, electromigration, signal integrity | Will it work electrically and reliably? |

## 1.12 From fabricated die to usable device

Package design exposes I/O and power while removing heat. Test screening identifies manufactured failures; simulation checks design intent, not the condition of a particular die.

Flow: the final layout (GDS) is **taped out**; masks are made; wafers are processed; each wafer is **probed** to find bad dies; the wafer is diced; good dies are **packaged** (wire-bonded or flip-chip) and tested again at speed and temperature. Manufacturing **test** applies vectors chosen to detect fabrication faults (e.g. stuck-at faults) with high fault coverage; it is different from design verification. **Yield** is the fraction of good dies (Ch 3, Ch 15).

## Worked examples

### Example 1: a compound gate from an expression

Build Y = (A·(B + C))̅ in static CMOS.

1. F = A·(B + C). PDN: nMOS A in series with the parallel pair nMOS B ∥ nMOS C, between Y and GND.
2. PUN (dual): pMOS A in parallel with the series pair pMOS B — pMOS C, between VDD and Y.
3. Count: 3 nMOS + 3 pMOS = 6 transistors.
4. Check every input row (PDN on ⇔ A = 1 and (B = 1 or C = 1); PUN on ⇔ A = 0 or (B = 0 and C = 0)):

| A B C | PDN | PUN | Y |
| --- | --- | --- | --- |
| 0 x x | off | on (via A) | 1 |
| 1 0 0 | off | on (via B–C series) | 1 |
| 1 0 1 | on (A, C) | off | 0 |
| 1 1 0 | on (A, B) | off | 0 |
| 1 1 1 | on | off | 0 |

Exactly one network conducts in each row, so the gate is valid static CMOS. The same check is easy to automate:

```python
import itertools
for A, B, C in itertools.product([0, 1], repeat=3):
    pdn = A and (B or C)                       # nMOS on when input = 1
    pun = (not A) or ((not B) and (not C))     # pMOS on when input = 0
    assert bool(pdn) != bool(pun)              # never Z, never X
    assert (0 if pdn else 1) == int(not (A and (B or C)))
print("Y = not(A(B+C)) verified")
```

Output: `Y = not(A(B+C)) verified`.

### Example 2: a non-inverting function

Implement Y = A·B + C. It is non-inverting, so it cannot be one static CMOS stage. Use an AOI21 to make (A·B + C)̅ (6 transistors) followed by an inverter (2): 8 transistors in two stages. Alternative: Y = ((A·B)̅ · C̅)̅ = NAND2(NAND2(A, B), C̅) needs two NAND2s and an inverter on C: 4 + 4 + 2 = 10 transistors. The AOI21 + INV is smaller.

### Example 3: input order for shared diffusion (AOI21)

Y = (A·B + C)̅. PDN graph: A from Y to internal node n1, B from n1 to GND, C from Y to GND. PUN graph: A and B in parallel from VDD to internal node p1, C from p1 to Y.

Try the order A, B, C. PDN: Y →A→ n1 →B→ GND →C→ Y uses each edge once. PUN: p1 →A→ VDD →B→ p1 →C→ Y uses each edge once. Both graphs have an Euler path with the same order, so the layout uses three vertical poly lines A, B, C crossing one unbroken n-diffusion strip and one unbroken p-diffusion strip. (Orders B,A,C; C,A,B and C,B,A also work; A,C,B fails for the PUN, see P8.)

### Example 4: multicycle CPI

A multicycle core takes: load 5 cycles, store 4, R-type 4, branch 3, jump 3. Program mix: 25% loads, 10% stores, 45% R-type, 15% branches, 5% jumps.

CPI = 0.25·5 + 0.10·4 + 0.45·4 + 0.15·3 + 0.05·3 = 1.25 + 0.40 + 1.80 + 0.45 + 0.15 = 4.05.

At 500 MHz (2 ns cycle), average time per instruction = 4.05 × 2 ns = 8.1 ns.

## Common mistakes and exam traps

- Putting pMOS in the pull-down or nMOS in the pull-up: the device passes only a degraded level there (\|Vtp\| or VDD − Vt).
- Forgetting that a single static CMOS stage is inverting; AND, OR and buffers need two stages.
- Building the PUN as a copy of the PDN instead of its dual; always check a row where the PDN is off.
- Calling a transmission gate "restoring": only gates with a supply connection (inverters, NANDs, tristate inverters) restore levels.
- Confusing a latch (level-sensitive, transparent for half a cycle) with a flip-flop (edge-triggered).
- Counting a mux without the inverter needed for S̅.
- Treating λ as the gate length: the minimum gate length is 2λ.
- Thinking DRC-clean means correct: DRC checks geometry, LVS checks connectivity, simulation checks function, STA checks timing.

## Summary sheet

```text
nMOS: ON when g=1, strong 0, weak 1 (VDD-Vt)    pMOS: ON when g=0, strong 1, weak 0 (|Vtp|)
Series nMOS = AND, parallel nMOS = OR; pMOS network = dual (swap series/parallel)
Static CMOS: Y = NOT F; PDN conducts when F=1; PUN = dual; exactly one network on
k-input NAND/NOR: 2k transistors; AOI/OAI: 2 per input; one stage is always inverting
TG: nMOS || pMOS driven by EN, ENbar; passes both levels; not restoring
Tristate inverter: 4-transistor stack; Y floats when EN=0
2:1 mux: TG 6T (non-restoring); tristate-inverter or AOI22 10T (inverting); NAND 14T
Latch: transparent while CLK active; flip-flop = negative latch (master) + positive latch (slave)
lambda = half minimum feature; gate length 2*lambda; wiring track pitch ~8*lambda
Euler path: one input order traversing both PDN and PUN graphs -> unbroken diffusion
Domains: behavioural / structural / physical; principles: hierarchy, regularity, modularity, locality
Checks: simulation, equivalence, DRC, LVS, STA, power/reliability; test != verification
```

## Practice problems

**P1.** An nMOS with Vt = 0.3 V has its gate at VDD = 1.0 V and one terminal driven to 1.0 V. Ignoring the body effect, what voltage does the other node reach? What if a pMOS (\|Vtp\| = 0.3 V, gate at 0 V) passes 0 V?

**Solution.** The nMOS turns off when VGS = Vt, so the output stops at VDD − Vt = 1.0 − 0.3 = 0.7 V (a degraded 1). The pMOS passing 0 stops when its VSG = \|Vtp\|, so the output falls only to 0.3 V (a degraded 0).

**P2.** Design the OAI22 gate Y = ((A + B)·(C + D))̅. Give the PDN, PUN and transistor count.

**Solution.** F = (A + B)·(C + D). PDN: (nMOS A ∥ nMOS B) in series with (nMOS C ∥ nMOS D). PUN (dual): (pMOS A series pMOS B) in parallel with (pMOS C series pMOS D). 4 + 4 = 8 transistors. Check A = B = 0, C = D = 1: the PDN's first parallel pair is off, so the PDN is off; the PUN branch A–B is on, so Y = 1; and F = 0·1 = 0 ⇒ Y = 1. Correct.

**P3.** Build an inverting 3-input majority gate Y = (AB + AC + BC)̅ in one stage. How many transistors?

**Solution.** Factor F = A(B + C) + BC. PDN: [nMOS A in series with (B ∥ C)] in parallel with [B in series with C]. PUN (dual): [pMOS A in parallel with (B series C)] in series with [B ∥ C]. Five transistors in each network, 10 in total (the unfactored AB + AC + BC would need 12). Check A = 1, B = C = 0: F = 0; PDN branch 1 needs B or C and branch 2 needs B and C, so the PDN is off; in the PUN the first group conducts through the B–C series pair and the second through B ∥ C, so Y = 1. Correct.

**P4.** Explain why a two-input AND cannot be built as a single static CMOS stage.

**Solution.** In a static CMOS stage, raising an input can only turn nMOS devices on and pMOS devices off, so it can only move the output toward 0. AND requires the output to rise when an input rises, so it needs a second inverting stage: NAND2 followed by an inverter.

**P5.** Count the transistors of a 4:1 multiplexer built from transmission gates with one-hot selects S0–S3, when only the true selects are available. What does it lack?

**Solution.** Each of the four branches is one TG (2 transistors) controlled by Si and S̅i: 8 transistors, plus 4 inverters (8 transistors) to make the complements, 16 in total. It is non-restoring, so its output should drive an inverter or buffer; four TGs on one node also add diffusion capacitance.

**P6.** A positive-edge-triggered flip-flop starts with Q = 0. D = 0 until t = 3 ns, then D = 1. The clock (50% duty, period 4 ns) rises at 2, 6, 10 ns. Give Q at 1, 5 and 7 ns (ignore delays). What would a positive latch show at 5 ns?

**Solution.** At the 2 ns edge D = 0, so Q = 0 from 2 to 6 ns: Q = 0 at 1 ns and at 5 ns. At the 6 ns edge D = 1, so Q = 1 at 7 ns. A positive latch is transparent while CLK = 1 (2–4 ns); D rises at 3 ns and passes straight through, and when CLK falls at 4 ns the latch holds 1. So the latch shows Q = 1 at 5 ns, unlike the flip-flop.

**P7.** A cell measures 40λ × 32λ in a 130 nm process. What is its area in µm²?

**Solution.** λ = 130/2 = 65 nm = 0.065 µm. Dimensions: 40 × 0.065 = 2.60 µm and 32 × 0.065 = 2.08 µm. Area = 2.60 × 2.08 = 5.408 µm² ≈ 5.4 µm².

**P8.** For Y = (A·B + C)̅, is the input order A, C, B a valid common Euler path?

**Solution.** PDN: n1 →A→ Y →C→ GND →B→ n1 works. PUN: A and B both join VDD and p1; C joins p1 and Y. To take C right after A, A must be traversed VDD → p1, then C goes p1 → Y; now B (between VDD and p1) does not touch Y, so the walk cannot continue. No PUN walk exists, so A, C, B is not a common Euler path and the p-diffusion would have to break.

## Check yourself

Why are pull-up and pull-down networks dual? For valid stable inputs they should select opposite conductors, making output restoration possible without a persistent supply-to-ground path.

## Paired lab

CMOS NAND complementary network. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/01-introduction.py)
- [Rust](../examples/rust/01-introduction.rs)
