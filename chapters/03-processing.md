# 3. CMOS Processing Technology

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Describe how wafers are made and list, in order, the main steps of a modern twin-well CMOS process: isolation, wells, gate stack, source/drain, silicide, contacts and multilevel metal.
- Explain photolithography (resist, masks, exposure, development, etch) and estimate the printable feature size from wavelength and numerical aperture.
- Explain why shallow trench isolation, self-aligned gates, CMP and copper damascene are used.
- Read λ-based and micron design rules, check simple geometry against them, and estimate layout dimensions of gates.
- Describe process enhancements (multiple thresholds and oxides, SOI, strain, high-k/metal gate, low-k, extra devices) and manufacturing rules (antenna, density, lithography-friendly layout).
- Estimate dies per wafer, yield and cost per good die, and summarise technology trends.

## 3.1 Manufacturing changes circuit assumptions

Process stacks determine available devices, legal shapes, and metal resources. A schematic common to several processes still needs different layout and characterization.

**Wafer formation.** Single-crystal silicon is grown by the **Czochralski** method: a seed crystal is dipped into molten, very pure silicon (with a controlled amount of dopant) and slowly pulled and rotated, growing a cylindrical ingot. The ingot is sliced into wafers (today mostly 300 mm diameter, earlier 200 mm and smaller), which are polished to a mirror finish. CMOS usually starts from a lightly doped p-type wafer, often with a lightly doped **epitaxial** layer grown on a more heavily doped substrate, which lowers substrate resistance and helps against latch-up. All processing happens in clean rooms because a particle comparable to the feature size kills a circuit.

A process is a sequence of a few basic operations repeated many times: **pattern** (photolithography), **add** material (oxidation, deposition, epitaxy, plating), **remove** material (etch, CMP), and **modify** material (ion implantation, diffusion, annealing).

## 3.2 Device and wiring fabrication

Lithography patterns features; implantation/diffusion set doping; deposition and etching create material structures. Isolation separates devices and wells establish body regions; metal and vias build routing.

### Photolithography

One lithography cycle transfers one mask layer onto the wafer:

1. Clean the wafer; deposit or grow the layer to be patterned.
2. Spin on **photoresist**, a light-sensitive polymer; soft-bake.
3. **Expose** through a mask (reticle) in a stepper or scanner, which projects a reduced image (typically 4×) of the reticle onto one field at a time.
4. **Develop**: with *positive* resist the exposed areas dissolve; with *negative* resist the unexposed areas dissolve. Hard-bake.
5. **Etch** the layer where resist is absent (wet etch is isotropic and undercuts; dry plasma/reactive-ion etch is anisotropic and gives vertical walls), or **implant** through the openings.
6. **Strip** the remaining resist.

The smallest printable half-pitch follows the Rayleigh criterion:

```text
R   = k1 * lambda / NA          k1 ~ 0.25-0.8 (process factor), NA = numerical aperture
DOF = k2 * lambda / NA^2        depth of focus shrinks as NA grows
```

Wavelengths: mercury g-line 436 nm, i-line 365 nm, KrF 248 nm, ArF 193 nm (with water **immersion** NA reaches about 1.35). Printing features far below the wavelength needs resolution enhancement: optical proximity correction (OPC), phase-shift masks, off-axis illumination, and multiple patterning (see 3.6).

### Front end: making transistors

A representative modern twin-well flow:

