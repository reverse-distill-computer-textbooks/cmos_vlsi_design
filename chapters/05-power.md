# 5. Power

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 5.1 Energy, average power, peaks

Energy is integrated power; average power sets battery life and much of cooling, while short peaks can drive droop. Compare solutions doing the same useful work.

## 5.2 Activity and dynamic consumption

With α as 0→1 events per cycle, switching power is αCV²f. One charge draws CV² from the supply; half is stored then dissipated on discharge. Short-circuit currents during transitions and glitch activity are additional concerns.

## 5.3 Standby consumption

Leakage includes weak inversion, gate tunneling, and junction effects. Temperature and process corner matter; use measured or modeled mode-specific current rather than assuming one fixed leakage value.

## 5.4 Using an energy–delay objective

Reducing voltage may lower dynamic energy but slow the circuit and lengthen leakage time. Size or select voltage from feasible points, using objective units and shared constraints.

## 5.5 Architecture-level controls

Clock gates suppress unnecessary clock activity; power gates reduce leakage but require wake-up, isolation, and sometimes retention. DVFS trades throughput/latency for energy when workloads permit it.

## 5.6 Measurement traps

Switching activity depends on inputs, glitches, and duty cycle. Ask whether α counts only charging events or all toggles before using a formula with or without 1/2.

## 5.7 Historical context

Earlier voltage trends made frequency boosts affordable in different ways. Practical power analysis now treats workload, performance, and cooling as coupled budgets.

## Check yourself

At equal C, activity, and frequency, what is dynamic power at 0.8 V relative to 1 V? 0.64×, excluding voltage-driven changes in other quantities.

## Paired lab

Trace energy from charging counts. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/05-power.py)
- [Rust](../examples/rust/05-power.rs)
