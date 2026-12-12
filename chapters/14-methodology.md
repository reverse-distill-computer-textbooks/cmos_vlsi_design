# 14. Design Methodology and Tools

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- State and apply the four principles of structured design (hierarchy, regularity, modularity, locality), and place a design activity on the Gajski–Kuhn Y-chart.
- Compare implementation options (microprocessor/DSP software, FPGA, gate array / structured ASIC, standard-cell ASIC, full custom) on NRE, unit cost, performance, power and time to market.
- Describe the steps of a behavioral/RTL-synthesis, place-and-route and custom design flow, and the CAD tool and check used at each step.
- Compute dies per wafer, yield, cost per good die and total unit cost, and find the break-even volume between two implementation choices.
- Read and write the key sections of a data sheet, telling guaranteed limits from typical values.

## 14.1 Why a methodology matters

Repeatable development tracks specifications, constraints, source, outputs, and checks. Automating a stale constraint or incorrect model only makes the error reproducible.

Transistor counts have grown exponentially for decades, while the number of transistors one engineer can design and verify per year has grown more slowly. The difference is often called the **design productivity gap**. The industry closes it in three ways:

1. **Abstraction**: work in RTL rather than in transistors.
2. **Reuse**: standard cells, memory compilers, IP blocks.
3. **Automation**: synthesis, place-and-route, static timing, formal checks.

A methodology fixes the order of work and the checks between steps, so that a team of tens or hundreds produces a correct chip on schedule. Its typical elements are:

- A written **specification** (functional, interfaces, performance, power, area, cost) and a **verification plan** derived from it.
- **Revision control** for RTL, constraints, scripts and libraries. **Regression** suites run automatically on every change.
- **Design reviews** at milestones (architecture, RTL freeze, floorplan, tapeout) and **sign-off checklists**: timing, power, DRC/LVS, ERC, electromigration, test coverage.
- Planning for **risk**: a mask respin costs months and mask money, so methodology puts its effort into finding bugs before tapeout (Chapter 15).

## 14.2 Structured design

Regularity, modularity, locality, and hierarchy bound the problem. Interfaces need protocol, width, clock, reset, and timing contracts, not just port names.

The four principles come from software engineering and from Mead–Conway era VLSI design.

- **Hierarchy**: divide a system into modules, and those into submodules, until each piece is simple enough to understand completely. Example: a processor → datapath → ALU → adder → full-adder cell → transistors. Each level is designed and verified against the interface of the level above.
- **Regularity**: make the pieces as alike as possible, so that you design a few cells and reuse them many times. Standard cells all share one height and power-rail positions. Memory arrays, datapath bit-slices and register files are extremely regular. Regularity cuts design effort, makes layout dense and predictable, and simplifies verification. One measure is the **regularity factor** = total instances / unique cells designed. A 1,000,000-instance chip built from a 2,000-cell set has a factor of 500.
- **Modularity**: modules have well-defined interfaces and behaviour, so they can be designed by different people, swapped, reused and verified separately. A good interface states the function, the signal widths, the clocking and reset, the timing (setup/clock-to-out budgets, Chapter 10) and the protocol (valid/ready handshakes, for example).
- **Locality**: keep information and interactions local. Physically, put communicating blocks next to each other to keep wires short (Chapter 6). In timing, register the outputs of modules so that critical paths do not cross module boundaries ("time-local" design). Locality is what lets a module's timing be closed independently.

### The Gajski–Kuhn Y-chart

The Y-chart has three **domains** as three axes that meet at a centre point. Concentric circles mark the **levels of abstraction**: the outer circles are more abstract, and the circles nearer the centre are more detailed.

```text
            Behavioral                     Structural
   (what it does)  \                    /  (what it's made of)
   algorithms        \                /    processors, memories
   register transfers  \            /      ALUs, registers, muxes
   Boolean equations     \        /        gates, flip-flops
   transfer functions      \    /          transistors
                             \/
                             |
                             |   polygons / mask geometry
                             |   cells, standard-cell rows
                             |   macros, floorplan blocks
                             |   chip, board
                         Physical
                     (where it is)
```