1. **Isolation (STI).** Grow a thin pad oxide and deposit silicon nitride; pattern and etch shallow trenches (a few hundred nm) in the silicon around each active area; line them with thermal oxide and fill with CVD oxide; planarise by **CMP**, stopping on the nitride; strip nitride and pad oxide. The older LOCOS method (local oxidation through a nitride mask) produced a tapering "bird's beak" that wasted area, so STI replaced it at deep submicron dimensions.
2. **Wells and channel implants.** Using resist masks, implant phosphorus (or arsenic) to form n-wells for pMOS and boron for p-wells for nMOS (twin-well). High-energy implants can form *retrograde* wells (heavier doping deeper down, which suppresses punch-through and latch-up). Shallow threshold-adjust implants set Vt. An anneal repairs implant damage and activates dopants.
3. **Gate oxide.** Grow a very thin, high-quality thermal oxide (about 1.2–2 nm in the 90–65 nm era; often nitrided). Dry oxidation (O₂) is slow and gives the best quality; wet oxidation (H₂O) is faster and used for thick oxides.
4. **Gate.** Deposit polysilicon (by CVD) and pattern it: this is the critical-dimension lithography step that sets the channel length.
5. **Source/drain.** Implant shallow, light **LDD** (lightly doped drain) extensions, plus angled *halo* implants against short-channel effects, using the gate itself as the mask; form oxide or nitride **spacers** on the gate sidewalls; then implant the heavy n+ (nMOS) and p+ (pMOS) source/drain regions, offset by the spacers; anneal (rapid thermal anneal). The gate also gets doped. Because the gate masks its own channel, source and drain line up with it automatically: the **self-aligned gate** process, which removes overlay error between gate and diffusion and minimises overlap capacitance.
6. **Silicide.** Deposit a metal (titanium, cobalt, later nickel), react it with exposed silicon to form low-resistance silicide on the gate and source/drain tops, and remove the unreacted metal: self-aligned silicide (**salicide**). Silicide reduces sheet resistance from hundreds to a few ohms per square.

### Back end: contacts and metallization

1. Deposit a pre-metal dielectric (oxide), planarise by CMP.
2. Etch **contact** holes down to silicide on diffusion and poly; line with a barrier (Ti/TiN) and fill with **tungsten** plugs; CMP back to the surface.
3. **Aluminium** wiring (older processes): deposit Al (with a little Cu), pattern, plasma-etch (subtractive).
4. **Copper** wiring (since about the late 1990s): Cu cannot be plasma-etched easily and diffuses into silicon and oxide, so it uses **damascene** processing. Deposit dielectric, etch trenches (single damascene) or trenches plus via holes (**dual damascene**), deposit a barrier (e.g. Ta/TaN) and Cu seed, electroplate Cu to overfill, then CMP off the excess so Cu remains only in the trenches. Repeat for each metal level.
5. Higher metal layers are thicker and wider (lower resistance) for long global wires, power and clock.
6. **Passivation**: a protective overglass of silicon nitride/oxide, with openings over the bond pads.

**Metrology** monitors every step: optical film-thickness measurement, scanning electron microscopy of critical dimensions, overlay measurement, and electrical test structures in the scribe lines (sheet resistance, contact chains, transistor curves).

## 3.3 Legal layout

Width, spacing, enclosure, and density rules encode manufacturability; LVS separately checks connectivity against the intended circuit. Scalable rules aid teaching, but actual process design kits are authoritative.

**Why design rules exist.** Every layer has limits from lithography (resolution, misalignment between masks), etching (rounding, undercut) and physics (depletion regions, latch-up, electromigration). Design rules are the contract between designer and fab: layouts that obey them should yield.

**Rule types.**

| Rule | Example | What it prevents |
| --- | --- | --- |
| Minimum width | Metal1 ≥ w | Opens from over-etch or narrowing |
| Minimum spacing | Metal1 to metal1 ≥ s | Shorts from bridging |
| Enclosure / surround | Metal over contact ≥ e | Contact landing partly off the layer after misalignment |
| Extension | Poly beyond active (gate end-cap) | Source–drain short past a shortened gate |
| Exact size | Contacts and vias of one fixed size | Etch-rate dependence on hole size |
| Well rules | n-well around p+ diffusion; spacing to n+ | Junction breakdown, leakage, latch-up |
| Density, antenna, slotting | See 3.6 | CMP non-uniformity, oxide damage |

**λ rules versus micron rules.** Scalable λ rules (for example the MOSIS SCMOS family) express every dimension as a multiple of λ, half the minimum feature, so one layout can be retargeted by changing λ. They are conservative because real processes do not scale every layer equally. Commercial processes use **micron rules**: each rule is an absolute number, often with many special cases. A representative simplified λ set (illustrative, not a specific foundry deck):

