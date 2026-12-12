# 12. Array Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Explain the operation of the 6T SRAM cell, derive why read stability needs a strong pull-down (cell ratio) and writability needs a weak pull-up (pull-up ratio), and size a cell.
- Design the periphery of an SRAM: row decoders (with predecoding and logical effort), bitline conditioning, sense amplifiers, column multiplexing and write drivers; estimate access time and energy.
- Compute the DRAM charge-sharing read signal and refresh rate, and describe folded vs open bitlines.
- Describe ROM, flash, serial-access memories (shift registers, FIFOs, LIFOs), CAM/TCAM and PLAs.
- Apply redundancy and ECC: compute Hamming SEC and SEC-DED check bits and decode single and double errors.

## 12.1 Regularity changes the optimization problem

Cells repeat many times, so a small per-cell cost multiplies; row/column peripherals can dominate small arrays. Evaluate aspect ratio, width, and port count jointly.

**Array organization.** A memory of 2^n words × m bits is built as a near-square array of cells: R rows (wordlines) × C columns (bitlines). The address splits into a *row address*, which the row decoder turns into one active wordline, and a *column address*, which a column multiplexer uses to pick m of the C columns (C/m columns share one sense amplifier and output). For example, a 4K × 32 memory (128 Kbit) might be 512 rows × 256 columns with an 8:1 column mux, so 9 row-address bits and 3 column-address bits.

**Why square-ish?** Delay and energy grow with wordline length (C cells) and bitline length (R cells). A tall, thin array has slow bitlines; a short, wide one has long wordlines and many bitlines switching. Large memories are split into **banks / subarrays** (for example 256 × 256 each) connected by global row and column routing, often in an H-tree so every subarray is the same distance from the I/O.

**Memory taxonomy:** volatile read/write (SRAM, DRAM); non-volatile read-only or rarely written (mask ROM, PROM, EPROM, EEPROM, flash); and by access pattern, random access, serial access (FIFO, LIFO, shift register) or content addressable (CAM).

## 12.2 Static memory

A conventional 6T SRAM cell uses cross-coupled inverters plus access devices. Read stability and writability favor different strengths; bitline capacitance motivates precharge, small-signal sensing, and banking.

### The 6T cell

Two cross-coupled inverters (pull-ups P1, P2; pull-downs D1, D2) store Q and Q_b. Two NMOS access transistors A1, A2, gated by the wordline (WL), connect Q to bitline BL and Q_b to BL_b.

- **Hold:** WL = 0; the inverters hold the state statically.
- **Read:** precharge BL and BL_b to VDD, raise WL. The side storing 0 (say Q = 0) discharges its bitline through A1 and D1 in series; the other bitline stays high. A sense amplifier detects the small difference.
- **Write:** drive one bitline to 0 (say BL = 0 to write Q = 0) and the other to VDD, raise WL. The access transistor must pull Q low enough to flip the cell, fighting the pull-up P1.

### Read stability: the cell ratio

During a read with Q = 0, current flows from the precharged BL through A1 into node Q and out through D1. Q therefore rises to a "read bump" ΔV. If ΔV exceeds the switching threshold of the other inverter, the cell flips: a *read upset*. To keep ΔV small, D1 must be stronger than A1. Define

```text
cell ratio  CR = beta_pulldown / beta_access = (W/L)_D / (W/L)_A
```

Simple long-channel estimate (VDD = 1.0 V, Vt = 0.3 V, body effect ignored): A1 is saturated (Vgs = Vds = VDD − ΔV) and D1 is linear (Vgs = VDD, Vds = ΔV). Equating currents and dividing by β_A:

```text
(1/2)(VDD - dV - Vt)^2 = CR * [ (VDD - Vt) dV - dV^2/2 ]

CR   :  0.8    1.0    1.2    1.5    2.0    3.0
dV(V):  0.233  0.205  0.183  0.158  0.128  0.094      (solved numerically)
```

ΔV falls as CR rises. Because mismatch between neighbouring transistors is large in minimum-size cells, designers keep the bump well below the opposite inverter's threshold, so cell ratios of roughly 1.2–2 or more are typical. Velocity saturation changes the exact numbers but not the trend.

