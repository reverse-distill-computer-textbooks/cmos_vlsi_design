# 11. Datapath Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 11.1 Arithmetic structures as reusable blocks

Choose exact width, signedness, latency, and overflow rules before mapping logic. The fastest stand-alone unit may be a poor neighbor when output placement or fanout is expensive.

## 11.2 Adding and subtracting

With p=a⊕b and g=a∧b, carry-out is g∨(p∧carry-in). Ripple is compact; prefix/carry-select alternatives reduce dependence depth. Subtract by adding a complemented operand and initial carry under a stated fixed-width convention.

## 11.3 All-one and all-zero detection

A reduction NOR detects zero and reduction AND detects all ones. Balanced trees avoid a long high-fan-in cascade; library mapping determines true delay.

## 11.4 Comparisons

Equality is an XOR reduction; magnitude can be expressed with subtract/carry or MSB-first priority. Signed magnitude order differs from unsigned when sign bits differ.

## 11.5 Counting

Synchronous counters update predicted next bits together; ripple clocks propagate stage delays. Downstream use often needs glitch-free terminal count or a registered comparator.

## 11.6 Bitwise operations

AND/OR/XOR units share outputs through selects, but that mux adds depth. Share decode logic when it reduces total path cost and verify synthesis maps the intended expression.

## 11.7 Coding structures

Priority encoders differ from one-hot encoders: priority defines behavior for several set inputs. Decoders need explicit invalid-code and enable contracts when widths do not cover every input code.

## 11.8 Shifters

A barrel shifter uses log₂N conditional shift stages for arbitrary shifts in one combinational block. Distinguish logical shift, arithmetic sign extension, and rotate; specify counts outside the word width.

## 11.9 Multiplication

Generate partial products, reduce with carry-save trees, and use a final carry-propagate addition. Booth recoding can reduce rows while complicating signs and correction bits.

## 11.10 Prefix computations

An associative combine permits balanced prefix scans. For segment generate/propagate pairs, combine a high segment with a low one as (Gh∨Ph·Gl, Ph·Pl). Prefix topology chooses between depth, wire, and fanout.

## 11.11 Pitfalls

Do not compare adders using only Boolean depth; routed wire and drive can dominate. Always compare widths, signed inputs, and arithmetic truncation identically.

## Check yourself

Does a carry-save reduction produce the final conventional sum? No; it leaves two vectors requiring a carry-propagate finish.

## Paired lab

Exhaustive four-bit parallel prefix addition. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/11-datapath.py)
- [Rust](../examples/rust/11-datapath.rs)