| Layer | Width | Spacing | Other |
| --- | --- | --- | --- |
| Diffusion (active) | 4λ | 4λ | — |
| Polysilicon | 2λ | 3λ | Gate extends 2λ past active; 1λ from unrelated active |
| Contact | exactly 2λ × 2λ | 3λ | 1λ surround by diffusion/poly and by metal; 3λ to a gate |
| Metal1, metal2 | 4λ | 4λ | 8λ track pitch |
| n-well | — | — | Surround pMOS by 6λ; keep 6λ from nMOS |

**Scribe line.** Dies on a wafer are separated by scribe lines (saw lanes) tens of µm wide, which also carry alignment marks and test structures; a seal ring around each die blocks cracks and moisture.

**Layout of gates.** Standard cells place the pMOS row in the n-well near the VDD rail and the nMOS row near the GND rail; each input is a vertical poly line crossing both rows; transistors in series share diffusion *without* an intermediate contact, which is far more compact than a contacted node (Example 3). Well and substrate taps are placed regularly to tie the bodies and prevent latch-up. Inputs are ordered by a common Euler path so the diffusion is unbroken (Ch 1).

## 3.4 Process options

Extra threshold flavors, thick oxides, and additional metal layers can address different power, I/O, and routing needs. Verify voltage and design-rule requirements per device; options carry mask, area, or application trade-offs.

**Transistor options**

- **Multiple thresholds** (low-, standard-, high-Vt): low-Vt for speed-critical paths, high-Vt to cut leakage elsewhere; each flavour costs extra implant masks.
- **Multiple oxide thicknesses**: thin oxide for core logic, thick oxide for I/O transistors that must tolerate higher voltages (e.g. 2.5 or 3.3 V).
- **Silicon-on-insulator (SOI)**: transistors sit in a thin silicon layer on a buried oxide. Benefits: much lower junction capacitance, no latch-up, no body effect for floating bodies; drawbacks: wafer cost, floating-body history effects (partially depleted SOI), self-heating.
- **Strained silicon**: stressing the channel raises mobility (tensile stress helps electrons, compressive stress helps holes, e.g. via SiGe source/drain for pMOS or stress-liner films). Introduced around the 90 nm node.
- **High-k dielectric and metal gate**: a hafnium-based dielectric with a metal gate replaces SiO₂/poly to cut gate leakage while keeping Cox high and to remove poly depletion; in volume production from the 45 nm node.
- High-voltage, low-leakage (e.g. for SRAM) and analogue-friendly transistors.

**Interconnect options**: copper instead of aluminium (about 40% lower resistivity, better electromigration resistance); **low-k** dielectrics to reduce wire capacitance; more metal layers (ten or more), including thick top layers for power, clocks and inductors.

**Extra circuit elements**: capacitors (MOS capacitors, metal-insulator-metal or interdigitated metal-finger capacitors); resistors (unsilicided poly, diffusion or well, using a silicide-block mask); fuses and antifuses for redundancy and trimming; on-chip inductors in thick top metal; parasitic bipolar transistors; non-volatile floating-gate memory; embedded DRAM; through-silicon vias for 3D stacking.

## 3.5 Tools informed by fabrication

Use rule decks, extraction models, library views, and process-corner data from a matching release. A clean result with the wrong stack or units is misleading.

- **Design-rule checking (DRC)** runs geometric operations (Boolean AND/OR of layers, sizing, spacing measurement) over the layout and flags violations of the rule deck.
- **Circuit extraction** recognises devices (poly ∩ active = gate; its width and length), connectivity, and parasitic resistances and capacitances, producing a netlist for simulation.
- **Layout versus schematic (LVS)** compares the extracted netlist with the schematic or synthesised netlist, reporting missing or extra devices, wrong sizes and miswired nets.
- A **technology file / PDK** binds all of these to one process: layer map, rules, device models with corners, extraction tables, standard-cell libraries.

## 3.6 Manufacturing variation and yield

Defects and parameter variation affect the number of usable dies. Bigger dies cost more per wafer and may have lower random-defect yield; redundancy and design-for-manufacturing can improve usable output.

