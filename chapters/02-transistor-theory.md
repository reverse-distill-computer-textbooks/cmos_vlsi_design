# 2. MOS Transistor Theory

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Describe accumulation, depletion and inversion in a MOS structure and compute the threshold voltage, including the body effect.
- Derive the long-channel (Shockley) I–V equations, identify the operating region of an nMOS or pMOS from its terminal voltages, and compute its current.
- Estimate gate and diffusion capacitances and explain how they depend on operating region and bias.
- Explain the main non-ideal effects (velocity saturation and the α-power model, mobility degradation, channel-length modulation, body effect, subthreshold, gate and junction leakage, temperature) and when each matters.
- Derive and interpret the inverter DC transfer characteristic: its five regions, switching threshold, beta-ratio skew and noise margins; analyse pass-transistor and ratioed (pseudo-nMOS) levels.
- Turn the I–V model into the switch-level RC model used for delay estimates.

## 2.1 Device models and their limits

Device equations connect bias to current and charge. Choose a hand model for intuition and a foundry model for design closure; fitted parameters should never be treated as universal constants.

### The MOS capacitor (nMOS: p-type body)

The gate, oxide and body form a capacitor. Sweep the gate voltage Vg with the body grounded:

| Region | Gate bias | What happens at the surface |
| --- | --- | --- |
| **Accumulation** | Vg < 0 (below flat-band) | Holes (majority carriers) are attracted and pile up under the oxide |
| **Depletion** | 0 < Vg < Vt | Holes are pushed away, leaving a layer of fixed negative acceptor ions with no mobile carriers |
| **Inversion** | Vg > Vt | The surface attracts enough electrons to become n-type: a conducting *channel* linking the n+ source and drain |

The **threshold voltage** Vt is the gate-to-source voltage at which the surface becomes inverted (conventionally when the surface potential reaches φs = 2φF, i.e. the electron density at the surface equals the hole density in the bulk). Above Vt, extra gate charge goes mainly into mobile channel electrons: channel charge per area ≈ Cox(Vgs − Vt).

Definitions used throughout:

```text
Cox    = eps_ox / tox                  gate-oxide capacitance per unit area
eps_ox = 3.9 * eps0,  eps_si = 11.7 * eps0,  eps0 = 8.854e-14 F/cm
vT     = kT/q  (about 25.9 mV at 300 K)  thermal voltage
phi_s  = 2 vT ln(NA / ni)              surface potential at inversion (ni ~ 1e10 cm^-3 in Si)
gamma  = sqrt(2 q eps_si NA) / Cox     body-effect coefficient, units V^(1/2)
Vt     = Vt0 + gamma * ( sqrt(phi_s + Vsb) - sqrt(phi_s) )      body effect
```

Vt0 is the threshold with source at the body potential (Vsb = 0). It depends on the flat-band voltage (gate work function, oxide charge), φs, the depletion charge and any threshold-adjust implant; for design it is simply a measured parameter. A reverse source-to-body voltage Vsb widens the depletion region, so more gate voltage is needed to invert: Vt rises. This **body effect** matters for stacked transistors whose sources are above ground and for pass transistors.

### Terminal conventions and regions

For nMOS the source is the lower-voltage terminal, so Vds ≥ 0. Overdrive Vov = Vgs − Vt.

| Region | Condition (nMOS) | Channel |
| --- | --- | --- |
| Cutoff | Vgs < Vt | No channel; Ids ≈ 0 (ignoring leakage) |
| Linear (triode, resistive) | Vgs > Vt and Vds < Vgs − Vt | Channel from source to drain; current rises with Vds |
| Saturation | Vgs > Vt and Vds ≥ Vgs − Vt | Channel pinches off near the drain (Vgd < Vt); current ≈ independent of Vds |

pMOS is the mirror image: holes, n-type body tied to VDD, the source is the higher-voltage terminal, and Vgs, Vds, Vt are negative. Work with magnitudes: on when Vsg > \|Vtp\|, saturated when Vsd ≥ Vsg − \|Vtp\|. Hole mobility is roughly 2–3× lower than electron mobility, so a pMOS must be about that much wider for the same current.

## 2.2 Long-channel current

For positive NMOS overdrive Vov=VGS−VT, the ideal linear region uses Id≈β(Vov VDS−VDS²/2). At VDS=Vov it joins Id≈βVov²/2 in saturation. β includes mobility, oxide capacitance per area, and W/L.