| Level | Behavioral | Structural | Physical |
|---|---|---|---|
| System | Specification, algorithms | CPUs, memories, buses | Chip / board floorplan |
| Register-transfer | RTL (HDL) | Registers, ALUs, muxes | Macro / block placement |
| Logic | Boolean equations | Gates, flip-flops | Standard-cell placement |
| Circuit | Transistor equations (I–V) | Transistor netlist | Cell layout (polygons) |

Design tasks are arrows on the chart. **Synthesis** moves behavioral → structural at the same level or one level down: RTL → gate netlist. **Place and route** moves structural → physical: netlist → layout. **Extraction** and **verification** move back the other way (layout → netlist → behaviour) to check that each step was correct. **Refinement** moves inward to more detail. A design flow is a path around the chart from the outer behavioral circle to the inner physical circle.

## 14.3 Choosing a design method

Full custom optimizes where value justifies high design effort. Standard cells speed implementation and verification at some PPA cost; programmable fabrics trade further area/speed for field changes.

| Option | NRE | Unit cost | Perf. / power / area | Time to market | Changeable after build |
|---|---|---|---|---|---|
| Microprocessor / DSP + software | Lowest | Low–medium | Worst for the task (general purpose) | Fastest | Yes (software) |
| FPGA / PLD | Low (no masks) | High | Roughly an order of magnitude worse area and power, a few × slower than ASIC | Fast | Yes (reprogram) |
| Gate array / structured ASIC | Medium (only metal masks custom) | Medium | Moderate | Medium | No |
| Standard-cell ASIC (cell-based) | High (full mask set + tools) | Low | Good | Slow (about a year) | No |
| Full custom | Highest (manual circuits and layout) | Lowest per unit area | Best | Slowest | No |

- **Programmable logic**: PLDs/PALs implement sum-of-products. **FPGAs** have lookup tables (LUTs, usually 4–6 inputs) with flip-flops in configurable logic blocks, programmable routing, block RAMs, DSP multipliers and I/O. They are configured from SRAM (volatile, loaded at power-up), flash, or antifuse (one-time). Use them for low volume, prototyping and evolving standards.
- **Gate arrays / sea of gates / structured ASIC**: pre-fabricated transistor or cell arrays. Only the top metal and via masks are customised, which cuts mask cost and turnaround.
- **Cell-based (standard-cell) design**: a library of characterised gates (fixed height, varying width) is placed in rows and routed automatically. Hard **macros** (SRAMs from memory compilers, PLLs, I/O, analog) are dropped in. This is the mainstream ASIC method.
- **Full custom**: hand-designed transistor sizing and layout. It is justified for very-high-volume parts, for the most critical blocks of high-performance processors (datapaths, register files, caches), and for analog/RF. It is often mixed with cells: custom datapaths plus synthesized control.
- **Platform-based / SoC design**: assemble a system on chip from processor cores, buses and IP blocks, then add custom accelerators.

The choice is an economic one (14.5) constrained by technical needs. If an FPGA cannot meet the power or speed requirement, its lower NRE is irrelevant.

## 14.4 Implementation flows

Track specification→RTL→synthesis→placement/route→extraction→signoff. Iterate timing, power, and physical checks with controlled tool versions and constraints.

### Front end: specification to netlist

1. **Architecture and modelling**: a C/C++/SystemC or MATLAB model for performance exploration. It doubles as the "golden" reference for verification.
2. **Behavioral (high-level) synthesis**, optional: turns an untimed algorithm (C-like) into RTL. It schedules operations onto clock cycles, allocates functional units and registers, and binds operations to units. It is useful for DSP-type datapaths and less common for control-heavy logic.
3. **RTL design** in SystemVerilog or VHDL (Appendix A), verified by simulation, assertions and formal methods (Chapter 15).
4. **Logic (RTL) synthesis**:
   - **Translate**: turn HDL into generic logic and registers. This step infers flip-flops, latches, muxes and adders.
   - **Optimize**: Boolean minimisation, sharing, retiming.
   - **Technology mapping**: choose cells from the target library to meet **constraints** (clock period, input/output delays, maximum transition and fanout, area, power).

   The output is a gate-level **netlist**. Synthesis quality depends on good constraints (an SDC file) and on coding style. **Equivalence checking** formally proves the netlist matches the RTL.
5. **DFT insertion**: replace flops with scan flops, stitch chains, add BIST and JTAG (Chapter 15).

