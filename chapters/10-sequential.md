# 10. Sequential Circuit Design

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 10.1 State needs time assumptions

Sequential elements retain data and sample only under a clock/enable contract. Model behavior and implementation limits separately.

## 10.2 Timing static paths

For zero skew, setup requires period ≥ tCQ,max+tPath,max+tSetup; hold requires tCQ,min+tPath,min≥tHold. Add skew and uncertainty using an explicit sign convention.

## 10.3 Latches and flip-flops

A latch is transparent during one level; an edge-triggered flop can be formed with opposite-phase latch behavior. Latch transparency enables time borrowing but complicates race and hold analysis.

## 10.4 Implementation methodology

Use characterized elements, audit resets and clock enables, and define timing exceptions conservatively. Compare time borrowing benefits against verification and clock-phase costs.

## 10.5 Sequencing dynamic logic

Precharge/evaluate requirements constrain sequencing and clock phase relationships. Storage lifetime is finite when a dynamic node floats; check both maximum idle and minimum race bounds.

## 10.6 Clock-domain crossings

Metastability can be made less probable but not eliminated. A multi-flop synchronizer can suit a single-bit level; multi-bit data needs handshake, Gray coding with appropriate constraints, or asynchronous FIFO.

## 10.7 Wave pipelines

Wave pipelining admits successive data waves without intermediate registers when maximum/minimum path delays and arrival windows are tightly controlled. Variation sensitivity limits practical use.

## 10.8 Pitfalls

Increasing the period cannot fix a simple same-edge hold violation. Two independently synchronized data bits can emerge on different cycles.

## 10.9 Industrial sequencing case comparison

High-performance processor implementations illustrate that latch and flop choices depend on microarchitecture, clocks, CAD effort, and circuit family. Compare timing intent and implementation constraints rather than transplanting product-specific schemes.

## Check yourself

With tCQ,min=20 ps, tPath,min=10 ps, tHold=45 ps, what changes if you slow the clock? This zero-skew path still misses hold by 15 ps.

## Paired lab

Setup versus hold slack. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/10-sequential.py)
- [Rust](../examples/rust/10-sequential.rs)
