# 13. Special-Purpose Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 13.1 Shared infrastructure

Clock, I/O, supply, and cooling blocks carry constraints for many logic paths at once. Plan them early and model the interface with package and board.

## 13.2 Package and thermal network

Estimate junction temperature with an explicitly bounded thermal model. A steady-state θJA estimate differs from transient hotspot analysis and depends on board, airflow, and package.

## 13.3 Power distribution

IR drop follows resistance and current, while fast current changes through package inductance cause L·di/dt disturbance. Grid, bumps, and decoupling lower different parts of impedance.

## 13.4 Clock distribution

Clock trees or meshes balance skew, latency, and power. Analyze skew and jitter separately and allocate uncertainty for launch/capture relationships.

## 13.5 PLLs and DLLs

A PLL controls an oscillator, often generating a frequency ratio via feedback. A DLL controls an adjustable delay line for phase alignment; its ordinary structure does not synthesize an arbitrary oscillator frequency.

## 13.6 I/O interfaces

Pads, ESD structures, drive, input thresholds, slew, and voltage domains must agree with the external environment. A core-library device is not generally safe at an I/O supply voltage.

## 13.7 High-speed communication

An eye diagram shows aggregate timing and voltage opening across received patterns. Termination, equalization, jitter, and channel loss affect errors even when a short link looks good.

## 13.8 Miscellaneous useful circuits

Small support circuits often have nonobvious analog assumptions. Oscillator frequency, reset detectors, or random-source quality must be bounded under the intended supply, process, and operating modes.

## 13.9 Pitfalls

Do not combine thermal resistances or power/voltage labels without checking the physical network and units. Eye opening is an indicator, not a substitute for BER requirements and model validity.

## Check yourself

At 2 W and θJA=25 °C/W under the modeled system conditions, how far above ambient is junction temperature? About 50 °C at steady state.

## Paired lab

IR drop and steady-state thermal headroom. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/13-infrastructure.py)
- [Rust](../examples/rust/13-infrastructure.rs)