### Derivation (Shockley model)

```text
1. Channel charge: treat gate and channel as a parallel-plate capacitor of area W*L.
   The channel voltage varies from 0 (source) to Vds (drain); use its average Vds/2.
     Qchannel = Cox W L (Vgc - Vt) = Cox W L (Vgs - Vds/2 - Vt)
2. Carrier speed: lateral field E = Vds / L,  drift velocity v = mu E = mu Vds / L.
3. Transit time across the channel: t = L / v = L^2 / (mu Vds).
4. Current = charge / transit time:
     Ids = Qchannel / t = mu Cox (W/L) (Vgs - Vt - Vds/2) Vds
         = beta (Vov - Vds/2) Vds,          beta = mu Cox W / L = k' (W/L)
5. The expression peaks where d(Ids)/d(Vds) = 0, i.e. Vds = Vov = Vdsat.
   Beyond this the drain end is pinched off and the current stays at its peak:
     Idsat = (beta/2) Vov^2
```

Summary:

```text
Cutoff:      Ids = 0                              Vgs < Vt
Linear:      Ids = beta (Vgs - Vt - Vds/2) Vds    Vds < Vgs - Vt
Saturation:  Ids = (beta/2) (Vgs - Vt)^2          Vds >= Vgs - Vt
pMOS: same formulas with Vsg, Vsd, |Vtp| and beta_p = mu_p Cox W/L; current flows source -> drain.
```

At very small Vds the linear-region device is a resistor of value 1/(β Vov); this is why an "ON switch" has finite resistance.

### Switch-level RC model

For hand delay estimates (developed in Ch 4) replace each ON transistor by an **effective resistance** and each node by a lumped capacitance:

- A unit nMOS (minimum length, unit width) has resistance R; a transistor k times wider has R/k (current ∝ β ∝ W).
- A pMOS of the same width has about 2R (lower mobility; the exact factor is process-dependent, 2–3).
- Gate capacitance and (contacted) diffusion capacitance are each about C per unit width.
- k transistors in series each of width w have total resistance k·R/w; so to match a unit inverter, make each series transistor k times wider.

Sizing for "same drive as a unit inverter" (nMOS 1, pMOS 2): NAND2 nMOS 2, pMOS 2; NAND3 nMOS 3, pMOS 2; NOR2 nMOS 1, pMOS 4; NOR3 nMOS 1, pMOS 6. A unit inverter has input capacitance 3C and output diffusion capacitance 3C, so driving one identical inverter its delay ≈ R·(3C + 3C) = 6RC. R and C are fitted to simulation; they are not derived from β alone.

## 2.3 Bias-dependent capacitance

Gate area, overlap, and depletion contribute capacitance. Junction capacitance depends on reverse bias and diffusion geometry. Use differential capacitance at a bias point for small-signal work or charge change for a large swing.

### Gate capacitance

The intrinsic gate capacitance is C0 = Cox·W·L. How it divides among the other terminals depends on the region:

| Region | Cgb | Cgs | Cgd | Total Cg |
| --- | --- | --- | --- | --- |
| Cutoff | ≈ C0 (to body through depletion; falls in depletion) | 0 | 0 | ≤ C0 |
| Linear | 0 | C0/2 | C0/2 | C0 |
| Saturation | 0 | (2/3)C0 | 0 | (2/3)C0 |

In saturation the channel is pinched off at the drain, so the drain no longer couples to the gate. Add **overlap capacitance**: the gate overlaps source and drain by a small lateral diffusion, giving Cgs,ol = Cgd,ol = Cgol·W (Cgol per unit width). Fringing fields add more. For hand analysis treat the gate as a fixed capacitor Cg ≈ Cox·W·L (plus overlap), often quoted per micron of width (e.g. 1–2 fF/µm in processes of the 180–65 nm era).

### Diffusion (junction) capacitance

The source and drain are reverse-biased pn junctions to the body:

```text
Cdb = AD * Cjbd + PD * Cjbswd
  AD  = drain area, PD = drain perimeter (sidewall); the edge along the gate is often excluded
  Cj  = Cj0 / (1 + Vr/psi0)^Mj        Vr = reverse bias,  Mj = 0.5 abrupt, ~0.33 graded junction
  psi0 = vT ln(NA ND / ni^2)          built-in potential
```

