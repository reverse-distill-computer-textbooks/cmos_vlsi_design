# 2. MOS Transistor Theory

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## 2.1 Device models and their limits

Device equations connect bias to current and charge. Choose a hand model for intuition and a foundry model for design closure; fitted parameters should never be treated as universal constants.

## 2.2 Long-channel current

For positive NMOS overdrive Vov=VGS−VT, the ideal linear region uses Id≈β(Vov VDS−VDS²/2). At VDS=Vov it joins Id≈βVov²/2 in saturation. β includes mobility, oxide capacitance per area, and W/L.

## 2.3 Bias-dependent capacitance

Gate area, overlap, and depletion contribute capacitance. Junction capacitance depends on reverse bias and diffusion geometry. Use differential capacitance at a bias point for small-signal work or charge change for a large swing.

## 2.4 Nonideal current effects

Velocity saturation and channel-length modulation disrupt the ideal square law; body effect can raise threshold when source and body potentials differ. Weak inversion current is nonzero below threshold. Include the correct effects when comparing short-channel devices or standby modes.

## 2.5 Static transfer and noise margins

A CMOS inverter's voltage-transfer curve relates output to input at steady state. Define VIL/VIH by the −1 slope points for the usual inverter criterion; NML=VIL−VOL and NMH=VOH−VIH. Switching threshold is not the same as noise margin.

## 2.6 Model pitfalls

Avoid saying an on NMOS is an ideal short through the entire swing; its conductance changes with bias. Never extrapolate square-law current to a process or bias range for which it was not intended.

## Check yourself

At fixed VGS in the ideal long-channel model, does increasing VDS indefinitely increase saturated Id? No; first-order saturation is independent of VDS, unlike real channel-length modulation.

## Paired lab

Long-channel NMOS I–V boundary. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/02-transistor-theory.py)
- [Rust](../examples/rust/02-transistor-theory.rs)