### Writability: the pull-up ratio

During a write of 0 into a cell holding Q = 1, A1 (linear, Vgs = VDD, pulling toward BL = 0) fights P1 (saturated, holding Q at VDD). Q must fall below the switching threshold of the other inverter, after which feedback completes the flip. So A1 must be stronger than P1:

```text
pull-up ratio  PR = beta_pullup / beta_access     (must be small enough)
long-channel estimate: (1/2) beta_P (VDD - |Vtp|)^2 = beta_A [ (VDD - Vt) V - V^2/2 ]
to pull Q down to V = 0.3 V with VDD = 1, Vt = |Vtp| = 0.3:  beta_P / beta_A <= 0.67
with mu_n = 2 mu_p this allows (W/L)_P / (W/L)_A <= 1.35
```

Combined sizing rule: **pull-down > access > pull-up** in strength. A typical choice in normalised W/L units: pull-down 2, access 1.25–1.5, pull-up 1 (minimum). The pull-up can be minimum size because it only has to overcome leakage while holding.

**Static noise margin (SNM).** Plot the two inverters' transfer curves on the same axes (one mirrored), giving a "butterfly" plot. The SNM is the side of the largest square that fits inside a lobe. Read SNM (wordline on, access transistors loading the nodes) is smaller than hold SNM, so read stability is the usual limiter. *Write margin* can be quantified as how far the bitline must be pulled down (or the wordline raised) before the cell flips. These margins shrink at low VDD and with variation, which leads to read/write *assist* circuits (wordline underdrive or boosted cell supply for reads, negative bitline or lowered cell supply for writes) and to the 8T cell (below).

### Row circuitry: decoders and wordlines

A row decoder converts n address bits into 2^n one-hot wordlines. Each wordline is logically an n-input AND of true or complemented address bits. A single n-input gate per row is slow and huge, so:

- **Predecoding:** split the address into groups (for example 2 or 3 bits), decode each group into one-hot lines (2→4 or 3→8), then each row ANDs one line from each group. This cuts gate fan-in and total input load.
- **Logical-effort sizing:** a decoder is a path with large branching (each address bit is used by half the rows) and a large wordline load, so it needs many stages. Use the stage count N ≈ log₄F (Chapter 4).
- **Long wordlines** have RC delay; *divided / hierarchical wordlines* use a global wordline and local wordline drivers ANDed with a block select, so only part of the row is activated (less delay and less bitline energy).
- **Pitch matching:** a wordline driver must fit in one cell's height, which constrains its layout.

Column decoders drive the column mux selects and are less critical because they have time while the wordline and bitlines settle.

### Column circuitry

**Bitline conditioning.** Before each read, PMOS precharge devices pull BL and BL_b to VDD, and an equaliser transistor shorts them so they start exactly equal. (NMOS precharge to VDD − Vt is an older alternative.)

**Large-signal sensing.** Let the bitline swing far enough to drive an ordinary inverter or a domino-style gate. Simple and robust; used for short bitlines and register files with single-ended read ports. Slow for long bitlines.

**Small-signal sensing (sense amplifiers).** Fire the sense amplifier when the bitlines differ by only about 50–200 mV.

- *Differential current-mirror amplifier:* static, continuously amplifies, but draws DC current.
- *Latch-type (clocked) sense amplifier:* a cross-coupled inverter pair enabled by a sense-enable (SAE) clock. Regeneration amplifies the small difference to full rail quickly. Isolation transistors disconnect it from the heavy bitlines when it fires. No static current, but SAE must arrive only after enough signal has developed. SAE timing usually comes from a *replica bitline* that tracks the real bitlines across process, voltage and temperature.

Bitline signal development: Δt = C_BL · ΔV / I_cell. Waiting for a small ΔV rather than full swing is what makes sense amplifiers worthwhile, and recharging only ΔV saves energy.

**Column multiplexer.** Pass-transistor (or tree) muxes select which bitline pair reaches each sense amplifier. They can sit before the sense amp (fewer sense amps, but extra series resistance) or after (one sense amp per column). **Write drivers** pull the selected bitline hard to 0 through the column mux.

### Multiported SRAM and register files