Larger reverse bias widens the depletion region and lowers capacitance. Layout matters: **shared** diffusion between two series transistors and uncontacted internal nodes have smaller area than a contacted drain, so a good layout reduces Cdb. For hand estimates, contacted diffusion ≈ gate capacitance per unit width.

## 2.4 Nonideal current effects

Velocity saturation and channel-length modulation disrupt the ideal square law; body effect can raise threshold when source and body potentials differ. Weak inversion current is nonzero below threshold. Include the correct effects when comparing short-channel devices or standby modes.

**Mobility degradation.** A strong vertical field (high Vgs) pushes carriers against the oxide interface, where they scatter more: the effective mobility falls as Vgs rises, so current grows less than quadratically.

**Velocity saturation.** Drift velocity v = µE only at low lateral field. Above a critical field Ec it saturates at vsat (about 10⁷ cm/s for electrons). When Vov is not small compared with Ec·L (short channels), saturation current becomes roughly *linear* in overdrive and nearly independent of L:

```text
fully velocity-saturated limit:  Idsat ~ W Cox vsat (Vgs - Vt)
```

and the device saturates at Vdsat < Vov.

**α-power law model** (Sakurai–Newton), a fitted compromise:

```text
Idsat = Pc (beta/2) (Vgs - Vt)^alpha          saturation (Vds > Vdsat)
Vdsat = Pv (Vgs - Vt)^(alpha/2)
Ids   = Idsat * Vds / Vdsat                   linear (Vds < Vdsat)
alpha = 2 long channel ... about 1 completely velocity saturated; ~1.3 typical short channel
```

**Channel-length modulation.** In saturation the pinch-off point moves toward the source as Vds rises, shortening the effective channel: Ids = (β/2)Vov²(1 + λVds). λ (units 1/V) is larger for shorter channels. This gives a finite output resistance.

**Body effect.** Vt = Vt0 + γ(√(φs + Vsb) − √φs), see 2.1.

**Subthreshold (weak-inversion) conduction.** Below Vt the current falls exponentially, not to zero:

```text
Ids = Ids0 * exp( (Vgs - Vt) / (n vT) ) * ( 1 - exp(-Vds / vT) )
  Ids0 = current at Vgs = Vt (fitted; one common fit is beta vT^2 e^1.8)
  n    = 1.3 ... 1.7 (capacitive divider between gate oxide and depletion)
Subthreshold slope S = n vT ln10 = 60 mV/decade * n at 300 K
```

An OFF transistor (Vgs = 0) leaks I_off ≈ Ids0·10^(−Vt/S). **DIBL** (drain-induced barrier lowering): a high drain voltage lowers the source barrier, effectively Vt = Vt0 − ηVds, raising leakage exponentially. Higher Vt cuts leakage but slows the gate: the central trade-off of low-power design (Ch 5).

**Gate leakage.** Electrons tunnel through very thin oxides (direct tunnelling), a current that grows roughly exponentially as tox shrinks and with gate voltage. It became significant near 2 nm oxides and motivated **high-k** gate dielectrics, which allow a physically thicker film for the same Cox. (nMOS gate leakage in SiO₂ is larger than pMOS.)

**Junction leakage.** Reverse-biased source/drain junctions leak a small diode current I = Is(e^(VD/vT) − 1) ≈ −Is; in heavily doped junctions band-to-band tunnelling (BTBT) and gate-induced drain leakage (GIDL) add more.

**Temperature.** As T rises: mobility falls (roughly ∝ T^(−1.5)), Vt falls (about 1–2 mV/K), so ON current usually *decreases* (mobility dominates at normal VDD) and circuits get slower; subthreshold and junction leakage increase strongly. At low VDD the Vt decrease can dominate, so a circuit may get faster when hot (temperature inversion).

**Geometry dependence.** In short channels the source/drain depletion regions share the channel charge, so Vt falls as L shrinks (Vt roll-off); narrow devices shift Vt too. Process variation is captured by corners (TT, FF, SS, FS, SF for nMOS/pMOS fast or slow).

## 2.5 Static transfer and noise margins

A CMOS inverter's voltage-transfer curve relates output to input at steady state. Define VIL/VIH by the −1 slope points for the usual inverter criterion; NML=VIL−VOL and NMH=VOH−VIH. Switching threshold is not the same as noise margin.

