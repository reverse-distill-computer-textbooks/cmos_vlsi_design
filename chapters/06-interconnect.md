# 6. Interconnect

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 6.1 Why wires matter

Gate shrinking does not shrink every routed distance. Global clock and datapath wires can dominate delay and power, so placement, routing, and buffering are architectural parameters.

## 6.2 Models for routed conductors

Simple metal resistance is sheet resistance times squares. Capacitance includes ground and coupling terms; inductance can matter on low-loss or fast lines. Select lumped RC, distributed RC, or transmission-line models based on length and edge rate.

## 6.3 Delay, energy, and noise

Neighbor switching can change effective loading and inject glitches into an idle net. Distributed RC delay of an unbuffered uniform wire scales roughly as length squared, while switched capacitance scales roughly linearly.

## 6.4 Engineering routes

Widen wires, add spacing/supply shields, move to thicker routing layers, or insert repeaters. Wide wires reduce resistance but consume tracks and can add capacitance; repeaters burn area and switching energy.

## 6.5 Combining wires and logical effort

A wire contributes its own capacitance and resistance; lumping capacitance at one end can be too optimistic or pessimistic depending on driver and observation point. Use a tractable estimate first and extracted timing to close.

## 6.6 Pitfalls

Length alone does not predict delay; compare layer, vias, aggressors, receiver load, and route topology. Shields require integrity and are not a substitute for extraction.

## Check yourself

If a uniform unbuffered RC wire doubles in length, what happens to its intrinsic RC product? It quadruples, while real source/load contributions need not.

## Paired lab

Distributed RC wire scaling. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/06-interconnect.py)
- [Rust](../examples/rust/06-interconnect.rs)
