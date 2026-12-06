# 1. Introduction

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 1.1 How integration changed design

Discrete systems made assembly and interconnection expensive. Integrated fabrication made transistor count cheap relative to package pins, board wiring, and verification. That is why digital architecture and fabrication must be studied together, even when most transistors come from a library.

## 1.2 Road map from switches to systems

A transistor model supports gate reasoning, gate models support paths, and timing/power models support architecture. Work at the lowest level needed to answer a question; a switch model is fine for Boolean topology but not noise margin.

## 1.3 MOS transistor as a controlled path

Gate potential changes channel conduction. NMOS transmits a strong zero; PMOS transmits a strong one. Their complementary strengths explain both static CMOS and the use of parallel devices in transmission gates.

## 1.4 CMOS networks and logic

For NAND2, two series NMOS devices pull down only at A=B=1; parallel PMOS devices pull up otherwise. Construct a dual by exchanging series and parallel. A transmission gate is not regenerative, whereas an inverter restores logic levels. Latches retain state using feedback.

## 1.5 Translating a circuit to layout

MOS geometry involves wells, active regions, gates, contacts, and metal. A stick diagram describes adjacency/topology rather than finalized dimensions; use it to plan diffusion sharing, then verify against real design rules.

## 1.6 Partitioning across abstraction levels

Behavior says what, structure says how components connect, and physical design says where. Establish interfaces before optimizing components. A clean RTL hierarchy helps debugging even if synthesis does not preserve it physically.

## 1.7 A multicycle core as a worked architecture

A simple MIPS-style core can reuse the ALU for address generation and arithmetic in separate cycles. Reuse saves duplication but adds muxes and control states. Start with explicit cycle tables covering fetch, decode, execute, memory, and writeback.

## 1.8 Logic implementation

Specify signal widths, reset values, memory handshakes, and state transitions. RTL syntax expresses hardware concurrency; a software-looking loop may generate simultaneous logic, not repeated clock cycles.

## 1.9 Circuit choices

A Boolean gate, a library cell, and a transistor network need not have one-to-one correspondence. Use cells appropriate to physical constraints, then check loading and edge rates rather than ranking implementations by gate count.

## 1.10 Physical realization

Floorplan memories/macros first, provision power, place cells, distribute clocks, and route signals. Early estimates are iterative because placement and routing change path parasitics.

## 1.11 Establishing correctness

Simulate expected behavior, use assertions to check temporal contracts, compare netlists against intent, and run physical and timing checks. Each answers a different question; none alone makes a chip correct.

## 1.12 From fabricated die to usable device

Package design exposes I/O and power while removing heat. Test screening identifies manufactured failures; simulation checks design intent, not the condition of a particular die.

## Check yourself

Why are pull-up and pull-down networks dual? For valid stable inputs they should select opposite conductors, making output restoration possible without a persistent supply-to-ground path.

## Paired lab

CMOS NAND complementary network. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/01-introduction.py)
- [Rust](../examples/rust/01-introduction.rs)
