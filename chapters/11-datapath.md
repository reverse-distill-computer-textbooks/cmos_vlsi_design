# 11. Datapath Subsystems

Independent notes for the fourth edition by Neil H. E. Weste and David Money Harris. The numbered sections follow the [authors’ table of contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf); section titles here are descriptive.

## Learning outcomes

After this chapter you should be able to:

- Derive full-adder logic and generate/propagate (G/P) equations, and use the group-G/P combine operator.
- Compare ripple, carry-skip, carry-lookahead, carry-select, carry-increment and prefix (tree) adders by delay order, area and wiring; work a prefix addition by hand.
- Build subtractors, comparators (equality, unsigned and signed magnitude), zero/one detectors, counters and shifters (logarithmic, barrel, funnel) and say how each handles signs.
- Construct partial products for unsigned, two's-complement (Baugh–Wooley) and radix-4 Booth multiplication, and reduce them with carry-save adders in Wallace or Dadda trees.
- Recognise other parallel-prefix problems, and outline division algorithms.

## 11.1 Arithmetic structures as reusable blocks

Choose exact width, signedness, latency, and overflow rules before mapping logic. The fastest stand-alone unit may be a poor neighbor when output placement or fanout is expensive.

Datapaths are usually laid out as a *bit-sliced* array: each bit position is a horizontal slice, and the units (adder, shifter, register file, muxes) are columns. Data runs along the slices and control signals run vertically across all bits. This regularity is why wiring tracks and the bit pitch matter as much as gate count.

**Number formats.** For an N-bit word a = a_{N−1}…a₀:

```text
unsigned:          value = sum a_i 2^i                       range 0 .. 2^N - 1
two's complement:  value = -a_{N-1} 2^(N-1) + sum_{i<N-1} a_i 2^i   range -2^(N-1) .. 2^(N-1) - 1
negation:          -a = ~a + 1      (invert every bit, add one)
sign extension:    copy the MSB into new high bits
```

## 11.2 Adding and subtracting

With p=a⊕b and g=a∧b, carry-out is g∨(p∧carry-in). Ripple is compact; prefix/carry-select alternatives reduce dependence depth. Subtract by adding a complemented operand and initial carry under a stated fixed-width convention.

### Single-bit addition

```text
half adder:  S = A xor B                   Cout = A B
full adder:  S = A xor B xor C             Cout = MAJ(A,B,C) = AB + AC + BC = AB + C(A xor B)
generate  G = A B        (this bit makes a carry by itself)
propagate P = A xor B    (this bit passes an incoming carry; A + B also works for carries)
kill      K = ~A ~B      (this bit absorbs a carry)
Cout = G + P C,   S = P xor C
```

Full-adder circuits: a direct static CMOS design; the 28-transistor *mirror adder*, whose pull-up and pull-down networks are mirror images and which computes `~Cout` first and reuses it for the sum (`S = ABC + (A + B + C)·~Cout`); transmission-gate adders; and dynamic (domino) adders. The full adder is *self-dual*: complementing all three inputs complements both outputs. A ripple chain can therefore use inverting adders on alternate bits (feed complemented signals into odd bits) and remove an inverter from each carry stage.

### Group generate and propagate

For a group of bits i down to j (i ≥ k > j):

```text
G_{i:j} = G_{i:k} + P_{i:k} G_{k-1:j}
P_{i:j} = P_{i:k} P_{k-1:j}
G_{i:i} = g_i,  P_{i:i} = p_i
```

