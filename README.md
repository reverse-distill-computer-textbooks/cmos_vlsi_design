# CMOS VLSI Design: Study Notes

An independent study companion to Neil H. E. Weste and David Money Harris, [Fourth edition (2010; copyright 2011)](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf). All 15 numbered chapters and the hardware description language appendix. The models are explanatory, not a process design kit, extracted simulation, or sign-off flow.

- [Runnable Python and Rust examples](examples/README.md)
- [SystemVerilog scan-register exercise](examples/rtl/README.md)
- Serve this directory with `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/) to use the searchable reader with syntax-highlighted code. Or open the Markdown directly from the chapter list.

Use the notes to form a prediction, run the experiment in both languages, and change an input to see which assumptions matter. The original book provides the full physical or historical context.

## Contents

- [1. Introduction](chapters/01-introduction.md)
- [2. MOS Transistor Theory](chapters/02-transistor-theory.md)
- [3. CMOS Processing Technology](chapters/03-processing.md)
- [4. Delay](chapters/04-delay.md)
- [5. Power](chapters/05-power.md)
- [6. Interconnect](chapters/06-interconnect.md)
- [7. Robustness](chapters/07-robustness.md)
- [8. Circuit Simulation](chapters/08-simulation.md)
- [9. Combinational Circuit Design](chapters/09-combinational.md)
- [10. Sequential Circuit Design](chapters/10-sequential.md)
- [11. Datapath Subsystems](chapters/11-datapath.md)
- [12. Array Subsystems](chapters/12-arrays.md)
- [13. Special-Purpose Subsystems](chapters/13-infrastructure.md)
- [14. Design Methodology and Tools](chapters/14-methodology.md)
- [15. Testing, Debugging, and Verification](chapters/15-testing.md)
- [Appendix A. Hardware description languages](chapters/appendix-a-hdl.md)

The notes and experiments are original, with source attribution; the [MIT license](LICENSE) applies only to this repository’s original materials.