Processors need several simultaneous reads and writes (for example a register file with 2 reads + 1 write per instruction issued). Each extra port adds an access path:

- *Write ports:* an extra wordline and bitline pair (or single-ended bitline) with access transistors.
- *Read ports:* commonly *single-ended, decoupled*: a two-transistor NMOS stack (gate of one driven by the stored node, the other by the read wordline) discharging a precharged read bitline. Reading cannot disturb the cell, so read stability no longer constrains sizing. The **8T cell** (6T plus one such read port) is popular for low-voltage caches for this reason.

Each port adds about one wordline to the cell height and one or two bitlines to its width, so **cell area grows roughly as the square of the number of ports**. Very wide register files are therefore split or replicated (for example duplicated copies each serving half the read ports).

### Large and low-power SRAMs

Large SRAMs are banked so only one subarray's wordline, bitlines and sense amps switch per access. Low-power techniques: divided wordlines; limited bitline swing; pulsed wordlines (turn WL off once enough ΔV has developed); lower array supply or raised cell source voltage in standby, down to the *data retention voltage*; high-Vt or longer-channel cell transistors to cut leakage; power-gating unused banks.

### Area, delay and power

- **Area:** cell area × bits, plus periphery (decoders, sense amps, I/O). Periphery overhead is a large fraction of small arrays and small in large ones, which is why very small memories are often built from flip-flops or latches instead.
- **Access time:** address buffers + decode + wordline rise + bitline development to ΔV + sense amplify + column mux / output drive. Bitline and wordline terms grow with array dimensions, decode grows with log of rows.
- **Energy per access:** decoder and wordline (C·VDD²) + bitlines (each active column draws about C_BL·VDD·ΔV from the supply to restore its swing) + sense amps and I/O. Leakage is proportional to the total number of cells and often dominates large, idle caches.

## 12.3 Dynamic memory

A DRAM cell stores charge, typically accessed by charge-sharing onto a bitline. Sense and restore contents; refresh combats leakage. Density comes with timing and peripheral constraints.

**The 1T1C cell.** One access transistor and one storage capacitor Cs (stacked or trench capacitor, a few tens of fF). Writing: drive the bitline to VDD or 0 and raise the wordline. The wordline is *boosted* to about VDD + Vt (V_PP) so a full VDD can be written without losing a threshold drop.

**Read by charge sharing.** The bitline (capacitance C_BL, usually ~10× Cs) is precharged to VDD/2. When the wordline rises, Cs and C_BL share charge. Conservation of charge gives

```text
final V = (Cs Vcell + C_BL VDD/2) / (Cs + C_BL)
dV = V - VDD/2 = (Vcell - VDD/2) * Cs / (Cs + C_BL)
stored 1 (Vcell = VDD):   dV = +(VDD/2) Cs/(Cs + C_BL)
stored 0 (Vcell = 0):     dV = -(VDD/2) Cs/(Cs + C_BL)
```

Cs/(Cs + C_BL) is the *transfer ratio*. The signal is tens of mV, so every DRAM column needs a sense amplifier, a cross-coupled latch referenced to an adjacent precharged bitline.

**Destructive read and restore.** Charge sharing destroys the stored level, so after sensing the sense amplifier drives the bitline to full rail and, with the wordline still high, writes the value back into the cell.

**Refresh.** Junction and subthreshold leakage drains the cell, so every row must be read and restored within the retention time (commonly specified as 64 ms). With R rows refreshed one at a time, a refresh command is needed every 64 ms / R.

**Subarray architectures.** *Folded bitline:* BL and its reference BL_b run side by side in the same subarray, so noise couples equally to both (common-mode rejection). Cells sit at alternate crossings, about 8F² per cell. *Open bitline:* the reference bitline is in the neighbouring subarray. The cell can be 6F², but noise is not common-mode, so the sense margin is worse. *Twisted bitlines* swap BL and BL_b positions periodically to cancel coupling from neighbouring pairs.

**Embedded DRAM** builds DRAM on a logic process (extra capacitor steps) for dense on-chip caches; it trades higher density than SRAM against refresh, slower access and process cost.

## 12.4 Read-only structures

Mask ROM can be compact for fixed data; nonvolatile technologies support different write/erase and endurance models. Synthesis from logic can win for small highly structured tables.