### Inverter DC transfer characteristic

The VTC is found where the nMOS current (Vgsn = Vin, Vdsn = Vout) equals the pMOS current (Vsgp = VDD − Vin, Vsdp = VDD − Vout).

| Region | Vin range | nMOS | pMOS | Vout |
| --- | --- | --- | --- | --- |
| A | 0 ≤ Vin < Vtn | cutoff | linear | VDD |
| B | Vtn ≤ Vin < Vinv | saturation | linear | slightly below VDD, falling |
| C | Vin = Vinv | saturation | saturation | drops steeply (vertical in the ideal model) |
| D | Vinv < Vin ≤ VDD − \|Vtp\| | linear | saturation | low, falling |
| E | Vin > VDD − \|Vtp\| | linear | cutoff | 0 |

**Switching threshold** Vinv (where Vout = Vin, region C): equate saturation currents.

```text
(beta_n/2)(Vinv - Vtn)^2 = (beta_p/2)(VDD - Vinv - |Vtp|)^2
Let r = beta_p / beta_n (the beta ratio):
Vinv = ( sqrt(r) (VDD - |Vtp|) + Vtn ) / ( 1 + sqrt(r) )
```

With r = 1 and Vtn = \|Vtp\| the threshold is VDD/2. Because µn ≈ 2–3 µp, a pMOS about 2–3× wider than the nMOS gives r ≈ 1.

**Beta-ratio effects.** r > 1 (stronger pMOS, a *HI-skew* inverter) raises Vinv; r < 1 (*LO-skew*) lowers it. Vinv depends only on √r, so it is insensitive to moderate size changes; skewing is used to speed up one edge (Ch 9). Static CMOS still works for any r (ratioless); only Vinv and the noise margins shift.

### Noise margins

```text
VIL, VIH : input voltages where dVout/dVin = -1 (unity-gain points)
VOH, VOL : output voltages at those points
NML = VIL - VOL          NMH = VOH - VIH
```

Inputs between VIL and VIH are in the forbidden zone where the gate amplifies noise (gain magnitude > 1). For a symmetric long-channel inverter (βn = βp, Vtn = \|Vtp\| = Vt), differentiating the region-B current equation with dVout/dVin = −1 gives:

```text
VIL = (3 VDD + 2 Vt)/8     VOH = (7 VDD + 2 Vt)/8
VIH = (5 VDD - 2 Vt)/8     VOL = (VDD - 2 Vt)/8
NML = NMH = (VDD + 2 Vt)/4
```

Derivation sketch for VIL (region B, nMOS saturated, pMOS linear). Let x = Vin, u = VDD − Vout (pMOS Vsd), a = VDD − x − Vt (pMOS overdrive). Current equality: (x − Vt)²/2 = a·u − u²/2. Differentiate with da/dx = −1 and du/dx = +1 (because dVout/dx = −1): (x − Vt) = −u + a − u, so u = (VDD − 2x)/2. Substituting back and solving the quadratic gives x = (3VDD + 2Vt)/8. VIH follows by symmetry.

### Ratioed inverter (pseudo-nMOS)

Replace the pMOS network by a single pMOS with its gate grounded (always on). When the nMOS is on, the output settles where the weak pMOS (saturated) and the nMOS (linear) currents balance, so VOL > 0 and static current flows. The pMOS must be much weaker than the nMOS (βn/βp of about 4 or more) for an acceptable VOL; the circuit is *ratioed*. See Example 4.

### Pass-transistor levels

- An nMOS with its gate at VDD passes a 0 fully but a 1 only to VDD − Vtn, where Vtn includes the body effect because its source has risen to the output voltage (Example 3).
- Several nMOS pass transistors in **series**, all gates at VDD: the output still loses only one threshold.
- If a pass transistor's degraded output drives the **gate** of another pass transistor, the drops add: VDD − 2Vt.
- A pMOS passes 1 fully and 0 only down to \|Vtp\|. A transmission gate passes both fully.
- A degraded 1 into a static CMOS inverter leaves its pMOS slightly on, so static current flows; that is why pass-transistor logic usually ends in a restoring gate (Ch 9).

## 2.6 Model pitfalls

Avoid saying an on NMOS is an ideal short through the entire swing; its conductance changes with bias. Never extrapolate square-law current to a process or bias range for which it was not intended.