### Back end: netlist to layout (place and route)

1. **Floorplanning**: die size and aspect ratio, macro and I/O placement, power grid planning (Chapter 13), placement of hierarchy blocks with locality in mind.
2. **Placement**: put standard cells in rows to minimise wirelength and timing slack violations. Includes legalisation and optimisation (gate sizing, buffering).
3. **Clock tree synthesis (CTS)**: build a buffered clock network to meet skew and latency targets (Chapter 13). After CTS, hold violations become visible and are fixed.
4. **Routing**: global routing (assign channels/regions) then detailed routing (exact tracks and vias), obeying design rules and fixing crosstalk.
5. **Extraction**: compute the parasitic R and C of the real wires (SPEF).
6. **Sign-off**:
   - **Static timing analysis (STA)** at all process/voltage/temperature corners and modes.
   - Power and IR-drop/EM analysis.
   - Signal integrity.
   - **DRC** (design rule check: layout obeys the foundry rules).
   - **LVS** (layout versus schematic: the extracted netlist matches the intended netlist).
   - ERC, antenna checks.
   - Equivalence check of the final netlist.
7. **ECOs** (engineering change orders): small late fixes to the netlist or layout without rerunning the whole flow.
8. **Tapeout**: GDSII/OASIS mask data goes to the foundry.

**Timing closure** is the loop: if STA shows negative slack, go back to synthesis (restructure), placement (move cells), or the RTL (pipeline). The later the loop, the cheaper the fix but the smaller its possible effect. The earlier the loop, the bigger the possible effect, but it costs more iterations.

### Custom flow

Draw a schematic, then simulate it with SPICE (Chapter 8) and size transistors (logical effort, Chapter 4). Draw the layout by hand (or with a layout generator), then run DRC, extract, run LVS, and do post-layout SPICE simulation. Finally **characterise** the cell or block (timing, power and noise models in the library format, Liberty) so that the automated flow and STA can use it. Standard-cell libraries themselves are made by this flow.

### CAD tools (summary)

| Task | Tool type | Checks it |
|---|---|---|
| Functional verification | HDL simulator, emulator / FPGA prototype, formal model checker | Behaviour vs specification |
| Synthesis | Logic synthesis, HLS | Equivalence checker (RTL ↔ gates) |
| Physical design | Floorplanner, placer, CTS, router | DRC, LVS |
| Parasitics | Extractor | — |
| Timing | Static timing analyzer | Setup/hold at every corner |
| Circuits | SPICE / fast-SPICE | Delay, noise, power of cells and custom blocks |
| Power | Power estimation, IR/EM analysis | Budgets, droop, wire lifetime |
| Test | Scan insertion, ATPG, fault simulator | Fault coverage |

## 14.5 Economics

Separate engineering/mask cost from recurring die, package, and test cost. Volume determines amortization; yield and respin risk can dominate simplistic unit-cost estimates.

### Cost structure

```text
Total cost = NRE + V × (recurring cost per unit)
Cost per unit = NRE / V + recurring cost
```

- **Non-recurring engineering (NRE)**: engineer salaries (often the largest part), CAD tool licences, IP licences, prototype fabrication, **mask set** cost (rising steeply with each process node), test development, and the risk of a respin (a second mask set and months of delay).
- **Recurring (per-unit) cost**: die, package, test (tester time is expensive), and the yield losses at each step. Final unit cost = (die + package + test) / final test yield.
- **Time to market**: in a market window, a late product loses revenue. Being months late can cost more than the whole NRE. This is the hidden advantage of FPGAs and of reuse.

### Dies per wafer

A wafer of diameter d (area π(d/2)²) holds square-ish dies of area A. Partial dies at the round edge are lost. A standard estimate is

```text
dies per wafer ≈ π (d/2)² / A  −  π d / √(2A)
                  └ gross area ┘   └ edge loss ┘
```

The second term counts the dies along the circumference: the perimeter π·d divided by roughly the die diagonal √(2A).

### Yield

Random defects (particles) with density D (defects per unit area) land on the wafer. If they are independent (a Poisson process), the expected number of defects on a die is λ = D·A, and the probability that a die has none is

```text
Y = e^(−D·A)                         (Poisson model)
```

