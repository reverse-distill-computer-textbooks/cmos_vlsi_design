# 4. Delay

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 4.1 Timing vocabulary

Propagation delay measures an input-to-output event; transition time describes slew. Threshold conventions must match across tools, and conditioning on related inputs matters for multi-input arcs.

## 4.2 Physical transient

A node changes voltage as net current charges or discharges its capacitance. In the one-pole linear case, V(t)=VDD(1−e^(−t/RC)); 50% occurs at ln(2)RC.

## 4.3 RC path estimates

Use effective resistances and node capacitances for first-order timing. For an RC tree, Elmore's first moment sums each downstream capacitance weighted by shared path resistance; it is not always the exact 50% arrival.

## 4.4 Linearized gate delay

Separate parasitic delay from the effort contribution. Normalized logical effort gives d≈gh+p, with h=Cout/Cin and g relative to an inverter for the modeled drive criterion.

## 4.5 Paths and sizing

Multiply gate, branching, and electrical efforts to obtain path effort. With unconstrained continuous sizes and fixed stages, equal effort per stage minimizes the model's effort sum; actual discrete choices and nonuniform constraints require iteration.

## 4.6 Timing-library models

Real timing tables include input slew, effective output load, PVT, and transition sense. Gate-level timing must use the same reference units and valid interpolation range as characterization.

## 4.7 Design pitfalls

A larger driver can speed its own output edge but its extra input capacitance can slow the previous stage; compare the total path. Slowing a path for hold may consume setup margin elsewhere.

## 4.8 Historical context

Simplified normalized models reduced hand design iteration. Today they aid insight and topology selection while extracted, characterized analysis handles final signoff.

## Check yourself

For 2 kΩ and 10 fF, estimate the one-pole 50% time. RC=20 ps; t50≈13.9 ps.

## Paired lab

One-pole delay and equal logical effort. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/04-delay.py)
- [Rust](../examples/rust/04-delay.rs)
