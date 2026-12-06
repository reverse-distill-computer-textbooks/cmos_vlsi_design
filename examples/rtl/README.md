# Scan-register experiment

Run from the repository root, using Icarus Verilog with SystemVerilog enabled:

```sh
iverilog -g2012 -s scan_register_tb -o /tmp/cmos-scan \
  examples/rtl/scan_register.sv examples/rtl/scan_register_tb.sv
vvp /tmp/cmos-scan
```

This tests four distinct operations: reset, functional write, hold, and serial shift. The testbench checks all 16 captured words, at the same time shifting in their complements; it also exercises a one-bit instance and reset priority. It tests logical behavior, **not** inserted scan-cell timing, stuck-at or transition-fault coverage of a mapped netlist, or coverage of physical defects. A production scan flow needs test clocks and controls, suitable standard cells, ATPG, and physical and timing checks.

**Try it:** add a second word instance to create a chain. Derive the sequence before simulating. Then explain why good observability of registers does not guarantee the ability to sensitize every combinational fault.