Real defects cluster, so a die that has one defect often has several. That leaves more dies clean than Poisson predicts, which matters for big dies. Common refinements, all of which approach the Poisson value for small D·A, are:

```text
Y = ((1 − e^(−DA)) / (DA))²          (Murphy)
Y = (1 + DA/α)^(−α)                  (negative binomial; α = clustering parameter, α→∞ gives Poisson)
```

Additional yield losses come from parametric failures (too slow or too leaky) and from systematic (design-related) defects.

### Cost per good die

```text
cost per good die = wafer cost / (dies per wafer × yield)
```

Because yield falls exponentially with A while dies per wafer falls roughly as 1/A, **die cost grows faster than linearly with area**. That is a strong economic reason to keep dies small.

### Worked example 1: die cost

300 mm wafer costing $5,000; die area A = 100 mm²; defect density D = 0.2 /cm² = 0.002 /mm². Package $3, test $2, final test yield 95 %.

```text
gross   = π × 150² / 100  = 706.9
edge    = π × 300 / √200  = 66.6
dies/wafer ≈ 706.9 − 66.6 = 640.2  → 640
Y (Poisson) = e^(−0.002 × 100) = e^(−0.2) = 0.819     (Murphy gives 0.821, negative binomial α=2 gives 0.826)
good dies = 640 × 0.819 = 524
cost/good die = 5000 / 524 = $9.54
unit cost = (9.54 + 3 + 2) / 0.95 = $15.31
```

Doubling the die area to 200 mm² gives dies/wafer ≈ 306, Y = e^(−0.4) = 0.670, cost/die = 5000/(306 × 0.670) = $24.38. That is 2.55× the cost for 2× the area.

### Worked example 2: FPGA versus ASIC break-even

An FPGA solution costs $50 per unit with negligible NRE. An ASIC needs NRE = $2,000,000 and costs $8 per unit (die, package and test). Find the break-even volume and the per-unit cost at several volumes.

```text
Break-even:  50·V = 2,000,000 + 8·V   ⇒   V = 2,000,000 / (50 − 8) = 47,619 units

Volume      FPGA total     ASIC total     ASIC per unit
10,000      $0.50 M        $2.08 M        $208
47,619      $2.38 M        $2.38 M        $50   (break-even)
100,000     $5.00 M        $2.80 M        $28
1,000,000   $50.0 M        $10.0 M        $10
```

Below about 48,000 units, choose the FPGA. Above it the ASIC wins, but only if its extra development time (often 6–12 months) does not lose more revenue than it saves. A respin would add another mask set and push the break-even higher. General rule: for two options with (NRE₁, u₁) and (NRE₂, u₂), with NRE₂ > NRE₁ and u₂ < u₁, the break-even volume is

```text
V* = (NRE₂ − NRE₁) / (u₁ − u₂)
```

## 14.6 Interfaces in documentation

A data sheet or IP spec should state electrical limits, timing definitions, reset/mode behavior, and tested conditions. Include versioning and distinguish typical numbers from guaranteed bounds.

A **data sheet** is the contract between the chip designer and the board designer or customer. Typical sections:

1. **Summary / features**: function, key performance, process, package options.
2. **Pinout and pin descriptions**: name, number, direction, type (I/O standard), function, reset state.
3. **Functional description**: block diagram, registers and their bit fields, modes, reset and power-up behaviour, programming model.
4. **Absolute maximum ratings**: stresses beyond which damage may occur, such as supply voltage, input voltage, storage temperature and ESD rating. They are *not* operating conditions.
5. **Recommended operating conditions**: the range of VDD, temperature (commercial 0–70 °C, industrial −40–85 °C, and so on) and input levels in which the other specifications hold.
6. **DC characteristics**: VIH, VIL, VOH, VOL (at stated IOH, IOL), input leakage, supply current IDD (active and standby), pin capacitance.
7. **AC (switching) characteristics**: maximum clock frequency, setup and hold times, clock-to-output delays, pulse widths, rise/fall times, with timing diagrams that define where each is measured (usually at 50 % of swing) and under what load.
8. **Package information**: dimensions and thermal resistances θJA and θJC (Chapter 13).