Exam traps:

- Checking only Vgs > Vt and forgetting the second condition: saturation needs Vds ≥ Vgs − Vt. Always test both and use the matching formula.
- Mixing pMOS signs: use magnitudes (Vsg, Vsd, \|Vtp\|) consistently.
- Using Vgs − Vt instead of (Vgs − Vt − Vds/2) in the linear formula; or dropping the 1/2 in Idsat = (β/2)Vov².
- Forgetting the body effect in stacked or pass transistors, where Vsb > 0.
- Assuming an OFF transistor carries zero current: subthreshold leakage is exponential in −Vt.
- Confusing Vinv (Vout = Vin) with VIL/VIH (slope −1 points) and taking VOH = VDD in the noise-margin formulas when the question defines VOH at the unity-gain point.
- Claiming current scales as 1/L for short channels; with velocity saturation it scales much less.
- Calling MOS "saturation" the same as BJT saturation: in a MOSFET it is the high-Vds, constant-current region.

## Worked examples

All examples use one illustrative long-channel process: tox = 4 nm, µn = 350 cm²/V·s, µp = 100 cm²/V·s, Vtn = \|Vtp\| = 0.45 V, VDD = 1.8 V, NA = 2×10¹⁷ cm⁻³.

### Example 1: current in each region

```text
Cox  = 3.9 * 8.854e-14 F/cm / 4e-7 cm = 8.63e-7 F/cm^2 = 8.63 fF/um^2
k'n  = mu_n Cox = 350 * 8.63e-7 = 302 uA/V^2
nMOS W/L = 2:  beta = 604 uA/V^2

(a) Vgs = 0.3 V:            Vgs < Vt -> cutoff, Ids = 0
(b) Vgs = 1.8, Vds = 0.5:   Vov = 1.35 > Vds -> linear
    Ids = 604 * (1.35 - 0.25) * 0.5 = 332 uA
(c) Vgs = 1.8, Vds = 1.8:   Vds >= Vov -> saturation
    Ids = 604/2 * 1.35^2 = 551 uA
```

Check: at Vds = Vov = 1.35 the linear formula gives 604·(1.35 − 0.675)·1.35 = 551 µA, matching (c), so the two regions join continuously. For comparison, a W = 1 µm, L = 0.18 µm nMOS would be predicted to give 302/0.18/2 × 1.35² ≈ 1530 µA, but the velocity-saturated limit W·Cox·vsat·Vov = 10⁻⁴ cm × 8.63×10⁻⁷ F/cm² × 10⁷ cm/s × 1.35 V ≈ 1.17 mA is lower: the square law overestimates short-channel current.

### Example 2: threshold with body effect

```text
phi_s = 2 * 0.02585 * ln(2e17 / 1e10) = 0.869 V
gamma = sqrt(2 * 1.602e-19 * 11.7 * 8.854e-14 * 2e17) / 8.63e-7 = 0.298 V^0.5
Vt(Vsb = 0.9) = 0.45 + 0.298 (sqrt(1.769) - sqrt(0.869)) = 0.569 V
Vt(Vsb = 1.8) = 0.45 + 0.298 (sqrt(2.669) - sqrt(0.869)) = 0.659 V
```

A source 0.9 V above the body costs about 0.12 V of threshold.

### Example 3: nMOS passing a 1, with body effect

The output settles at Vout = VDD − Vt(Vsb = Vout). Iterate from Vout = VDD − Vt0 = 1.35 V:

```text
Vt(1.35) = 0.45 + 0.298 (sqrt(2.219) - sqrt(0.869)) = 0.616  -> Vout = 1.184
Vt(1.184)= 0.599                                           -> Vout = 1.201
... converges to Vout = 1.199 V, effective Vt = 0.601 V
```

(Closed form: put s = √(φs + Vout); then s² + γs − (VDD − Vt0 + γ√φs + φs) = 0.) The output is about 0.6 V below VDD, not 0.45 V.

### Example 4: inverter VTC numbers, and pseudo-nMOS VOL

Symmetric inverter (r = 1) from the closed forms with VDD = 1.8, Vt = 0.45:

```text
VIL = (5.4 + 0.9)/8 = 0.7875 V     VOH = (12.6 + 0.9)/8 = 1.6875 V
VIH = (9.0 - 0.9)/8 = 1.0125 V     VOL = (1.8 - 0.9)/8  = 0.1125 V
NML = 0.7875 - 0.1125 = 0.675 V    NMH = 1.6875 - 1.0125 = 0.675 V    Vinv = 0.9 V
```