**Manufacturing (DFM) rules**

- **Antenna rules.** During plasma etch, a long metal line collects charge; if it connects only to a transistor gate, the charge can discharge through and damage the thin gate oxide. Rules limit the ratio of conductor area to connected gate area. Fixes: add a small reverse-biased **antenna diode** to the line, or jump to a higher metal layer near the gate so the long segment is not connected to the gate until the top layer is made.
- **Density rules.** CMP removes soft or sparse regions faster (*dishing* of wide lines, *erosion* of dense arrays), so each layer must keep its density within a window (e.g. a minimum and maximum percentage per area); tools insert dummy **fill**.
- **Metal slotting.** Very wide wires must be slotted to limit dishing and stress.
- **Resolution-enhancement-friendly layout.** Sub-wavelength features need OPC, so rules restrict shapes: preferred directions, fixed poly pitch, no small jogs, line-end extensions.
- **Yield enhancement guidelines.** Doubled (redundant) vias, wider spacing where room allows, extra contacts.

**Variation.** Dopant fluctuations, line-edge roughness, oxide thickness and lithography focus vary from device to device, die to die and wafer to wafer, changing Vt, L and wire dimensions. This *parametric* variation is handled with process corners and statistical analysis (Ch 7).

**Yield.** For random point defects with density D0 (defects per unit area), Poisson statistics give the fraction of good dies:

```text
Y = exp(-A * D0)                         A = die area
Clustered defects are better modelled by e.g. the negative binomial:
Y = (1 + A*D0/alpha)^(-alpha)            alpha = clustering parameter
Dies per wafer (approx.):  N = pi (d/2)^2 / A  -  pi d / sqrt(2A)     d = wafer diameter
Cost per good die = wafer cost / (N * Y)
```

The second term in N counts partial dies lost around the wafer edge. Because N falls and Y falls as A grows, cost per good die rises faster than linearly with die area (Example 1).

## 3.7 Common misinterpretations

Passing DRC does not establish LVS, timing, reliability, or manufacturability beyond modeled rules. Do not transfer geometries blindly between processes with similar marketing names.

Exam traps:

- "λ is the gate length": the minimum drawn gate length is 2λ; and node names (e.g. "65 nm") no longer equal any one physical dimension exactly.
- Positive resist: exposed regions dissolve; negative resist: unexposed regions dissolve.
- Wet etching is isotropic; anisotropic (vertical) etch needs dry plasma/RIE.
- Copper is not patterned by etching: it is inlaid (damascene) and planarised by CMP, and it needs a diffusion barrier.
- The source/drain implant comes *after* the gate is patterned: that ordering is what makes the gate self-aligned.
- LOCOS versus STI: STI is the denser, modern option; the bird's beak belongs to LOCOS.
- Doubling die area more than doubles cost per good die (fewer dies and lower yield).
- Antenna violations come from processing charge, not from circuit operation; they are fixed in layout.

## 3.8 Historical shift

The important lesson from fabrication history is that process improvements changed preferred circuit styles as well as transistor count. Use old examples to learn dependencies, not to order current masks.

**Technology trends** (approximate):

| Trend | Direction |
| --- | --- |
| Feature size | Shrinks about 0.7× per generation (every 2–3 years); area per transistor halves |
| Wafer size | 100 → 150 → 200 → 300 mm; more dies per processing step |
| Lithography | 436 → 365 → 248 → 193 nm, then 193 nm immersion and multiple patterning (EUV at 13.5 nm came later) |
| Isolation | LOCOS → STI |
| Interconnect | Al → Cu (late 1990s); SiO₂ → low-k; a few → ten or more metal layers |
| Gate stack | Thinner SiO₂ until tunnelling leakage stopped it; strain (≈90 nm); high-k/metal gate (≈45 nm) |
| Supply voltage | 5 V → about 1 V, then slow decline as Vt scaling stalled because of leakage |
| Device structure | Planar bulk → SOI options → multi-gate FinFETs (in production after this edition, from about 22 nm) |

