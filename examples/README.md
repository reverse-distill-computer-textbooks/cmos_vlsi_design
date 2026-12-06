# Parallel Python and Rust labs

Run from the repository root with Python 3 and Rust (edition 2021, Rust 1.63 or later). Each program is an original, dependency-free model and includes assertions. Geometry, workloads, analog parameters, and financial examples are synthetic, not process kit values or signoff results.

```sh
python3 examples/python/04-delay.py
rustc --edition=2021 examples/rust/04-delay.rs -o /tmp/cmos-delay
/tmp/cmos-delay
sh examples/check.sh
```

Pay attention to units: one ohm-farad is one second, so rescale to ps only at display time. The first-order delay labs distinguish one-pole 50% crossing from the Elmore first moment. The simulation lab intentionally demonstrates forward Euler against a known solution; it is not a SPICE implementation. The datapath lab exhaustively checks all 256 operand pairs. The testing lab illustrates the difference between exciting a modeled fault and propagating it to an output.