- **NOR ROM:** each bitline is a wide NOR of the wordlines. A transistor present at (row, column) pulls the bitline low when that wordline is active, storing 0; absence stores 1. The bitline has a pseudo-nMOS pull-up or is precharged (dynamic). Fast, because only one transistor sits in series.
- **NAND ROM:** each column is a series stack of transistors, one per row. Wordlines are active-low (the selected row is 0, all others 1). A shorted (always-on) device stores one value and a real transistor the other. Denser (no contacts per cell) but slow for many rows, because the stack is long.
- **Programming:** mask ROMs are programmed by the presence of a transistor, contact or via (a via-programmed ROM lets the data change with only an upper mask).
- **PROM:** one-time programmable fuses or antifuses.
- **EPROM:** floating-gate transistor; programmed by hot-electron injection, erased by UV light.
- **EEPROM:** floating gate written and erased electrically by Fowler–Nordheim tunnelling through thin oxide; byte-erasable.
- **Flash:** floating-gate cells erased in blocks. Charge on the floating gate shifts the transistor's threshold, which is read as stored data. *NOR flash* gives random access for code storage; *NAND flash* uses series strings for density and is accessed in pages for bulk storage. Multi-level cells store 2+ bits by distinguishing several threshold levels. Endurance is limited (thousands to ~10⁵ program/erase cycles) by oxide damage, which needs wear levelling and ECC.

## 12.5 Serial-access structures

Shift registers and FIFOs favor sequential access; pointer-based RAM FIFOs avoid moving every stored bit on dequeue. Empty/full interpretation matters if read and write addresses match.

- **Shift registers:** a chain of flip-flops. Serial-in/parallel-out and parallel-in/serial-out forms convert between serial links and parallel words. A long delay line can instead be a RAM addressed by a counter, which saves the clock power of shifting every bit every cycle.
- **FIFO queue:** a dual-ported RAM (or register file) with a write pointer and a read pointer, both incrementing modulo the depth D (circular buffer). Data never moves; only pointers do.
  - Problem: read pointer = write pointer both when empty and when full.
  - Fix 1: keep a count. Fix 2: make pointers one bit wider than log₂D. **Empty** when the pointers are fully equal; **full** when the low log₂D bits are equal and the extra MSBs differ (the writer has lapped the reader once).
  - An asynchronous FIFO keeps the two pointers in different clock domains and passes them across as Gray code (Chapter 10.6).
- **LIFO (stack):** a single pointer that increments on push and decrements on pop, or a shift-register stack for small depths.

## 12.6 Content-addressed arrays

CAM compares a search key against many entries in parallel. Priority handling and match-line energy matter when several rows match; ternary matching adds don’t-care masks.

**CAM cell.** An SRAM cell plus a comparison circuit. In the common 10T NOR-type cell, two series NMOS pairs compare the stored bit with the search line pair (SL, SL_b). On a mismatch, one pair conducts and pulls down the row's **match line (ML)**.

**Search.** Precharge every match line high and drive the key onto the search lines. Any mismatching bit in a row discharges its ML; only rows whose every bit matches keep ML high. A **priority encoder** chooses one if several rows match, and the matching row's index (or associated RAM data) is the output.

- *NOR match line:* cells in parallel on the ML, so fast, but nearly every row (all mismatches) discharges every search, so high energy.
- *NAND match line:* cells in series, so a row conducts only if all bits match. Low energy, but slow for wide words. Hybrid and segmented (precharge the second segment only if the first matches) schemes sit between.