**Min / typ / max**: *min* and *max* values are **guaranteed** across the operating conditions, by test or by design/characterisation. *Typical* values are what a nominal part shows at nominal conditions, and are **not guaranteed**. Design a board only to the min/max limits. A note says which limits are 100 % production tested and which are "guaranteed by design/characterisation". Data sheets carry a revision history. "Advance" or "preliminary" status means the numbers may still change.

## 14.7 Physical design styles

Cell-based rows favor automation, arrays and datapaths exploit regularity, and custom macros optimize special constraints. Plan placement and pin geometry for hierarchical assembly.

- **Standard-cell rows**: cells share a fixed height with VDD and GND rails on top and bottom, so they abut and form continuous rails. Alternate rows are flipped so neighbours share a rail. Routing runs over the cells on the metal layers. The utilisation (fraction of row area filled with cells) is typically 60–85 %, to leave room for routing and buffering.
- **Datapath (bit-sliced) layout**: data flows horizontally through one cell per bit, and control signals run vertically across all bits (or the other way round). Pitch-matching every cell to the bit pitch gives dense, regular layout with short wires. This is regularity and locality applied directly.
- **Arrays**: memories, register files, PLAs and ROMs tile one cell in two dimensions, with peripheral circuits (decoders, sense amps) pitch-matched to rows and columns (Chapter 12).
- **Custom macros**: hand-crafted layout for critical analog, I/O, or high-speed blocks.
- **Hierarchical assembly**: the top level places blocks as **hard macros**, or as soft blocks placed and routed separately. Each block has fixed boundary pins whose positions are planned at the top level so that the wires between blocks stay short. The power grid is planned to connect cleanly across block boundaries. Feedthroughs or routing channels carry signals that pass over a block.
- **Wiring planning**: assign preferred directions per layer (alternating horizontal and vertical), reserve the thick top metals for power, clock and long global wires, and insert repeaters for long wires (Chapter 6).

## 14.8 Pitfalls

Treated as independent, teams can optimize interfaces into impossible system-level timing or power budgets. Require checked handoffs and explicit assumptions at each abstraction boundary.

- **Ignoring time to market** in a break-even calculation. A cheaper unit cost that ships a year late can lose money.
- **Using gross dies instead of good dies.** Always divide by yield. Remember that yield depends on area exponentially.
- **Treating typical data-sheet values as guaranteed.**
- **Over-constraining or under-constraining synthesis.** A missing false-path or multicycle constraint makes the tool waste area on paths that do not matter. A missing I/O delay hides real violations.
- **Trusting a flow without its checks.** Every transformation step (synthesis, P&R, ECO) needs an independent check (equivalence, LVS, STA), because tools have bugs and scripts have stale settings.
- **Hierarchy that ignores locality.** A neat logical hierarchy whose modules talk constantly across the chip creates long, slow, power-hungry wires.
- **Choosing full custom for prestige.** Custom pays only when volume × per-unit savings, or a performance requirement that cells cannot meet, outweighs the extra NRE and schedule risk.

## Summary / cheat sheet

```text
Structured design:  hierarchy · regularity · modularity · locality
Y-chart domains:    behavioral (function) · structural (components) · physical (geometry)
   levels:          system → RTL → logic → circuit (outer → inner)
   synthesis = behavioral→structural;  P&R = structural→physical;  extraction/LVS = back
Flow:   spec → RTL → (verify) → synthesis (+equiv) → DFT → floorplan → place → CTS
        → route → extract → STA/power/DRC/LVS → tapeout
Costs:  total = NRE + V·u ;  break-even V* = ΔNRE / Δu
Dies:   N ≈ π(d/2)²/A − πd/√(2A)
Yield:  Poisson Y = e^(−DA);  Murphy ((1−e^(−DA))/DA)²;  neg. binomial (1+DA/α)^(−α)
Die $:  wafer $ / (N·Y);   unit $ = (die + package + test)/final-test yield
Data sheet: abs max ≠ operating;  min/max guaranteed, typ not guaranteed
```

## Practice problems

**P1 (recall).** When is an expensive custom design justified?

**Solution.** When lifetime volume, achievable PPA (performance, power, area) or value, and risk justify its greater up-front cost. In numbers: when (unit savings) × (volume) exceeds the extra NRE plus the cost of the longer schedule, or when a hard performance or power requirement cannot be met any other way. P6 works through a quantitative case.