The circuit consequences: power and leakage (not transistor count) became the main limits; wires stopped scaling as well as transistors; variability grew; and design rules became restrictive to keep sub-wavelength lithography manufacturable. Constant-field scaling and its breakdown are treated in Ch 7.

## Worked examples

### Example 1: dies per wafer, yield and cost

A 300 mm wafer costs $5000 to process; D0 = 0.2 defects/cm². Compare a 100 mm² die and a 50 mm² die.

```text
100 mm^2 = 1.0 cm^2:
  N = pi*150^2/100 - pi*300/sqrt(200) = 706.9 - 66.6 = 640 dies
  Y = exp(-1.0*0.2) = 0.819
  good = 640*0.819 = 524;   cost = 5000/524 = $9.54 per good die
50 mm^2 = 0.5 cm^2:
  N = 1413.7 - 94.2 = 1319 dies
  Y = exp(-0.5*0.2) = 0.905
  good = 1194;              cost = $4.19 per good die
```

Halving the area cuts the cost per good die by a factor of 9.54/4.19 ≈ 2.3, more than 2, because both N and Y improve.

### Example 2: lithography resolution

ArF immersion: λ = 193 nm, NA = 1.35, k1 = 0.30. R = 0.30 × 193/1.35 = 42.9 nm half-pitch. With k2 = 0.5, DOF = 0.5 × 193/1.35² = 53 nm: very little focus tolerance, which is one reason CMP planarity matters. A KrF tool (248 nm, NA 0.8, k1 0.4) gives R = 124 nm.

### Example 3: diffusion length of series versus parallel transistors

Using the simplified λ rules (contact 2λ, 1λ diffusion surround, 3λ contact-to-gate, 3λ poly-to-poly, gate 2λ), lay out each nMOS network as one horizontal diffusion strip.

```text
NAND2 pull-down (series, no internal contact):
  surround 1 + contact 2 + 3 + gate A 2 + poly-poly 3 + gate B 2 + 3 + contact 2 + surround 1 = 19 lambda
NOR2 pull-down (parallel: contact, A, contact, B, contact; outer contacts to GND, middle to Y):
  1 + 2 + 3 + 2 + 3 + 2 + 3 + 2 + 3 + 2 + 1 = 24 lambda
```

In a 180 nm process (λ = 0.09 µm) these are 1.71 µm and 2.16 µm. The series stack is shorter because the shared internal node needs no contact; it also has less diffusion capacitance.

### Example 4: checking geometry against rules

λ = 0.09 µm. A layout has: metal1 lines 0.36 µm wide spaced 0.30 µm apart; a poly gate extending 0.12 µm past active; a contact 0.18 × 0.18 µm with 0.09 µm metal surround.

```text
Metal1 width   0.36 = 4.0 lambda  >= 4   OK
Metal1 spacing 0.30 = 3.3 lambda  <  4   VIOLATION (need >= 0.36 um)
Gate extension 0.12 = 1.3 lambda  <  2   VIOLATION (need >= 0.18 um)
Contact        0.18 = 2 lambda exactly    OK;  surround 0.09 = 1 lambda  OK
```

## Summary sheet

```text
Wafer: Czochralski ingot -> slice -> polish; p-type (often epi) start
Litho: resist -> expose (4x reduction) -> develop -> etch/implant -> strip
  positive resist: exposed dissolves;  R = k1 lambda/NA;  DOF = k2 lambda/NA^2
Flow: STI -> wells + Vt implants -> gate oxide -> poly gate -> LDD/halo -> spacers -> n+/p+ S/D
      -> anneal -> salicide -> PMD + W contacts (CMP) -> Al etch or Cu dual damascene (CMP) -> passivation
Self-aligned gate: gate masks its own channel during S/D implant
STI beats LOCOS (no bird's beak); CMP planarises oxide, W and Cu
Rules: width, spacing, enclosure, extension, exact contacts, wells; lambda (scalable) vs micron rules
DFM: antenna (diode or layer jump), density/fill, slotting, OPC-friendly shapes, double vias
Options: multi-Vt, thick-oxide I/O, SOI, strain, high-k/metal gate, Cu, low-k, MIM caps, poly resistors
Yield: Y = exp(-A D0); N = pi(d/2)^2/A - pi d/sqrt(2A); cost/good die = wafer cost/(N Y)
DRC = geometry, extraction = netlist + parasitics, LVS = connectivity match
```

