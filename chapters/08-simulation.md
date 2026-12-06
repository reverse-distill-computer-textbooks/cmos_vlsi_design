# 8. Circuit Simulation

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 8.1 Purpose and abstraction

Circuit simulation computes voltages and currents under an assumed model and inputs. It complements Boolean simulation, which scales well but cannot answer analog threshold or transient questions.

## 8.2 SPICE analysis choices

DC sweeps calculate static responses, transient solves time-domain behavior, and AC analysis linearizes at an operating point. Record model file, corner, temperature, load, stimulus, and analysis settings for reproducibility.

## 8.3 Device models

A compact model parameterizes terminal charge/current from process and geometry. Avoid fitting a single I–V curve and assuming correct capacitance, temperature scaling, or leakage elsewhere.

## 8.4 Characterizing devices

Sweep bias and geometry and compare predicted current/charge. Use consistent terminal and body references and include representative corners; a fitted threshold depends on its extraction convention.

## 8.5 Characterizing a cell

Measure delay, slew, and power at a matrix of input slews/output loads across arcs and corners. Include applicable input conditions and both output edges.

## 8.6 Interconnect simulation

Extract parasitics from geometry and compare reduced versus detailed networks at points of interest. Choose segment granularity by convergence of measured behavior rather than a fixed rule.

## 8.7 Pitfalls

A smaller timestep is not a substitute for a correct model, and numerical nonconvergence is not automatically evidence of oscillation in silicon. Cross-check with a circuit of known solution.

## Check yourself

Why compare a transient simulation to a one-pole RC analytic result? To isolate model, unit, and timestep mistakes before interpreting unfamiliar waveforms.

## Paired lab

Euler convergence against exact RC transient. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/08-simulation.py)
- [Rust](../examples/rust/08-simulation.rs)