**P2 (Y-chart).** Classify each item by domain and level: (a) a gate-level netlist; (b) a C model of an FFT; (c) a placed standard-cell row; (d) Boolean equations for a decoder; (e) an SRAM macro's GDS layout. Which arrow does logic synthesis follow?

**Solution.** (a) Structural, logic level. (b) Behavioral, algorithm/system level. (c) Physical, logic (cell) level. (d) Behavioral, logic level. (e) Physical, circuit level (polygons). Logic synthesis goes from behavioral RTL to a structural gate netlist: across from the behavioral axis to the structural axis, and inward one level.

**P3 (lab check).** Option 1 has NRE $1,000 and unit cost $4. Option 2 has NRE $6,000 and unit cost $2. Find the break-even volume and say which option to pick at 1,000 and at 5,000 units.

**Solution.** V* = (6000 − 1000)/(4 − 2) = 2,500 units. At 1,000: option 1 costs $5,000 and option 2 costs $8,000, so pick option 1. At 5,000: option 1 costs $21,000 and option 2 costs $16,000, so pick option 2. This matches the paired lab.

**P4 (dies and yield).** A 200 mm wafer costs $2,000. The die is 50 mm² and D = 0.5 defects/cm². Find dies per wafer, Poisson yield and cost per good die.

**Solution.** Gross = π × 100²/50 = 628.3. Edge = π × 200/√100 = 62.8. N ≈ 565. D = 0.005 /mm², so DA = 0.25 and Y = e^(−0.25) = 0.779. Good dies = 565 × 0.779 = 440. Cost = 2000/440 = $4.55 per good die.

**P5 (three options).** FPGA: NRE $0, $40/unit. Structured ASIC: NRE $400k, $15/unit. Standard-cell ASIC: NRE $3M, $5/unit. Give the volume ranges where each is cheapest.

**Solution.** FPGA vs structured ASIC: 400k/(40 − 15) = 16,000. Structured vs standard-cell: (3M − 0.4M)/(15 − 5) = 260,000. (FPGA vs standard-cell directly: 3M/35 ≈ 85,700, but the structured ASIC already beats both there.) So: FPGA below 16k units, structured ASIC from 16k to 260k, standard cell above 260k. Check at 100k: FPGA $4.0M, structured $1.9M, standard-cell $3.5M ✓.

**P6 (custom vs cells).** Full custom shrinks a die from 100 mm² (cells) to 70 mm² on the wafer of worked example 1 ($5,000, 300 mm, D = 0.002 /mm²), but adds $20M of NRE. Find the break-even volume.

**Solution.** At 70 mm²: N ≈ π·150²/70 − π·300/√140 = 1009.8 − 79.7 = 930, Y = e^(−0.14) = 0.869, die cost = 5000/(930 × 0.869) = $6.18. At 100 mm²: $9.54 (worked example 1). Saving = $3.36 per unit. V* = 20M/3.36 ≈ 5.96 million units. Custom pays only for a high-volume product, before even counting its longer schedule.

**P7 (flow).** After clock tree synthesis, STA reports hold violations that did not appear after placement. Why, and how are they fixed? Which check confirms that the post-route netlist still matches the RTL?

**Solution.** Before CTS the clock is treated as ideal (zero skew). Real skew from the built tree can make a capturing flop's clock arrive late relative to the launching flop. That violates tccq + tcd ≥ thold + skew on short paths. The fix is to insert delay buffers on those short data paths (hold fixing), or to rebalance the tree. A formal **equivalence check** (RTL or synthesized netlist versus the final netlist) confirms that the function is unchanged. LVS confirms that the layout matches that netlist.

**P8 (data sheet).** A data sheet lists VDD absolute maximum 4.0 V, recommended 3.0–3.6 V, and tCO = 2.5 ns typ / 4.0 ns max. Can the board run at 3.8 V? What clock-to-out should the board timing budget use?

**Solution.** No. 3.8 V is inside the absolute maximum (so the part will not be damaged immediately) but outside the recommended operating range, where no specification is guaranteed and reliability may suffer. Budget with the guaranteed tCO,max = 4.0 ns, not the 2.5 ns typical.

## Paired lab

Break-even manufacturing volume. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/14-methodology.py)
- [Rust](../examples/rust/14-methodology.rs)
