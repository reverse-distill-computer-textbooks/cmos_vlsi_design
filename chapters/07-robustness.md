# 7. Robustness

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 7.1 Correctness under non-nominal conditions

A robust circuit meets its contract across stated voltage, temperature, manufacturing, noise, and aging ranges. Specify yield or margin goals so signoff is measurable.

## 7.2 Sources of variation

Distinguish systematic from random, global from local, and spatially correlated mismatch from independent jitter. A chipwide process shift does not average away like independent contributions might.

## 7.3 Reliability over life

Electromigration, oxide degradation, and transistor aging can change behavior after shipment. Evaluate current density, temperature, duty cycle, and mission duration together.

## 7.4 Scaling beyond ideal assumptions

Ideal geometric scaling assumed field and voltage trends that do not transfer directly to every process generation. Wires, leakage, and variability constrain what smaller drawn features deliver.

## 7.5 Statistical analyses

Corners cover named extremes, whereas Monte Carlo explores component spread using a statistical model. Correlation matters, and a small sample says little about rare tails; do not label a simulation percentile a guaranteed yield.

## 7.6 Tolerant design

Guardbands are easy but conservative. Tracking, calibration, margins, redundancy, and adaptive voltage can recover performance when their overhead and failure modes are acceptable.

## 7.7 Pitfalls

The nominal fastest example need not be best at low voltage, and independent worst conditions may not coincide. Verify setup, hold, and electrical constraints independently.

## 7.8 Historical perspective

Reliability moved from after-the-fact testing to design-level budgeting as density and performance rose. Preserve model provenance to compare generations honestly.

## Check yourself

If process variation affects all pipeline stages coherently, may you divide its standard deviation by √N? Not as though each contribution were independent.

## Paired lab

Correlated versus independent path spread. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/07-robustness.py)
- [Rust](../examples/rust/07-robustness.rs)