A numerical solution of the VTC (bisection for Vout at each Vin, then locating slope −1) reproduces these. With r = βp/βn = 0.5 (nMOS twice as strong) the same procedure gives Vinv = 0.823 V, VIL = 0.688 V, VIH = 0.911 V, VOH = 1.708 V, VOL = 0.121 V, so NML = 0.568 V and NMH = 0.797 V: moving Vinv down trades low-side margin for high-side margin.

Pseudo-nMOS with βn = 4βp, input high (Vin = VDD): pMOS saturated (Vsg = 1.8), nMOS linear.

```text
(beta_p/2)(1.35)^2 = beta_n (1.35 VOL - VOL^2/2),  beta_n = 4 beta_p
=> 2 VOL^2 - 5.4 VOL + 0.911 = 0  => VOL = 0.181 V   (VOL < 1.35, so nMOS linear: consistent)
```

### Example 5: subthreshold leakage

With n = 1.4 at 300 K, S = 1.4 × 25.85 mV × ln 10 = 83.3 mV/decade. Raising Vt by 100 mV divides I_off by 10^(100/83.3) ≈ 15.9. An ideal device (n = 1) would reach 59.5 mV/decade.

### Example 6: diffusion capacitance

Drain W = 1 µm, length 0.5 µm; Cj0 = 1 fF/µm², Cjsw0 = 0.25 fF/µm; PD counts the three non-gate edges.

```text
AD = 0.5 um^2, PD = 1 + 2*0.5 = 2 um
Zero bias:  Cdb = 0.5*1 + 2*0.25 = 1.0 fF
At Vr = 1.8 V, psi0 = 0.9 V, Mj = 0.5 (area), Mjsw = 0.33 (sidewall):
  area term     0.5 * (1 + 2)^-0.5  = 0.289 fF
  sidewall term 0.5 * (1 + 2)^-0.33 = 0.348 fF
  Cdb = 0.64 fF
```

## Summary sheet

```text
Cox = eps_ox/tox;  beta = mu Cox W/L;  Vov = Vgs - Vt
Cutoff Vgs<Vt: 0 | Linear Vds<Vov: beta(Vov - Vds/2)Vds | Sat Vds>=Vov: (beta/2)Vov^2
pMOS: magnitudes; mu_p ~ mu_n/2..3 -> pMOS ~2-3x wider for equal current
Vt = Vt0 + gamma(sqrt(phi_s+Vsb) - sqrt(phi_s));  phi_s = 2vT ln(NA/ni);  gamma = sqrt(2q eps_si NA)/Cox
Cg = Cox W L: linear Cgs=Cgd=C0/2; sat Cgs=2C0/3, Cgd=0; + overlap
Cdb = AD Cj + PD Cjsw;  Cj = Cj0/(1+Vr/psi0)^Mj
alpha-power: Idsat ~ (Vgs-Vt)^alpha, alpha ~1.3; CLM: x(1+lambda Vds); vsat: Idsat ~ W Cox vsat Vov
Subthreshold: Ids ~ Ids0 exp((Vgs-Vt)/(n vT)); S = n vT ln10 ~ 60n mV/dec; DIBL Vt = Vt0 - eta Vds
Hot: mobility down, Vt down, Ion down (usually), leakage up
Inverter regions A-E; Vinv = (sqrt(r)(VDD-|Vtp|)+Vtn)/(1+sqrt(r)), r = beta_p/beta_n
NML = VIL - VOL, NMH = VOH - VIH (VIL, VIH at slope -1); symmetric: NM = (VDD+2Vt)/4
nMOS passes VDD - Vt(body); pMOS passes |Vtp|; TG passes both; gate-driven chain loses 2Vt
RC model: unit nMOS R, pMOS 2R, width k -> R/k; C per unit width gate and diffusion; FO1 inverter ~6RC
```

## Practice problems

**P1.** For the nMOS of Example 1 (β = 604 µA/V², Vt = 0.45 V), find the region and Ids for (a) Vgs = 1.2 V, Vds = 1.0 V; (b) Vgs = 1.2 V, Vds = 0.3 V.

