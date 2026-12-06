# 9. Combinational Circuit Design

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 9.1 Selecting a circuit style

Rank candidate gates by speed, load, area, switching, leakage, and margin. Logical function equivalence leaves many implementation dimensions undecided.

## 9.2 Static, ratioed, pass, and dynamic families

Complementary static logic restores levels strongly and avoids intentional DC contention. Ratioed styles trade a weaker active load for fewer devices. Pass networks economize on data muxes but require attention to restoration. Dynamic styles precharge and conditionally discharge a node.

## 9.3 Failure mechanisms

Dynamic nodes can lose state through leakage, charge sharing, or coupling. Cascaded domino generally uses noninverting stages so eval transitions are monotone; a downstream discharge cannot be undone until precharge.

## 9.4 Other choices

Hybrid families combine strengths, e.g. use a transmission-gate selection network feeding a restoring inverter. Benchmark the end-to-end path, not a handpicked primitive.

## 9.5 Silicon-on-insulator

Isolation can reduce some parasitics and change body behavior versus bulk. The device model and available body connection determine whether old assumptions about thresholds and history hold.

## 9.6 Below-threshold operation

Operation from weak inversion can reduce energy for low-throughput tasks, but current becomes very sensitive to threshold, temperature, and leakage. Ratioed margins and minimum operating voltage need explicit checking.

## 9.7 Pitfalls

Equal truth tables do not imply equal transient behavior. Account for short pulses, both edge senses, wire loads, and input ordering before selecting a style.

## 9.8 Historical perspective

Circuit families rise or recede as technology, CAD support, and power constraints change. Prefer modern process characterization over rankings based on a historic example.

## Check yourself

Why can two complementary static gates and a domino gate implement the same function but require different protocol checks? Dynamic evaluation has a precharge/evaluate timing contract.

## Paired lab

Dynamic precharge, evaluate, and restore. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/09-combinational.py)
- [Rust](../examples/rust/09-combinational.rs)
