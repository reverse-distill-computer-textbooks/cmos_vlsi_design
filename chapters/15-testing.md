# 15. Testing, Debugging, and Verification

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 15.1 Questions at three stages

Verification asks whether the design meets its specification; manufacturing test screens defective instances; silicon debug explains unexpected behavior on built parts. A clean result in one stage does not settle the others.

## 15.2 Test equipment and fixtures

Fixtures supply power, clock, and stimulus and record observations under reproducible conditions. Account for pin timing, voltage, loading, and calibration so the fixture does not mask the defect.

## 15.3 Logic verification

Use directed scenarios, constrained random, coverage, assertions, and formal checks as complementary evidence. Functional coverage measures exercised cases; it does not prove absence of incorrect behavior.

## 15.4 Silicon diagnosis

Start with a reproducible signature and separate functional, timing, power, and board causes. Compare multiple units and operating points, preserving version and environmental context.

## 15.5 Manufacturing fault models

A stuck-at model fixes an internal net high or low. A detecting vector must excite a difference and propagate it to an observation. Transition and physical defects may require other models.

## 15.6 Design for testability

Scan shifts internal state in and out to improve controllability and observability; ATPG chooses vectors for a fault model. Scan adds area and creates test clock/power constraints.

## 15.7 Boundary test

Boundary scan places controllable and observable cells near I/O to test board connectivity using a serial access path. It is not the same as complete internal functional validation.

## 15.8 Small-lab testing

Have a known-good fixture, power-on sequence, quick sanity patterns, and recorded expected outputs before a lab session. Use staged checks to isolate board setup from design behavior.

## 15.9 Pitfalls

A vector that toggles a node is not sufficient unless its fault effect reaches an observation. High modeled fault coverage does not imply every real-world defect is detected.

## Check yourself

In a NAND, how can you observe an input stuck low? Drive both inputs high and test that the output is low; a stuck low at either input instead leaves output high.

## Paired lab

Stuck-at fault detection and masking. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/15-testing.py)
- [Rust](../examples/rust/15-testing.rs)

See also the [HDL appendix and scan-register RTL exercise](appendix-a-hdl.md).