**Solution.** Vov = 0.75 V. (a) Vds = 1.0 ≥ 0.75: saturation, Ids = 302 × 0.75² = 170 µA. (b) Vds = 0.3 < 0.75: linear, Ids = 604 × (0.75 − 0.15) × 0.3 = 109 µA.

**P2.** A pMOS with W/L = 4 in the same process has its source at 1.8 V and gate at 0 V. Find Ids for drain voltages 1.4 V and 0 V. How much wider than an nMOS must a pMOS be for equal saturation current?

**Solution.** k'p = 100 × 8.63×10⁻⁷ = 86.3 µA/V², βp = 345 µA/V², Vsg = 1.8 V, overdrive 1.35 V. Drain at 1.4 V: Vsd = 0.4 < 1.35, linear: 345 × (1.35 − 0.2) × 0.4 = 159 µA. Drain at 0 V: Vsd = 1.8 ≥ 1.35, saturation: 345/2 × 1.35² = 315 µA. Equal current needs Wp/Wn = µn/µp = 3.5 (equal overdrive).

**P3.** A symmetric inverter has VDD = 1.0 V and Vtn = \|Vtp\| = 0.3 V. Find VIL, VIH, VOL, VOH and the noise margins.

**Solution.** VIL = (3 + 0.6)/8 = 0.45 V; VIH = (5 − 0.6)/8 = 0.55 V; VOH = (7 + 0.6)/8 = 0.95 V; VOL = (1 − 0.6)/8 = 0.05 V. NML = 0.45 − 0.05 = 0.40 V; NMH = 0.95 − 0.55 = 0.40 V, matching (VDD + 2Vt)/4 = 0.4 V.

**P4.** Same inverter but with βp = 2βn. Compute Vinv and say which noise margin improves.

**Solution.** r = 2, √r = 1.414: Vinv = (1.414 × 0.7 + 0.3)/(2.414) = 1.290/2.414 = 0.534 V. The threshold moves up, so the low-side margin NML grows and NMH shrinks.

**P5.** A transistor has n = 1.5 and DIBL coefficient η = 0.1. What is its subthreshold slope at 300 K, and by what factor does I_off grow when Vds rises from 0 to 1.0 V?

**Solution.** S = 1.5 × 25.85 mV × 2.303 = 89.3 mV/decade. DIBL lowers Vt by 0.1 × 1.0 = 0.1 V, so I_off grows by 10^(100/89.3) ≈ 13.2×. (The factor (1 − e^(−Vds/vT)) is ≈ 1 for any Vds well above 0.1 V.)

**P6.** Find the gate capacitance of a W = 1 µm, L = 0.18 µm transistor with Cox = 8.63 fF/µm², and its gate-source capacitance in saturation (ignore overlap).

**Solution.** C0 = 8.63 × 1 × 0.18 = 1.55 fF. In saturation Cgs = (2/3)C0 = 1.04 fF and Cgd = 0.

**P7.** VDD = 1.8 V, Vt = 0.45 V (ignore body effect). An nMOS pass transistor with gate at VDD passes a 1 to node X; X drives the gate of a second nMOS pass transistor whose input is at VDD. What is the second output? What if instead the two transistors are in series with both gates at VDD?

**Solution.** X = 1.8 − 0.45 = 1.35 V. The second transistor has gate 1.35 V, so its output stops at 1.35 − 0.45 = 0.9 V: two threshold drops. In series with both gates at VDD each source stops at VDD − Vt, so the output is 1.35 V: only one drop.

**P8.** With Vt0 = 0.45 V, γ = 0.3 V^½ and φs = 0.87 V, find Vt for an nMOS whose source sits 1.2 V above its body. Why does this matter in a NAND3 pull-down?

**Solution.** Vt = 0.45 + 0.3(√2.07 − √0.87) = 0.45 + 0.3(1.4387 − 0.9327) = 0.602 V. In a series stack the upper transistors' sources are above ground during switching, so their thresholds rise, their overdrive and current fall, and the stack is slower than the simple RC model predicts.

## Check yourself

At fixed VGS in the ideal long-channel model, does increasing VDS indefinitely increase saturated Id? No; first-order saturation is independent of VDS, unlike real channel-length modulation.

## Paired lab

Long-channel NMOS I–V boundary. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/02-transistor-theory.py)
- [Rust](../examples/rust/02-transistor-theory.rs)
