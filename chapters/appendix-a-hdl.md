# Appendix A. Hardware description languages

This companion uses SystemVerilog to illustrate the distinction between a Boolean function, its state, the simulation schedule, and its physical implementation. The fourth edition presents both SystemVerilog and VHDL. The [official contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf) map its examples; the exercise below is original.

## A.1 Modules, simulation, and synthesis
A module gives a circuit a testable boundary: inputs describe what the environment controls, outputs describe what it observes. HDL simulation also has constructs such as delays and file I/O that do not directly describe synthesizable hardware. State beforehand whether you're writing the circuit, a model of its surroundings, or a checker.

## A.2 Combinational expressions
Bitwise AND operates in parallel across packed bits; reduction AND produces one bit; logical AND tests whether operands represent true conditions. Make width and sign explicit at arithmetic boundaries; casting a result after overflow does not restore the lost carry. Consider X and Z behavior in simulation rather than casually replacing it with 0. Use a sized constant or an all-zero literal as appropriate.

## A.3 Structural composition
Instantiation makes interfaces, fanout, and topology visible. Named connections make it harder to interchange signals of matching width. Use hierarchy to isolate a counter, decoder, or datapath; do not assume hierarchy in the RTL guarantees a corresponding physical partition after synthesis.

## A.4 Sequential elements
An edge-triggered register captures on the clock edge; a latch can pass data while enabled. Select reset and enable semantics deliberately. Counters need explicit rollover behavior, and shift registers need a test for which bit arrives first. A nonblocking assignment expresses that flops at the same edge observe the old state.

## A.5 Procedural combinational logic
Use a default assignment and cover every reachable case to avoid synthesizing a storage element by accident. Distinguish priority from mutual exclusion. Treat wildcard decoding carefully: a broad pattern can hide unintended unknown values. Blocking assignments are useful for immediate intermediate calculations within a combinational process.

## A.6 State machines
Separate transition conditions, state storage, and outputs. Decide whether each output depends solely on state or directly on inputs too. Enumerate intended reset and recovery behavior; do not assume a synthesis-selected encoding or unspecified-state behavior meets your requirements.

## A.7 Data types and signedness
Conversions can silently truncate, extend, or reinterpret bit patterns. For example, an unsigned `4'b1000` is 8, but its four-bit signed interpretation is −8. Declaring a wider destination is not a substitute for choosing explicit operand types and checking edge cases.

## A.8 Parameterized building blocks
Expose width or depth when multiple sizes share an interface. A practical minimum-width regression catches ranges like `q[W-2:0]` becoming invalid for `W=1`. Do not claim support for zero-width signals unless the design explicitly defines that case.

## A.9 Memory models
Distinguish combinational reads from registered reads and define read-during-write semantics. RAM, multiport register files, and ROM have different implementation constraints. A convenient behavioral model may synthesize to flip-flops if it does not match the target memory primitive.

## A.10 Testbenches
Drive before the active edge, sample after state settles, and assert outcomes. Test invariants across multiple sequences rather than relying on a waveform from one happy path. The included experiment checks functional parallel capture, hold, reset, and serial scan in the same DUT.

## A.11 Netlists
Gate-level simulation can show effects of technology mapping and annotated delays, but it does not replace static timing or equivalence checking. Different libraries can implement the same logic using different timing arcs and reset or test cells. Track constraints, libraries, and timing annotation together.

## A.12 Processor example in the source
Trace the book's example by asking what state exists, which datapath selects are active, and when memory or register writes commit. Compare architectural register and memory state across a short instruction trace, not just internal signals. This appendix's lab is a separate minimal scan example, not a reimplementation of that processor.

## Run it
- [Scan-register RTL](../examples/rtl/scan_register.sv)
- [SystemVerilog testbench](../examples/rtl/scan_register_tb.sv)
- [Commands and limitations](../examples/rtl/README.md)
