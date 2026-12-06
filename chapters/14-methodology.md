# 14. Design Methodology and Tools

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 14.1 Why a methodology matters

Repeatable development tracks specifications, constraints, source, outputs, and checks. Automating a stale constraint or incorrect model only makes the error reproducible.

## 14.2 Structured design

Regularity, modularity, locality, and hierarchy bound the problem. Interfaces need protocol, width, clock, reset, and timing contracts, not just port names.

## 14.3 Choosing a design method

Full custom optimizes where value justifies high design effort. Standard cells speed implementation and verification at some PPA cost; programmable fabrics trade further area/speed for field changes.

## 14.4 Implementation flows

Track specification→RTL→synthesis→placement/route→extraction→signoff. Iterate timing, power, and physical checks with controlled tool versions and constraints.

## 14.5 Economics

Separate engineering/mask cost from recurring die, package, and test cost. Volume determines amortization; yield and respin risk can dominate simplistic unit-cost estimates.

## 14.6 Interfaces in documentation

A data sheet or IP spec should state electrical limits, timing definitions, reset/mode behavior, and tested conditions. Include versioning and distinguish typical numbers from guaranteed bounds.

## 14.7 Physical design styles

Cell-based rows favor automation, arrays and datapaths exploit regularity, and custom macros optimize special constraints. Plan placement and pin geometry for hierarchical assembly.

## 14.8 Pitfalls

Treated as independent, teams can optimize interfaces into impossible system-level timing or power budgets. Require checked handoffs and explicit assumptions at each abstraction boundary.

## Check yourself

When is an expensive custom design justified? When lifetime volume, achievable PPA/value, and risk justify its greater up-front cost.

## Paired lab

Break-even manufacturing volume. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/14-methodology.py)
- [Rust](../examples/rust/14-methodology.rs)