Read G_{i:j} as "the block i..j produces a carry out on its own" and P_{i:j} as "the block passes an incoming carry straight through". The pair operator (G,P)_hi ∘ (G,P)_lo = (G_hi + P_hi G_lo, P_hi P_lo) is **associative** (not commutative), which is what allows tree evaluation. Fold the carry-in into bit 0 (g₀' = g₀ + p₀·cin). Then

```text
c_0 = cin,   c_{i+1} = G_{i:0},   s_i = p_i xor c_i,   cout = G_{N-1:0}
```

Every carry-propagate adder (CPA) is three steps: bitwise PG, a *group PG network* computing all G_{i:0}, and the sum XORs. The adders differ only in the group network.

Cell names used in prefix diagrams: a *black cell* computes both G and P; a *gray cell* computes only G (used when the result already reaches bit 0, so its P is never needed); a *buffer* just repowers.

### Carry-propagate adders

Delays below use t_pg (bitwise PG), t_AO (one AND-OR stage, the G combine), t_mux and t_xor. The constants depend on how gates are counted; the *order of growth* is what you must know. N bits split into k groups of n bits (N = n·k).

| Adder | Idea | Delay (approximate) | Growth |
|---|---|---|---|
| Ripple-carry | carry ripples bit by bit | t_pg + (N−1) t_AO + t_xor | O(N) |
| Manchester chain | dynamic pass-transistor carry chain with precharge, propagate switches, generate pull-down; buffer every ~4 bits (RC delay grows with length²) | O(N) but small constant | O(N) |
| Carry-skip (bypass) | if a whole group propagates (P_group = 1), its carry-in skips past it through a mux | t_pg + 2(n−1) t_AO + (k−1) t_mux + t_xor | O(√N) with good group sizes |
| Carry-lookahead (CLA) | compute group P,G in parallel, ripple carries group to group with one AO per group | t_pg + t_pg(n) + [(n−1)+(k−1)] t_AO + t_xor | O(√N), or O(log N) multilevel |
| Carry-select | each group computes sums for cin = 0 and cin = 1; group carry selects | t_pg + n t_AO + (k−1) t_mux (+ final select) | O(√N) with growing groups |
| Carry-increment | each group adds assuming cin = 0, then increments using the group carry (shares hardware; cheaper than select) | t_pg + [(n−1)+(k−1)] t_AO + t_xor | O(√N) |
| Tree (prefix) | log-depth group PG network | t_pg + ⌈log₂N⌉ t_AO + t_xor | O(log N) |

The critical path of a carry-skip adder: a carry generated in the first group ripples to that group's end, skips the middle groups through their muxes, and ripples through the last group. Carries *generated* inside a middle group only have to ripple to that group's end, and a carry that *enters* a fully propagating group is bypassed. Minimising 2(n−1)t_AO + (N/n − 1)t_mux over n gives

```text
n_opt = sqrt( N t_mux / (2 t_AO) )      e.g. N = 32, t_mux = t_AO  =>  n = 4, delay ~ 2*3 + 7 = 13 stages vs 31 for ripple
```

Variable group sizes do better still: small groups at the ends, larger in the middle. For carry-select, if each mux delay equals one carry stage, group sizes can grow 1, 2, 3, … so each group's sums are ready just as its select arrives; k groups cover about k²/2 bits, so delay grows as √(2N). For 32 bits, groups 1..8 cover 36 ≥ 32 bits.

### Tree (parallel-prefix) adders

All compute every G_{i:0} in a logarithmic number of levels; they trade levels, cell count, fanout and wiring tracks. For N bits and L = log₂N:

| Network | Logic levels | Cells (G/P combines) | Max fanout | Wire tracks | Character |
|---|---|---|---|---|---|
| Brent–Kung | 2L − 1 | 2N − 2 − L | 2 | 1 | fewest cells, slowest tree |
| Sklansky (divide and conquer) | L | (N/2)·L | N/2 + 1 | 1 | minimum levels, huge fanout |
| Kogge–Stone | L | N·L − N + 1 | 2 | N/2 | minimum levels and fanout; most cells and wires |
| Han–Carlson | L + 1 | (N/2)·L | 2 | N/4 | Kogge–Stone on odd bits plus one level for even bits |

For N = 16: Brent–Kung 7 levels and 26 cells; Sklansky 4 levels, 32 cells, fanout 9; Kogge–Stone 4 levels, 49 cells, 8 tracks; Han–Carlson 5 levels, 32 cells, 4 tracks. (Counts are for the prefix network only, checked by building the networks in Python.) Harris's taxonomy places these on three integer axes (l, f, t): logic levels L + l, fanout 2^f + 1 and wire tracks 2^t, with l + f + t = L − 1 across the family: Brent–Kung is (L−1, 0, 0), Sklansky (0, L−1, 0), Kogge–Stone (0, 0, L−1), Han–Carlson (1, 0, L−2). Ladner–Fischer and Knowles fill in intermediate points. *Sparse trees* compute only every 2nd or 4th carry in the tree and finish with short ripple or select blocks. They are popular because they cut cells and wires while keeping depth near L.

Which is fastest in silicon depends on wire and fanout cost, not just level count. Kogge–Stone's long wires and Sklansky's high-fanout nodes both cost real delay (re-buffering, logical effort), which is why Han–Carlson or sparse trees often win.

### Subtraction and multi-input addition

```text
A - B = A + ~B + 1      (invert B, set cin = 1)
unsigned borrow:     cout = 0 means A < B (a borrow occurred)
signed overflow:     V = c_N xor c_{N-1}    (carry into MSB differs from carry out)
                     equivalently: operands same sign, result different sign
```

An adder/subtractor puts an XOR on each B input controlled by SUB and feeds SUB as cin. To add three or more operands, use **carry-save adders** (CSA, a row of full adders with no carry chain): three inputs X, Y, Z become a sum vector S = X⊕Y⊕Z and a carry vector C = MAJ(X,Y,Z), with X + Y + Z = S + 2C. A CSA's delay is one full adder regardless of width; only the final CPA propagates carries. *Flagged prefix adders* reuse the prefix network to produce A + B and A + B + 1 together (useful for absolute difference and rounding).

## 11.3 All-one and all-zero detection

A reduction NOR detects zero and reduction AND detects all ones. Balanced trees avoid a long high-fan-in cascade; library mapping determines true delay.

For N inputs use a tree of NAND/NOR stages (for example NAND4 → NOR2 → …) of depth about log₄N, or a dynamic wide-NOR (precharged node with N parallel pull-downs), which is fast but leaky and noise-sensitive. Zero detection of a *sum* normally waits for the adder. A faster companion trick checks A + B = K directly without propagating carries. If the sum equals K, the carry into bit i must be c_i = a_i ⊕ b_i ⊕ k_i, and bit i−1 then produces carry a_{i−1}b_{i−1} + (a_{i−1}⊕b_{i−1})·~k_{i−1}. So

```text
A + B = K   <=>   for every i:  a_i xor b_i xor k_i == a_{i-1} b_{i-1} + (a_{i-1} xor b_{i-1}) ~k_{i-1}
                  (with the right-hand side = cin for i = 0)
```

Each bit is a local check followed by one AND tree, so the delay is O(log N). The identity was checked exhaustively for 4-bit A, B, K.

## 11.4 Comparisons

Equality is an XOR reduction; magnitude can be expressed with subtract/carry or MSB-first priority. Signed magnitude order differs from unsigned when sign bits differ.

```text
A == B    : AND over i of XNOR(a_i, b_i)             (or NOR of the XORs)
compute A - B = A + ~B + 1, flags C (carry out), Z (zero), N (MSB of result), V (overflow)
unsigned:  A >= B  <=>  C = 1         A < B  <=>  C = 0
signed:    A <  B  <=>  N xor V       A >= B  <=>  ~(N xor V)
```

The MSB-first alternative is itself a prefix problem: at the first bit position (from the top) where A and B differ, A > B if a_i = 1. "Greater so far" and "equal so far" signals combine associatively, so comparators can use the same trees as adders.

## 11.5 Counting

Synchronous counters update predicted next bits together; ripple clocks propagate stage delays. Downstream use often needs glitch-free terminal count or a registered comparator.

- **Binary up counter:** register plus incrementer. Incrementing is addition with B = 0, cin = 1, so g_i = 0, p_i = a_i, and the carry into bit i is the AND of all lower bits: a *prefix AND*. Bit i toggles when all lower bits are 1.
- **Ripple (asynchronous) counter:** chain of toggle flip-flops, each clocked by the previous output. Tiny, but outputs change at different times (glitchy intermediate values), so do not decode it combinationally.
- **Down counter:** decrement = add all ones; bit i toggles when all lower bits are 0. **Up/down counters** select between the two. **Loadable / modulo-M counters** reset or reload at a terminal count; register the terminal-count decode to avoid glitches.
- **Ring counter:** N-bit one-hot shift register with the output fed back, N states, needs no decode. **Johnson (twisted-ring) counter:** feeds back the inverted output, 2N states, and each state decodes with a 2-input gate. **LFSR:** shift register with XOR feedback taps on a primitive polynomial, 2^N − 1 states. Very fast (one XOR), used for pseudo-random sequences and test (BIST).
- **Gray-code counter:** one bit changes per count; used for pointers that cross clock domains (Chapter 10).

## 11.6 Bitwise operations

AND/OR/XOR units share outputs through selects, but that mux adds depth. Share decode logic when it reduces total path cost and verify synthesis maps the intended expression.

A neat universal logic unit: a 4:1 mux per bit, with a_i and b_i as the *select* lines and a 4-bit function code F₃F₂F₁F₀ as the data inputs, computes any of the 16 two-input Boolean functions; the code is just the function's truth table (for example F = 1000 gives AND, 1110 gives OR, 0110 gives XOR). An ALU then muxes between adder, logic unit and shifter outputs.

## 11.7 Coding structures

Priority encoders differ from one-hot encoders: priority defines behavior for several set inputs. Decoders need explicit invalid-code and enable contracts when widths do not cover every input code.

- **Decoder:** n inputs → 2^n one-hot outputs (each output an n-input AND of true or complemented inputs). Large decoders use predecoding (Chapter 12).
- **Encoder:** one-hot → binary (each output bit is an OR). A **priority encoder** outputs the index of the highest (or lowest) set input. It is a prefix problem: compute "no higher input set" with a prefix OR, then encode.
- **Parity:** XOR tree of depth log₂N. Even parity bit = XOR of the data bits.
- **Gray code:** g_i = b_i ⊕ b_{i+1} (g = b ⊕ (b >> 1)); back-conversion b_i = g_{N−1} ⊕ … ⊕ g_i is a prefix XOR from the MSB. Example: binary 1011 → Gray 1110; Gray 1101 → binary 1001.
- **Error-correcting codes:** Hamming SEC and SEC-DED codes are XOR trees for encoding and syndrome generation. The worked example is in Chapter 12.8.
- **XOR/XNOR circuits:** static CMOS (about 12 transistors with input inverters), transmission-gate XOR (fewer devices, needs true and complement inputs), and complementary pass-transistor logic (CPL). XORs dominate adders, parity and ECC, so their delay and input loading matter.

## 11.8 Shifters

A barrel shifter uses log₂N conditional shift stages for arbitrary shifts in one combinational block. Distinguish logical shift, arithmetic sign extension, and rotate; specify counts outside the word width.

Shift types for an N-bit A and shift amount k (0 ≤ k < N):

```text
logical right   : zeros enter at the top          arithmetic right: copies of the sign bit enter
logical left    : zeros enter at the bottom       rotate (left/right): bits shifted out re-enter
```

**Implementations.**

- *Array shifter:* an N × N grid of transmission gates; k is decoded to one-hot so each output connects to exactly one input. One gate delay, but N² switches, large diffusion load on each wire, and a decoder.
- *Logarithmic shifter:* log₂N stages of 2:1 muxes; stage j shifts by 2^j if k_j = 1. Area N·log₂N muxes, delay log₂N mux stages. This is the usual choice.
- *Barrel shifter:* strictly a *rotator* (bits wrap around); shifts are made by rotating and then masking the wrapped bits with zeros or sign bits.
- *Funnel shifter:* build a (2N−1)-bit word Z, then select the N bits Y = Z[k+N−1 : k]. One structure does every shift type by choosing what goes into Z and the offset:

```text
Shift            Z[2N-2 : N]     Z[N-1]    Z[N-2 : 0]     offset
logical right    0...0           A[N-1]    A[N-2:0]       k
arithmetic right A[N-1]...A[N-1] A[N-1]    A[N-2:0]       k
rotate right     A[N-2:0]        A[N-1]    A[N-2:0]       k
logical left     A[N-1:1]        A[0]      0...0          ~k  (= N-1-k)
rotate left      A[N-1:1]        A[0]      A[N-1:1]       ~k
```

(For the right shifts, Z[N−1:0] is simply A.) Using ~k for left shifts avoids computing N − k with an adder, because the bitwise complement of k in log₂N bits equals N−1−k. All five rows were verified exhaustively for N = 8. A funnel shifter is a logarithmic selector on a 2N−1-bit input.

## 11.9 Multiplication

Generate partial products, reduce with carry-save trees, and use a final carry-propagate addition. Booth recoding can reduce rows while complicating signs and correction bits.

**Partial products (PPs).** For unsigned Y (multiplicand, M bits) times X (multiplier, N bits), P = Σ_i x_i·Y·2^i: N rows, each the AND of Y with one multiplier bit, shifted. An unsigned **array multiplier** adds the rows with a grid of full adders (carry-save rows) and finishes with a CPA. It is regular but slow, with O(N) delay.

**Two's-complement (Baugh–Wooley).** The MSB of each operand has negative weight, so the PP bits x_{N−1}y_j and x_i y_{N−1} (i, j < N−1) are negative, and x_{N−1}y_{N−1} is positive. Modified Baugh–Wooley turns everything into positive bits: *complement* those mixed-sign PP bits (use NAND instead of AND) and add a 1 in column N and a 1 in column 2N−1. (Verified for all 4-bit × 4-bit signed pairs.)

**Radix-4 (modified) Booth encoding.** Scan the multiplier in overlapping triplets (x_{2i+1}, x_{2i}, x_{2i−1}) with x_{−1} = 0, and form the digit

```text
d_i = -2 x_{2i+1} + x_{2i} + x_{2i-1}      d_i in {-2, -1, 0, +1, +2},   X = sum d_i 4^i

x2i+1 x2i x2i-1 : 000  001  010  011  100  101  110  111
d_i             :  0   +1   +1   +2   -2   -1   -1    0
```

Each PP is d_i·Y: 0, ±Y or ±2Y, all formed by shifting and inverting. Negation is "invert and add 1": the +1 goes in as an extra bit in the LSB column of that row. The payoff is half as many PP rows (⌈N/2⌉ for signed; unsigned needs one more digit, because zero-extending the multiplier can create a final +1 digit). The cost is a Booth encoder per digit and a selector per PP bit. Each PP is a signed (M+1)-bit number. To avoid sign-extending every row to the full width, invert each row's sign bit and add one precomputed constant row. This works because a w-bit two's-complement value v equals (v with its sign bit inverted, read as unsigned) − 2^{w−1}.

**Column reduction.** Carry-save adders (3:2 counters) reduce three rows to two in one full-adder delay, independent of width.

- *Wallace tree:* reduce as aggressively as possible at every level (greedy).
- *Dadda tree:* reduce only as much as needed to hit the next height in the sequence 2, 3, 4, 6, 9, 13, 19, 28, 42, 63, … (each ⌊1.5×⌋ the previous). Same number of levels as Wallace but fewer full adders, and a wider final CPA.
- Levels needed for n rows: 3 rows → 1 level, 4 → 2, 5–6 → 3, 7–9 → 4, 10–13 → 5, 14–19 → 6, 20–28 → 7. So 8 rows (8 × 8 unsigned) need 4 levels: 8 → 6 → 4 → 3 → 2.
- *4:2 compressors* (two chained full adders with an internal lateral carry) reduce four rows to two with about 3 XOR delays instead of 4. Their regular binary-tree wiring makes layout easier.

The tree depth is O(log N), so a fast multiplier is: Booth encode, PP selection, CSA tree, then a CPA. The CPA input arrives earliest at the low and high columns and latest in the middle, so it can be tailored to that arrival profile. A **fused multiply-add** (A·B + C) inserts C as one more row in the tree, so the add costs little extra. **Serial multipliers** take one PP (or one Booth digit) per cycle with a single adder: tiny but N cycles.

**Division (companion material, brief).** *Restoring* division subtracts the divisor from the partial remainder each step and restores (adds back) if the result is negative, giving one quotient bit per step. *Non-restoring* division skips the restore: next step adds instead of subtracts, and quotient digits are ±1 and converted at the end. *SRT* division uses a redundant quotient digit set (for example {−1, 0, 1} or radix-4 {−2..2}) so each digit can be chosen from a few top bits of a carry-save remainder, with no full carry propagation per step. Iterative *Newton–Raphson* or *Goldschmidt* methods use the multiplier: to find 1/b iterate x_{k+1} = x_k(2 − b·x_k), whose relative error squares each step (quadratic convergence). Example: b = 0.75, x₀ = 1 gives 1.25, 1.328125, 1.3333130, with relative errors 6.25%, 0.39%, 0.0015% toward 4/3.

## 11.10 Prefix computations

An associative combine permits balanced prefix scans. For segment generate/propagate pairs, combine a high segment with a low one as (Gh∨Ph·Gl, Ph·Pl). Prefix topology chooses between depth, wire, and fanout.

Given inputs x₀…x_{N−1} and an associative operator ∘, a prefix computation produces y_i = x_i ∘ x_{i−1} ∘ … ∘ x₀ for every i. Any of the Brent–Kung, Sklansky, Kogge–Stone, Han–Carlson or sparse topologies applies to *any* associative ∘, with the same level/cell/wire trade-offs. Examples:

| Problem | Operator | Use |
|---|---|---|
| Carry computation | (G,P) combine | adders, comparators |
| Incrementer / decrementer | AND of lower bits (or of inverted bits) | counters, PC increment |
| Priority encoder / find-first-one | OR ("anything set below/above me") | arbiters, normalisation |
| Leading-zero count | OR prefix then encode | floating-point normalisation |
| Gray → binary | XOR | pointer conversion |
| Magnitude comparison | (greater, equal) combine | comparators |

## 11.11 Pitfalls

Do not compare adders using only Boolean depth; routed wire and drive can dominate. Always compare widths, signed inputs, and arithmetic truncation identically.

- Mixing up unsigned carry-out and signed overflow: they are different flags (C vs V).
- Forgetting that the G/P operator is not commutative: the high segment must be on the left.
- Shifting with an amount ≥ N without defining the result (hardware usually uses only log₂N bits of k).
- In Booth multiplication of *unsigned* numbers, forgetting the extra digit from zero extension.
- Treating a carry-save result as a finished number (see Check yourself 1).
- Comparing a Kogge–Stone and a Brent–Kung adder on levels alone, ignoring cell count, wiring tracks and fanout.

## Worked examples

### Example 1: 8-bit prefix addition (Kogge–Stone)

A = 1011 0101 (181), B = 0110 1011 (107), cin = 0. Bits are listed 7 down to 0.

```text
bitwise:   g = A AND B = 0010 0001        p = A XOR B = 1101 1110

Level 1 (combine with neighbour 1 away): G_i = g_i + p_i g_{i-1},  P_i = p_i p_{i-1}
  G(span 2) = 0110 0011     P(span 2) = 1001 1100
Level 2 (combine with result 2 away):
  G(span 4) = 1110 1111     P(span 4) = 0001 0000
Level 3 (combine with result 4 away):
  G(span 8) = 1111 1111     -> these are G_{i:0} for i = 7..0

carries c_i = G_{i-1:0}, c_0 = cin:  c (bits 7..0) = 1111 1110
sum s = p XOR c = 1101 1110 XOR 1111 1110 = 0010 0000
cout = G_{7:0} = 1
```

Result 1 0010 0000 = 256 + 32 = 288, and 181 + 107 = 288. ✓ Check one level by hand: at bit 1, G_{1:0} = g₁ + p₁g₀ = 0 + 1·1 = 1, which is the carry generated at bit 0 passing through bit 1. A Sklansky tree gives the same G_{i:0} values in the same three levels, with different intermediate spans. A Brent–Kung tree gets them in five levels.

### Example 2: radix-4 Booth multiplication

Multiply Y = 45 (0010 1101) by X = −57 (8-bit 1100 0111), both signed.

```text
triplets (x_{2i+1}, x_{2i}, x_{2i-1}), x_{-1} = 0:
  i=0: (x1,x0,x-1) = (1,1,0) -> d0 = -2+1+0 = -1
  i=1: (x3,x2,x1)  = (0,1,1) -> d1 =  0+1+1 = +2
  i=2: (x5,x4,x3)  = (0,0,0) -> d2 =  0
  i=3: (x7,x6,x5)  = (1,1,0) -> d3 = -2+1+0 = -1
check: -1 + 2*4 + 0*16 - 1*64 = -57  ✓

partial products (16-bit two's complement):
  d0*Y*1   =   -45  = 1111 1111 1101 0011
  d1*Y*4   =  +360  = 0000 0001 0110 1000
  d2*Y*16  =     0  = 0000 0000 0000 0000
  d3*Y*64  = -2880  = 1111 0100 1100 0000
  sum      = -2565  = 1111 0101 1111 1011
```

45 × −57 = −2565 ✓: four rows instead of eight. In hardware the −45 row is formed as ~Y plus a 1 injected in its LSB column. Instead of the long sign-extension strings of 1s shown above, each 9-bit row has its sign bit inverted and the constant 1010 1011 0000 0000 (mod 2¹⁶) is added once. Python confirms the rows with inverted signs plus that constant sum to the same −2565.

### Example 3: one carry-save step

Add 13, 11 and 7 with one CSA row:

```text
X = 001101 (13)  Y = 001011 (11)  Z = 000111 (7)
S = X xor Y xor Z      = 000001 (1)
C = MAJ(X,Y,Z)         = 001111 (15), weight 2 -> 011110 (30)
S + 2C = 1 + 30 = 31 = 13 + 11 + 7  ✓
```

No carry moved between columns; one CPA finishes the job.

## Common mistakes and exam traps

- Writing P = A + B for the *sum* (P must be XOR for s = p ⊕ c; OR is fine only for carry logic).
- Listing Kogge–Stone as "fewest cells" (it has the most) or Brent–Kung as "log N levels" (it has 2 log₂N − 1).
- Saying Sklansky has fanout 2 (its fanout doubles each level, up to N/2 + 1).
- Using cout instead of N ⊕ V for signed comparison.
- Booth digit table errors: 011 → +2 and 100 → −2, not the other way round.
- In a funnel shifter for left shifts, using offset k instead of ~k.
- Forgetting that the Dadda sequence fixes the *level count*, so 9 rows need the same 4 levels as 7 or 8.

## Cheat sheet

```text
FA: S = A^B^C, Cout = AB + C(A^B);  g = AB, p = A^B, k = ~A~B
Combine: (G,P)hi o (G,P)lo = (Ghi + Phi Glo, Phi Plo);  c_{i+1} = G_{i:0};  s_i = p_i ^ c_i
Delay order: ripple N | skip, select, increment, 1-level CLA ~sqrt N | tree log2 N
Trees (L = log2 N): BK 2L-1 levels, 2N-2-L cells | Sklansky L, (N/2)L, fanout N/2+1
                    KS L, NL-N+1, N/2 tracks      | Han-Carlson L+1, (N/2)L, N/4 tracks
Sub: A + ~B + 1;  V = c_N ^ c_{N-1};  unsigned A<B iff C=0;  signed A<B iff N^V
Funnel: Y = Z[k+N-1 : k];  left shifts use offset ~k
Booth r4: d = -2x_{2i+1} + x_{2i} + x_{2i-1} in {-2..2};  ceil(N/2) rows (signed)
CSA: X+Y+Z = S + 2C, one FA delay;  Dadda heights 2,3,4,6,9,13,19,28,42,63
Baugh-Wooley: NAND the mixed-sign PP bits, +1 at columns N and 2N-1
Gray: g = b ^ (b>>1);  b = prefix XOR of g from MSB
```

## Check yourself

**1. (Recall.)** Does a carry-save reduction produce the final conventional sum?

**Solution.** No; it leaves two vectors (sum and carry) whose sum is the answer, requiring a carry-propagate finish. That final CPA is where carries actually move between columns.

**2. (Adder delay order.)** Using the approximations in 11.2 with t_pg = t_xor = t_mux = t_AO = 1 unit, compare a 32-bit ripple adder, a carry-skip adder with 8 groups of 4 bits, and a 32-bit Kogge–Stone adder.

**Solution.** Ripple: 1 + 31 + 1 = 33 units. Carry-skip (n = 4, k = 8): 1 + 2·3 + 7 + 1 = 15 units. Kogge–Stone: 1 + log₂32 + 1 = 1 + 5 + 1 = 7 units. The tree is about 4.7× faster than ripple. Its prefix network needs 32·5 − 32 + 1 = 129 cells and 16 wire tracks, against 31 carry cells for ripple.

**3. (Prefix trade-offs.)** For a 64-bit adder give levels, cell count and the limiting cost of Brent–Kung, Sklansky, Kogge–Stone and Han–Carlson.

**Solution.** L = 6. Brent–Kung: 11 levels, 2·64 − 2 − 6 = 120 cells (limited by depth). Sklansky: 6 levels, 32·6 = 192 cells, fanout up to 33 (limited by fanout and re-buffering). Kogge–Stone: 6 levels, 64·6 − 64 + 1 = 321 cells, 32 wire tracks (limited by area, wiring, power). Han–Carlson: 7 levels, 192 cells, 16 tracks (one extra level buys half the cells and half the tracks of Kogge–Stone).

**4. (Booth, unsigned.)** Booth-encode the 8-bit *unsigned* multiplier 200 (1100 1000). How many partial products are needed?

**Solution.** Zero-extend to 10 bits (00 1100 1000) so the top triplet sees the zero sign. Triplets from i = 0: (0,0,0) → 0; (1,0,0) → −2; (0,0,1) → +1; (1,1,0) → −1; (0,0,1) → +1. Check: 0 − 2·4 + 1·16 − 1·64 + 1·256 = −8 + 16 − 64 + 256 = 200 ✓. Five partial products (⌈N/2⌉ + 1), against four for a signed 8-bit multiplier.

**5. (Signed compare and overflow.)** For 4-bit A = 0101 and B = 1101, compute A − B and decide A < B as unsigned and as signed.

**Solution.** `~B = 0010`, so `A + ~B + 1 = 0101 + 0010 + 1 = 1000` with carry out C = 0. The carry into the MSB is 1 (0101 + 0010 + 1 = 1000 in the low 3 bits overflows), so V = c₄ ⊕ c₃ = 0 ⊕ 1 = 1, and N = 1. Unsigned: C = 0 ⇒ A < B (5 < 13 ✓). Signed: N ⊕ V = 1 ⊕ 1 = 0 ⇒ A ≥ B (5 ≥ −3 ✓). The 4-bit result 1000 (−8) is wrong as a signed difference (true 8) exactly because V = 1.

**6. (Funnel shifter.)** Configure an 8-bit funnel shifter to arithmetic-shift A = 1011 0100 right by 3, and give the result.

**Solution.** Z[14:8] = 1111111 (copies of A₇ = 1), Z[7:0] = A = 10110100, offset k = 3. Y = Z[10:3]: bits Z10..Z8 = 111, Z7..Z3 = 10110, so Y = 1111 0110. As a signed number A = −76 and −76/8 = −9.5, floored to −10 = 1111 0110 ✓ (arithmetic right shift rounds toward −∞).

**7. (Multiplier tree.)** A 16 × 16 signed multiplier uses radix-4 Booth. How many PP rows result, and how many 3:2 CSA levels does a Dadda tree need? What if Booth is not used?

**Solution.** Booth gives 8 PP rows (ignoring the small extra row of negation bits, which can usually be absorbed). 8 lies in 7–9, so 4 CSA levels (8 → 6 → 4 → 3 → 2). Without Booth there are 16 rows, which lies in 14–19, so 6 levels. Booth saves two FA levels and about half the PP area, at the cost of the encoders and selectors.

**8. (Gray code.)** Convert binary 0110 to Gray, and Gray 1101 back to binary. Why does this conversion parallelise like an adder?

**Solution.** g = b ⊕ (b >> 1) = 0110 ⊕ 0011 = 0101. Back: b₃ = g₃ = 1; b₂ = 1 ⊕ 1 = 0; b₁ = 0 ⊕ 0 = 0; b₀ = 0 ⊕ 1 = 1, giving 1001. The back-conversion is a prefix XOR from the MSB. XOR is associative, so any prefix tree computes all bits in log₂N levels instead of a serial N-step chain.

## Paired lab

Exhaustive four-bit parallel prefix addition. These models use synthetic inputs; they do not replace foundry models or signoff analysis.

- [Python](../examples/python/11-datapath.py)
- [Rust](../examples/rust/11-datapath.rs)
