# 12. Array Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 12.1 Regularity changes the optimization problem

Cells repeat many times, so a small per-cell cost multiplies; row/column peripherals can dominate small arrays. Evaluate aspect ratio, width, and port count jointly.

## 12.2 Static memory

A conventional 6T SRAM cell uses cross-coupled inverters plus access devices. Read stability and writability favor different strengths; bitline capacitance motivates precharge, small-signal sensing, and banking.

## 12.3 Dynamic memory

A DRAM cell stores charge, typically accessed by charge-sharing onto a bitline. Sense and restore contents; refresh combats leakage. Density comes with timing and peripheral constraints.

## 12.4 Read-only structures

Mask ROM can be compact for fixed data; nonvolatile technologies support different write/erase and endurance models. Synthesis from logic can win for small highly structured tables.

## 12.5 Serial-access structures

Shift registers and FIFOs favor sequential access; pointer-based RAM FIFOs avoid moving every stored bit on dequeue. Empty/full interpretation matters if read and write addresses match.

## 12.6 Content-addressed arrays

CAM compares a search key against many entries in parallel. Priority handling and match-line energy matter when several rows match; ternary matching adds don’t-care masks.

## 12.7 Programmable logic arrays

Factor logic into product and sum terms in regular fabrics. This helps common terms or regular layout; sparse logic and large fan-in can favor standard-cell factoring.

## 12.8 Robust memories

Use margin characterization, redundancy, interleaving, and ECC as appropriate. ECC covers its code’s stated error classes, not arbitrary correlation or permanent failures beyond capability.

## 12.9 Historical perspective

Memory cells, sense amplifiers, and array organization coevolved with fabrication. Compare a cell on the voltage, process, and reliability targets for which it was designed.

## Check yourself

How can a cell remain functionally correct in a standalone write test yet fail in array use? Bitline loading, supply noise, local mismatch, or half-selected behavior can alter margins.

## Paired lab

Capacity and ordering of a circular FIFO. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/12-arrays.py)
- [Rust](../examples/rust/12-arrays.rs)