## Practice problems

**P1.** Put in order: source/drain implant, STI trench fill, gate poly patterning, copper CMP, salicide formation, well implant, gate oxidation, tungsten contact fill.

**Solution.** STI trench fill → well implant → gate oxidation → gate poly patterning → source/drain implant → salicide formation → tungsten contact fill → copper CMP. (Wells may be implanted before or after STI in different flows; the gate must precede the S/D implant for self-alignment, and silicide precedes contacts.)

**P2.** Give two reasons STI replaced LOCOS.

**Solution.** (1) LOCOS oxide grows laterally under the nitride mask, forming a bird's beak that eats into active area and limits device spacing; STI trenches have near-vertical walls, allowing denser packing. (2) STI is planar after CMP, which helps the shallow depth of focus of advanced lithography; LOCOS leaves surface topography.

**P3.** What does "self-aligned" mean for the polysilicon gate, and what two benefits does it give?

**Solution.** The source/drain implant is done after the gate is patterned, and the gate blocks the implant from its own channel, so the source and drain edges are automatically aligned to the gate. Benefits: no mask-to-mask overlay error between gate and diffusion (so no need for large overlap margins), and minimal gate–source/drain overlap capacitance.

**P4.** A die of 1.0 cm² is built with D0 = 0.2 cm⁻². Compare the Poisson yield with a negative-binomial yield with α = 3. What does the difference indicate?

**Solution.** Poisson: e^(−0.2) = 0.819. Negative binomial: (1 + 0.2/3)^(−3) = (1.0667)^(−3) = 0.824. Clustering puts several defects on some dies, leaving more dies defect-free, so the clustered model predicts slightly higher yield; the difference grows for large A·D0.

**P5.** Why must copper interconnect use a damascene process with a barrier layer, whereas aluminium can be etched?

**Solution.** Copper does not form volatile compounds suitable for plasma etching, so it cannot be patterned subtractively; instead trenches are etched in the dielectric, filled with copper by electroplating and polished by CMP. Copper also diffuses quickly into silicon and oxide, where it degrades transistors, so a barrier (e.g. Ta/TaN) must surround it. Aluminium is easily plasma-etched and does not need such a barrier.

**P6.** A long metal1 wire connects a driver far away to a single small transistor gate, and the antenna check fails. Give two layout fixes and explain why they work.

**Solution.** (1) Add a small reverse-biased diode (n+ diffusion in the p-substrate) at the gate end of the wire: during processing it provides a leakage path that bleeds off plasma charge before it can stress the gate oxide. (2) Break the long run and finish it in a higher metal layer near the gate, so while metal1 is being etched the long segment is not connected to the gate; the connection is completed only when the upper layer is formed.

**P7.** In a 130 nm process with the simplified rules, how long is the diffusion strip of a NAND3 nMOS stack (no internal contacts)?

**Solution.** 1 + 2 + 3 + 2 + 3 + 2 + 3 + 2 + 3 + 2 + 1 = 24λ (surround, contact, contact-to-gate, gate A, poly-poly, gate B, poly-poly, gate C, gate-to-contact, contact, surround). λ = 0.065 µm, so the length is 24 × 0.065 = 1.56 µm.

**P8.** A die shrinks from a 90 nm to a 65 nm process with all dimensions scaled. By what factor do the area and the transistor density change?

**Solution.** Scale factor S = 90/65 = 1.385. Area scales by 1/S² = 0.52, so the same design occupies about half the area, and density rises by S² ≈ 1.92×. (Real shrinks are less ideal because pads, analogue blocks and some rules do not scale.)

## Check yourself

Which check catches a geometrically legal accidental short? LVS or connectivity analysis, not spacing DRC alone.

## Paired lab

Idealized Poisson defect yield. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/03-processing.py)
- [Rust](../examples/rust/03-processing.rs)
