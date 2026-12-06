# 3. CMOS Processing Technology

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 3.1 Manufacturing changes circuit assumptions

Process stacks determine available devices, legal shapes, and metal resources. A schematic common to several processes still needs different layout and characterization.

## 3.2 Device and wiring fabrication

Lithography patterns features; implantation/diffusion set doping; deposition and etching create material structures. Isolation separates devices and wells establish body regions; metal and vias build routing.

## 3.3 Legal layout

Width, spacing, enclosure, and density rules encode manufacturability; LVS separately checks connectivity against the intended circuit. Scalable rules aid teaching, but actual process design kits are authoritative.

## 3.4 Process options

Extra threshold flavors, thick oxides, and additional metal layers can address different power, I/O, and routing needs. Verify voltage and design-rule requirements per device; options carry mask, area, or application trade-offs.

## 3.5 Tools informed by fabrication

Use rule decks, extraction models, library views, and process-corner data from a matching release. A clean result with the wrong stack or units is misleading.

## 3.6 Manufacturing variation and yield

Defects and parameter variation affect the number of usable dies. Bigger dies cost more per wafer and may have lower random-defect yield; redundancy and design-for-manufacturing can improve usable output.

## 3.7 Common misinterpretations

Passing DRC does not establish LVS, timing, reliability, or manufacturability beyond modeled rules. Do not transfer geometries blindly between processes with similar marketing names.

## 3.8 Historical shift

The important lesson from fabrication history is that process improvements changed preferred circuit styles as well as transistor count. Use old examples to learn dependencies, not to order current masks.

## Check yourself

Which check catches a geometrically legal accidental short? LVS or connectivity analysis, not spacing DRC alone.

## Paired lab

Idealized Poisson defect yield. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/03-processing.py)
- [Rust](../examples/rust/03-processing.rs)