**Ternary CAM (TCAM).** Two storage bits per cell encode 0, 1 or X (don't care, never mismatches). Used for longest-prefix-match routing tables, where entries are sorted by prefix length and the priority encoder picks the longest match. Other CAM uses: TLBs and fully associative cache tags.

**Energy.** Per search, E ≈ (number of discharging match lines) × C_ML × VDD², plus search-line switching. Because almost every ML discharges in a NOR CAM, this is about rows × C_ML × VDD².

## 12.7 Programmable logic arrays

Factor logic into product and sum terms in regular fabrics. This helps common terms or regular layout; sparse logic and large fan-in can favor standard-cell factoring.

A PLA implements a two-level sum-of-products. The **AND plane** forms product terms from true and complemented inputs; the **OR plane** sums selected products into each output. Both planes are usually built as NOR arrays (NOR-NOR form is AND-OR with inverted inputs and outputs), either pseudo-nMOS (static current) or dynamic. A dynamic PLA must sequence the planes: the AND plane evaluates first, and the OR plane may only evaluate after the AND plane outputs are valid (two clock phases or a self-timed delay). The key advantage is **sharing product terms** between outputs. Size ≈ (2·inputs + outputs) × products. PLAs were common for control logic and are now mostly replaced by synthesized standard cells. The same structure lives on in programmable logic devices.

## 12.8 Robust memories

Use margin characterization, redundancy, interleaving, and ECC as appropriate. ECC covers its code’s stated error classes, not arbitrary correlation or permanent failures beyond capability.

**Yield.** Memories are the largest, densest blocks, so they dominate defect-limited yield. With a Poisson defect model, Y = e^(−A·D) for area A and defect density D (for example A·D = 0.5 gives Y ≈ 61%). Redundancy and ECC let a die with a few defective cells still work.

**Redundancy.** Add spare rows and spare columns. After test (often built-in self-test, BIST), program fuses so the addresses of faulty rows or columns are steered to spares. A comparator on the incoming address detects a repaired address and switches the decoder or column mux. Repair handles hard defects; it does not help transient errors.

**Soft errors.** Alpha particles from package materials and neutrons from cosmic rays deposit charge. If it exceeds a node's *critical charge* Q_crit, the cell flips. Lower VDD and smaller node capacitance reduce Q_crit, so soft-error rates per bit matter more in new processes. One strike can flip several neighbouring cells (multi-bit upset). Defences:

- **Interleaving:** physically interleave bits of different words along a row, so a multi-cell upset hits at most one bit per word, which ECC can then correct.
- **ECC** (below), with periodic **scrubbing** (read, correct and write back) so single errors are fixed before a second one accumulates in the same word.
- **Hardened cells** (larger capacitance, or the dual-interlocked DICE cell that needs two nodes struck to flip).

**Hamming codes.** With m check bits protecting k data bits, single-error correction (SEC) needs each single-bit error, plus "no error", to give a distinct syndrome:

```text
SEC:      2^m >= k + m + 1
SEC-DED:  one more overall-parity bit
k = 4 -> m = 3 (7,4), SEC-DED (8,4);   k = 32 -> 6, SEC-DED (39,32);   k = 64 -> 7, SEC-DED (72,64)
```

Construction: number the code positions 1, 2, 3, …; put check bits at the powers of two (1, 2, 4, …) and data in the remaining positions. Check bit 2^j is the XOR of all positions whose index has bit j set. On read, recompute each check: the *syndrome* (the binary pattern of failing checks) equals the position of a single flipped bit. Add an overall parity bit p₀ over the whole word for SEC-DED:

```text
syndrome = 0, overall parity OK    -> no error
syndrome != 0, overall parity BAD  -> single error at position = syndrome: flip it
syndrome = 0, overall parity BAD   -> the error is in p0 itself
syndrome != 0, overall parity OK   -> double error: detected, not correctable
```

Encoders and syndrome generators are XOR trees (Chapter 11.7); correction adds a decoder and an XOR per bit. The (72,64) code is the standard 12.5% overhead for 64-bit words.

**Margin characterization.** Measure Vmin (lowest supply at which every cell reads and writes), read and write margins across corners and temperature, and test with half-select and disturb patterns (neighbouring rows active, worst-case data backgrounds). A cell that passes in isolation can fail in the array because of bitline loading, supply droop, local mismatch, or disturbance in half-selected cells (on the active wordline but in unselected columns, they see a read-like disturbance during writes).

## 12.9 Historical perspective

Memory cells, sense amplifiers, and array organization coevolved with fabrication. Compare a cell on the voltage, process, and reliability targets for which it was designed.

The trend runs from multi-transistor dynamic cells (3T DRAM) to the 1T1C DRAM, whose density depended on three-dimensional capacitors (trench and stacked), and from 4T resistive-load SRAM to the 6T CMOS cell, which has better low-voltage and standby behaviour. As supply voltages dropped and variation grew, designs added assists, 8T cells, redundancy and ECC as standard features. Non-volatile memory moved from fuses and UV-EPROM to flash, with multi-level storage. The lesson for exams: a cell design is a response to its process's leakage, variation and voltage, so a "best" cell in one generation can be the wrong choice in another.

## Worked examples

### Example 1: DRAM read signal and refresh

Cs = 25 fF, C_BL = 250 fF, VDD = 1.2 V, bitline precharged to 0.6 V.

```text
transfer ratio = 25 / (25 + 250) = 0.0909
stored 1: dV = +0.6 * 0.0909 = +54.5 mV
stored 0: dV = -0.6 * 0.0909 = -54.5 mV
```

If the wordline were *not* boosted and a 1 were stored as VDD − Vt = 0.8 V (Vt = 0.4 V), the read signal would be (0.8 − 0.6) × 0.0909 = 18.2 mV, a third of the signal. This is why DRAMs boost the wordline. Refresh: an array with 8192 rows and a 64 ms retention requirement needs a row refresh every 64 ms / 8192 = 7.8 µs.

### Example 2: SRAM bitline timing and energy

A 256-row subarray: each cell adds 0.15 fF of drain capacitance to the bitline, plus 20 fF of wire, so C_BL = 256 × 0.15 + 20 = 58.4 fF. The read current through access and pull-down is I_cell = 40 µA.

```text
time to develop 100 mV for a sense amp:  t = C dV / I = 58.4 fF * 0.1 V / 40 uA = 146 ps
time for a full 1 V swing (inverter sensing): 58.4 fF * 1 V / 40 uA = 1.46 ns
bitline energy, 128 active columns, 100 mV swing, VDD = 1 V:
  E = 128 * C_BL * VDD * dV = 128 * 58.4 fF * 1 V * 0.1 V = 0.75 pJ
```

Small-signal sensing is 10× faster and uses 10× less bitline energy than full-swing sensing in this array.

### Example 3: decoder sizing with logical effort

A 256-row decoder (8 address bits) has each address true/complement driving half the rows (branching B = 128). Each wordline load is 10× the input capacitance of an address buffer (H = 10). Use a NAND4 → NOR2 structure plus inverters (g = 6/3 and 5/3):

```text
G = (6/3)(5/3) = 3.33     F = G B H = 3.33 * 128 * 10 = 4267
best number of stages N ~ log4(4267) = 6.0
path delay D = N F^(1/N) + P,  P = 4 (NAND4) + 2 (NOR2) + (N - 2)*1 (inverters)
  N = 5: 26.6 + 9  = 35.6     N = 6: 24.2 + 10 = 34.2     N = 7: 23.1 + 11 = 34.1    N = 8: 22.7 + 12 = 34.7
```

Six or seven stages are best (about 34 τ). With only the two logic stages, the effort per stage would be √4267 ≈ 65, which is far too slow, so the inverters (wordline drivers) are essential. Predecoding with 2→4 groups puts the NAND/NOR stages earlier in the path but leaves the total branching the same.

### Example 4: Hamming SEC-DED (8,4)

Encode data d₁d₂d₃d₄ = 1 0 1 1. Positions 1–7 hold p₁ p₂ d₁ p₄ d₂ d₃ d₄; p₀ is overall parity.

```text
p1 covers positions 1,3,5,7: p1 = d1 ^ d2 ^ d4 = 1^0^1 = 0
p2 covers positions 2,3,6,7: p2 = d1 ^ d3 ^ d4 = 1^1^1 = 1
p4 covers positions 4,5,6,7: p4 = d2 ^ d3 ^ d4 = 0^1^1 = 0
positions 1..7 = 0 1 1 0 0 1 1,   p0 = XOR of these = 0
codeword (p0, 1..7) = 0 | 0 1 1 0 0 1 1
```

*Single error:* position 6 flips, so the received word is 0 | 0 1 1 0 0 0 1.

```text
s1 = c1^c3^c5^c7 = 0^1^0^1 = 0
s2 = c2^c3^c6^c7 = 1^1^0^1 = 1
s4 = c4^c5^c6^c7 = 0^0^0^1 = 1
syndrome = s4 s2 s1 = 110 = 6, overall parity = 1 (bad)  -> correct position 6 (d3)
```

*Double error:* positions 3 and 5 flip: received 0 | 0 1 0 0 1 1 1. Syndrome = 011 ⊕ 101 = 110 = 6 (nonzero), but overall parity is OK (two flips cancel), so the decoder reports an uncorrectable double error instead of wrongly "correcting" bit 6. A Python check confirmed all 8 single errors are corrected and all 28 double errors detected, for every 4-bit data word.

## Common mistakes and exam traps

- Swapping the ratios: read stability needs pull-down > access (cell ratio); writability needs access > pull-up (pull-up ratio).
- Forgetting the bitline is precharged to VDD/2 in DRAM (to VDD in SRAM) when computing charge sharing.
- Saying DRAM reads are non-destructive: every read must restore.
- Using 2^m ≥ k + 1 instead of 2^m ≥ k + m + 1 (the check bits can be in error too).
- Claiming SEC-DED corrects double errors; it only detects them.
- Calling a FIFO "full" when pointers are equal without an extra bit or count.
- Assuming CAM search energy is small: in NOR CAMs almost every match line discharges every search.
- Mixing up NOR ROM (parallel, fast) and NAND ROM (series, dense, slow, active-low wordlines).

## Cheat sheet

```text
6T SRAM: pull-down > access > pull-up.  CR = beta_D/beta_A (read, typ. >= 1.2-2); PR = beta_P/beta_A (write, small)
Read bump: (1/2)(VDD-dV-Vt)^2 = CR[(VDD-Vt)dV - dV^2/2]
Bitline: t = C_BL dV / I_cell;  E_bitline ~ C_BL VDD dV per column
Access path: decode -> wordline -> bitline dV -> sense amp -> column mux -> out
Decoder: predecode, N ~ log4(G B H) stages
Multiport cell area ~ (ports)^2;  8T = 6T + decoupled read port (no read disturb)
DRAM: dV = (Vcell - VDD/2) Cs/(Cs + C_BL); boosted WL; destructive read + restore; refresh 64 ms / rows
Folded BL ~8F^2, common-mode noise rejection;  open BL ~6F^2
ROM: NOR (parallel, fast) vs NAND (series, dense);  flash: floating gate, block erase, limited endurance
FIFO: pointers + 1 extra bit; empty = equal, full = low bits equal and MSB differs
CAM: precharged match line, any mismatch discharges; TCAM stores 0/1/X; priority encoder
Hamming: 2^m >= k+m+1; SEC-DED +1 parity; (72,64);  syndrome = error position
Yield Y = exp(-A D); spare rows/cols + fuses; interleave + ECC + scrub for soft errors
```

## Check yourself

**1. (Recall.)** How can a cell remain functionally correct in a standalone write test yet fail in array use?

**Solution.** In the array the cell sees conditions a lone test does not reproduce: bitline loading and resistance (weaker write drive at the far end), supply noise and droop during many simultaneous accesses, local mismatch between its six transistors (the worst of millions of cells, not the typical one), and half-selected behaviour. Cells on an active wordline in unselected columns experience a read-like disturbance during every write, which can upset a cell with a poor read margin.

**2. (DRAM design.)** With C_BL = 250 fF and VDD = 1.2 V, what storage capacitance gives a 100 mV read signal?

**Solution.** Need (VDD/2)·Cs/(Cs + C_BL) = 0.1 ⇒ Cs/(Cs + C_BL) = 0.1/0.6 = 1/6 ⇒ 6Cs = Cs + 250 fF ⇒ Cs = 50 fF. This shows why DRAMs need tall stacked or deep trench capacitors, and why bitlines are kept short (fewer cells per bitline lowers C_BL).

**3. (Cell sizing.)** A cell has W/L ratios pull-down 1.5, access 1.0, pull-up 1.0; μn = 2μp. Using the long-channel estimates in 12.2, is it read-stable and writable?

**Solution.** CR = 1.5 ⇒ read bump ≈ 0.158 V (table), comfortably below the opposite inverter's threshold, so it is acceptable. PR in β terms = (μp/μn)(1.0/1.0) = 0.5 ≤ 0.67, so the access device can pull Q below 0.3 V and the cell is writable. Both constraints are met, but with modest margin on the read side. Increasing the pull-down to 2 would lower the bump to ≈ 0.13 V at the cost of cell area.

**4. (ECC sizing and decode.)** (a) How many check bits does SEC-DED need for a 32-bit word? (b) Data 0110 was stored with the (8,4) code of Example 4; the word read back is p₀ | positions 1..7 = 0 | 1 1 0 1 1 1 0. Decode it.

**Solution.** (a) SEC: smallest m with 2^m ≥ 32 + m + 1 is m = 6 (64 ≥ 39). Add 1 for DED: 7 check bits, a (39,32) code. (b) The correct codeword for 0110 is p₁ = 0^1^0 = 1, p₂ = 0^1^0 = 1, p₄ = 1^1^0 = 0, giving 0 | 1 1 0 0 1 1 0. Decode the received word: s1 = c1^c3^c5^c7 = 1^0^1^0 = 0; s2 = c2^c3^c6^c7 = 1^0^1^0 = 0; s4 = c4^c5^c6^c7 = 1^1^1^0 = 1. Syndrome = 100 = 4. Overall parity of all 8 bits = 0+1+1+0+1+1+1+0 = 5, odd, so bad: single error at position 4 (the check bit p₄). Flip it; the data bits d₁d₂d₃d₄ = 0 1 1 0 were never wrong.

**5. (CAM energy.)** A 256-entry × 32-bit NOR CAM has C_ML = 42 fF per match line, VDD = 1 V. Estimate match-line energy per search, and explain how a NAND or segmented match line reduces it.

**Solution.** With almost all rows mismatching, about 256 match lines discharge and are re-precharged each search: E ≈ 256 × 42 fF × (1 V)² ≈ 10.8 pJ (plus search-line energy). A NAND match line conducts only when every bit matches, so mismatching rows (the vast majority) do not discharge. Segmented schemes evaluate a small first segment and precharge or evaluate the rest only for rows that matched so far, so most rows spend only the small segment's energy.

**6. (FIFO pointers.)** A FIFO of depth 8 uses 4-bit pointers. Write pointer = 1010, read pointer = 0010. Is it empty, full or neither? What about W = 0101, R = 0101?

**Solution.** The low 3 bits are equal (010) and the MSBs differ (1 vs 0), so the writer has lapped the reader: full, with 8 entries. W = R = 0101 is fully equal, so empty. Without the extra bit both cases would show equal 3-bit pointers and be indistinguishable.

**7. (Multiport scaling.)** In a simple model a 1-port cell is 1.5 × 1.5 units, and every port adds 0.5 units to both height (a wordline) and width (a bitline). Compare the area of a 1-port and a 4-port cell, and suggest an alternative for an 8-read, 4-write register file.

**Solution.** 1 port: 1.5 × 1.5 = 2.25. 4 ports: (1 + 4·0.5)² = 3 × 3 = 9, which is 4× the area for 4× the ports, and the gap widens quadratically (12 ports: 7 × 7 = 49, about 22×). Alternatives: replicate the register file (for example two copies with 4 read ports each, both written on every write), or bank it so different ports usually target different banks, accepting occasional conflicts. Both keep each cell's port count low.

**8. (ROM structure.)** Why is a NAND ROM denser but slower than a NOR ROM, and why are its wordlines active-low?

**Solution.** In a NAND ROM each column is one series string of transistors with contacts only at the ends, so there is no contact per cell, which makes it dense. Reading requires current through every transistor in the string, so resistance and delay grow with the number of rows. To read row i, all other rows' transistors must conduct (their wordlines high), while row i's wordline goes low: if a real transistor sits there the string is broken, if it is shorted the string conducts. Hence the selected wordline is the low one. NOR ROMs put one transistor in parallel per bit, so reading needs only one device to conduct: fast, but each cell needs a contact.

## Paired lab

Capacity and ordering of a circular FIFO. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/12-arrays.py)
- [Rust](../examples/rust/12-arrays.rs)
