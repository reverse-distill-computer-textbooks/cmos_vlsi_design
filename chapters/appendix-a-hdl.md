# Appendix A. Hardware description languages

This companion uses SystemVerilog to illustrate the distinction between a Boolean function, its state, the simulation schedule, and its physical implementation. The fourth edition presents both SystemVerilog and VHDL. The [official contents](https://pages.hmc.edu/harris/cmosvlsi/4e/cmosvlsidesign_4e_fm.pdf) map its examples; the exercise below is original.

All code in this note is original teaching code. It is written in synthesizable SystemVerilog (IEEE 1800) and VHDL (IEEE 1076, with VHDL-2008 features marked). Testbench-only constructs are labelled.

## Learning outcomes

After this appendix you should be able to:

- Write combinational logic in both languages with continuous assignments (`assign`, `<=` outside a process) and with procedural blocks (`always_comb`, `process (all)`).
- Write flip-flops, registers with reset and enable, counters and shift registers (`always_ff`, `rising_edge`). Explain blocking versus nonblocking assignment and predict the hardware each produces.
- Code Moore and Mealy finite state machines from a state diagram, and predict their output timing.
- Build hierarchy with module instantiation and `generate`, and parameterize widths (`parameter` / `generic`).
- Write a self-checking testbench, and recognise the classic synthesis gotchas: inferred latches, incomplete sensitivity lists, mixed signedness, width truncation, and simulation/synthesis mismatch.

## A.1 Modules, simulation, and synthesis
A module gives a circuit a testable boundary: inputs describe what the environment controls, outputs describe what it observes. HDL simulation also has constructs such as delays and file I/O that do not directly describe synthesizable hardware. State beforehand whether you're writing the circuit, a model of its surroundings, or a checker.

An HDL description is used two ways:

- **Simulation** executes it as an event-driven program. The whole language is available, including `#10` delays, `$display`, file reading, and `initial` blocks.
- **Synthesis** turns a *subset* of it into gates and flip-flops (Chapter 14). Delays are ignored. `initial` blocks and print statements are ignored or rejected. Loops are *unrolled into hardware*: a `for` loop that runs eight times builds eight copies of the logic. It does not iterate in time.

Write RTL in the synthesizable subset, and write testbenches with the full language.

**Example: a 3-input majority gate** (y = 1 when at least two inputs are 1).

```systemverilog
// SystemVerilog
module maj3 (input  logic a, b, c,
             output logic y);
  assign y = (a & b) | (a & c) | (b & c);
endmodule
```

```vhdl
-- VHDL
library ieee;
use ieee.std_logic_1164.all;

entity maj3 is
  port (a, b, c : in  std_logic;
        y       : out std_logic);
end entity maj3;

architecture rtl of maj3 is
begin
  y <= (a and b) or (a and c) or (b and c);
end architecture rtl;
```

In SystemVerilog the **module** holds both the interface (ports) and the body. VHDL separates the **entity** (interface) from one or more **architectures** (implementations). VHDL is case-insensitive and strongly typed. SystemVerilog is case-sensitive and converts types implicitly, which is convenient but easier to get wrong (A.7).

## A.2 Combinational expressions
Bitwise AND operates in parallel across packed bits; reduction AND produces one bit; logical AND tests whether operands represent true conditions. Make width and sign explicit at arithmetic boundaries; casting a result after overflow does not restore the lost carry. Consider X and Z behavior in simulation rather than casually replacing it with 0. Use a sized constant or an all-zero literal as appropriate.

### Operators

| Meaning | SystemVerilog | VHDL |
|---|---|---|
| Bitwise NOT, AND, OR, XOR | `~a`, `a & b`, `a \| b`, `a ^ b` | `not a`, `a and b`, `a or b`, `a xor b` (also `nand`, `nor`, `xnor`) |
| Reduction (all bits → 1 bit) | `&a`, `\|a`, `^a` (parity) | VHDL-2008: `and a`, `or a`, `xor a` |
| Logical (true/false) | `!a`, `a && b`, `a \|\| b` | on `boolean`: `not`, `and`, `or` |
| Conditional / mux | `s ? d1 : d0` | `y <= d1 when s = '1' else d0;` |
| Concatenation, replication | `{a, b}`, `{4{a}}` | `a & b`, `(others => a)` |
| Shifts | `<<`, `>>` (logical), `>>>` (arithmetic if signed) | `shift_left`, `shift_right` (numeric_std) |
| Arithmetic, compare | `+ - *`, `== != < >=` | `+ - *` on `unsigned`/`signed`; `= /= < >=` |

Notes:

- In VHDL, `and` and `or` have **equal precedence** and cannot be mixed without parentheses: `a and b or c` is a compile error. That is a deliberate safety feature.
- **Literals.** SystemVerilog uses size'base value: `4'b1010`, `8'hFF`, `12'd100`. `'0` and `'1` fill any width. VHDL uses `"1010"`, `x"FF"`, and `(others => '0')` for all zeros of any width.
- **Four-state values.** SV `logic` takes 0, 1, x (unknown) and z (high impedance). VHDL `std_logic` has nine values; the important ones are `'0' '1' 'X' 'Z'` plus `'U'` (uninitialised) and `'-'` (don't care). An x in simulation is information (an uninitialised flop, two drivers fighting). Do not hide it.
- **Tristate**: `assign y = en ? a : 'z;` and `y <= a when en = '1' else 'Z';`. On chip, tristate buses are rare; use muxes.

### Example: 4:1 multiplexer and an adder with carry

```systemverilog
module mux4 #(parameter int W = 8)
            (input  logic [W-1:0] d0, d1, d2, d3,
             input  logic [1:0]   sel,
             output logic [W-1:0] y);
  assign y = sel[1] ? (sel[0] ? d3 : d2)
                    : (sel[0] ? d1 : d0);
endmodule

module add8 (input  logic [7:0] a, b,
             input  logic       cin,
             output logic [7:0] s,
             output logic       cout);
  assign {cout, s} = a + b + cin;   // 9-bit LHS: operands are widened to 9 bits, carry kept
endmodule
```

```vhdl
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity mux4 is
  generic (W : positive := 8);
  port (d0, d1, d2, d3 : in  std_logic_vector(W-1 downto 0);
        sel            : in  std_logic_vector(1 downto 0);
        y              : out std_logic_vector(W-1 downto 0));
end entity;

architecture rtl of mux4 is
begin
  with sel select
    y <= d0 when "00",
         d1 when "01",
         d2 when "10",
         d3 when others;   -- "others" also covers 'X', 'Z', ... values of sel
end architecture;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity add8 is
  port (a, b : in  std_logic_vector(7 downto 0);
        s    : out std_logic_vector(7 downto 0);
        cout : out std_logic);
end entity;

architecture rtl of add8 is
  signal sum : unsigned(8 downto 0);
begin
  sum  <= ('0' & unsigned(a)) + ('0' & unsigned(b));  -- widen first, or the carry is lost
  s    <= std_logic_vector(sum(7 downto 0));
  cout <= sum(8);
end architecture;
```

**Width trap (SystemVerilog).** Expression width is set by context, meaning the widest operand *or the assignment target*. With `logic [8:0] y; assign y = 8'd200 + 8'd100;` the addition is done in 9 bits and y = 300. With an 8-bit target the result wraps to 300 − 256 = 44. Concatenation is self-determined, so `y = {8'd200 + 8'd100};` also gives 44, even into a 9-bit y.

## A.3 Structural composition
Instantiation makes interfaces, fanout, and topology visible. Named connections make it harder to interchange signals of matching width. Use hierarchy to isolate a counter, decoder, or datapath; do not assume hierarchy in the RTL guarantees a corresponding physical partition after synthesis.

**Example: N-bit ripple-carry adder from full adders**, using `generate` to make N copies.

```systemverilog
module fulladder (input  logic a, b, cin,
                  output logic s, cout);
  logic p;
  assign p    = a ^ b;                 // propagate
  assign s    = p ^ cin;
  assign cout = (a & b) | (p & cin);   // generate or propagate-and-carry
endmodule

module ripple #(parameter int N = 4)
              (input  logic [N-1:0] a, b,
               input  logic         cin,
               output logic [N-1:0] s,
               output logic         cout);
  logic [N:0] c;                       // c[i] = carry into bit i
  assign c[0] = cin;
  for (genvar i = 0; i < N; i++) begin : bit_slice
    fulladder fa (.a(a[i]), .b(b[i]), .cin(c[i]), .s(s[i]), .cout(c[i+1]));
  end
  assign cout = c[N];
endmodule
```

```vhdl
library ieee;
use ieee.std_logic_1164.all;

entity fulladder is
  port (a, b, cin : in  std_logic;
        s, cout   : out std_logic);
end entity;

architecture rtl of fulladder is
  signal p : std_logic;
begin
  p    <= a xor b;
  s    <= p xor cin;
  cout <= (a and b) or (p and cin);
end architecture;

library ieee;
use ieee.std_logic_1164.all;

entity ripple is
  generic (N : positive := 4);
  port (a, b : in  std_logic_vector(N-1 downto 0);
        cin  : in  std_logic;
        s    : out std_logic_vector(N-1 downto 0);
        cout : out std_logic);
end entity;

architecture structural of ripple is
  signal c : std_logic_vector(N downto 0);
begin
  c(0) <= cin;
  bit_slice: for i in 0 to N-1 generate
    fa: entity work.fulladder
      port map (a => a(i), b => b(i), cin => c(i), s => s(i), cout => c(i+1));
  end generate;
  cout <= c(N);
end architecture;
```

Always use **named port connections** (`.a(a[i])`, `a => a(i)`). Positional connection silently swaps two same-width signals if the port order changes. SystemVerilog also allows `.clk` as shorthand for `.clk(clk)`. Synthesis normally **flattens** the hierarchy for optimisation unless told to preserve it, so module boundaries are a design and verification aid, not a guaranteed physical block.

## A.4 Sequential elements
An edge-triggered register captures on the clock edge; a latch can pass data while enabled. Select reset and enable semantics deliberately. Counters need explicit rollover behavior, and shift registers need a test for which bit arrives first. A nonblocking assignment expresses that flops at the same edge observe the old state.

### Registers with reset and enable

```systemverilog
// Asynchronous active-low reset, synchronous enable
module reg_ar #(parameter int N = 8)
  (input  logic         clk, rst_n, en,
   input  logic [N-1:0] d,
   output logic [N-1:0] q);
  always_ff @(posedge clk, negedge rst_n)
    if (!rst_n)  q <= '0;
    else if (en) q <= d;      // no else: q holds (this is a flop with enable, not a latch)
endmodule

// Synchronous active-high reset: reset is just another data input sampled at the edge
module reg_sr #(parameter int N = 8)
  (input  logic clk, reset, input logic [N-1:0] d, output logic [N-1:0] q);
  always_ff @(posedge clk)
    if (reset) q <= '0;
    else       q <= d;
endmodule
```

```vhdl
-- asynchronous reset: reset is in the sensitivity list and tested before the clock edge
process (clk, rst_n) begin
  if rst_n = '0' then
    q <= (others => '0');
  elsif rising_edge(clk) then
    if en = '1' then q <= d; end if;
  end if;
end process;

-- synchronous reset: only clk in the list, reset tested inside the edge
process (clk) begin
  if rising_edge(clk) then
    if reset = '1' then q <= (others => '0');
    else                q <= d;
    end if;
  end if;
end process;
```

Inside a clocked block, a missing `else` means "hold the value". That synthesizes to a flop with a feedback mux or an enable, which is fine. In a *combinational* block the same omission creates a latch (A.5).

### Latch (only when you really mean it)

```systemverilog
always_latch
  if (g) q <= d;          // transparent while g = 1, holds while g = 0
```

```vhdl
process (all) begin       -- VHDL-2008; in VHDL-93 list (g, d)
  if g = '1' then q <= d; end if;
end process;
```

### Counter and shift register

```systemverilog
module counter #(parameter int N = 8)
  (input logic clk, reset, en, output logic [N-1:0] q);
  always_ff @(posedge clk)
    if (reset)   q <= '0;
    else if (en) q <= q + 1'b1;     // wraps from 2^N − 1 to 0 by modular arithmetic
endmodule

module shift4 (input logic clk, sin, output logic [3:0] q);
  always_ff @(posedge clk)
    q <= {q[2:0], sin};             // sin enters at q[0]; q[3] is the oldest bit
endmodule
```

```vhdl
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity counter is
  generic (N : positive := 8);
  port (clk, reset, en : in  std_logic;
        q              : out std_logic_vector(N-1 downto 0));
end entity;

architecture rtl of counter is
  signal cnt : unsigned(N-1 downto 0);   -- internal copy: a VHDL-93 out port cannot be read
begin
  process (clk) begin
    if rising_edge(clk) then
      if reset = '1' then  cnt <= (others => '0');
      elsif en = '1' then  cnt <= cnt + 1;
      end if;
    end if;
  end process;
  q <= std_logic_vector(cnt);
end architecture;
```

## A.5 Procedural combinational logic
Use a default assignment and cover every reachable case to avoid synthesizing a storage element by accident. Distinguish priority from mutual exclusion. Treat wildcard decoding carefully: a broad pattern can hide unintended unknown values. Blocking assignments are useful for immediate intermediate calculations within a combinational process.

### always_comb and process (all)

```systemverilog
// 3-to-8 decoder with enable
module dec3to8 (input logic en, input logic [2:0] a, output logic [7:0] y);
  always_comb begin
    y = '0;                       // default first: every path assigns y
    if (en) y[a] = 1'b1;
  end
endmodule

// Priority encoder: highest set bit wins (if/else and casez imply priority)
module prio4 (input logic [3:0] r, output logic [1:0] idx, output logic valid);
  always_comb begin
    valid = 1'b1;
    casez (r)
      4'b1???: idx = 2'd3;
      4'b01??: idx = 2'd2;
      4'b001?: idx = 2'd1;
      4'b0001: idx = 2'd0;
      default: begin idx = 2'd0; valid = 1'b0; end
    endcase
  end
endmodule
```

```vhdl
process (all) begin               -- VHDL-2008 "all"; VHDL-93 must list every input read
  y <= (others => '0');
  if en = '1' then
    y(to_integer(unsigned(a))) <= '1';
  end if;
end process;
```

`always_comb` (unlike Verilog-2001 `always @(...)`) works out its own sensitivity, runs once at time zero, and lets tools warn if the logic is not truly combinational. `unique case` tells the tool that the cases are mutually exclusive and complete, and checks it in simulation. `priority case` states that order matters. In VHDL a signal assigned in a process takes the **last** value assigned to it, so a default at the top followed by overrides is the standard idiom.

### Blocking (=) versus nonblocking (<=)

In SystemVerilog:

- **Blocking `=`** updates the variable *immediately*, so the next statement sees the new value, like software.
- **Nonblocking `<=`** evaluates the right-hand side now but updates *at the end of the time step*, after every block triggered by the same edge has read the old values. That is exactly how a bank of flip-flops behaves.

(VHDL signals assigned with `<=` always behave like nonblocking. VHDL `variable`s with `:=` behave like blocking.)

**Rule:** use `<=` in `always_ff` (sequential), and `=` in `always_comb` (combinational). Never assign the same variable from two blocks.

**Pitfall 1: blocking assignments in a shift register.**

```systemverilog
always_ff @(posedge clk) begin   // WRONG
  q1 = d;
  q2 = q1;     // reads the NEW q1, i.e. d
  q3 = q2;     // also d
end            // all three registers load d: one flop's worth of delay, not three
```

With `q1 <= d; q2 <= q1; q3 <= q2;` each register gets the *old* value of its predecessor, giving a true 3-stage shift register. (With blocking, writing the statements in reverse order would happen to work, but correctness should not depend on statement order.)

**Pitfall 2: race between blocks.**

```systemverilog
always_ff @(posedge clk) a = b;   // WRONG: blocking in two blocks on the same edge
always_ff @(posedge clk) b = a;
```

The simulator may run either block first, so both registers end up equal to the old a, or both equal to the old b. The result depends on the simulator, and synthesis produces a swap. With `<=` both blocks read the old values and a and b swap every cycle, in simulation and in hardware.

**Pitfall 3: nonblocking in combinational logic with an explicit sensitivity list.**

```systemverilog
always @(a, b, c) begin   // WRONG on two counts
  p <= a & b;
  y <= p | c;              // uses the OLD p; p is not in the list, so y is not re-evaluated
end
```

After a changes, p updates at the end of the time step, but the block does not rerun, so y stays stale until a, b or c changes again. Synthesis ignores the sensitivity list and builds y = ab + c, so simulation and hardware disagree. Fix: `always_comb begin p = a & b; y = p | c; end`.

### Inferred latches and incomplete sensitivity lists

```systemverilog
always_comb begin            // WRONG: latch on y
  case (sel)                 // sel is 2 bits
    2'b00: y = a;
    2'b01: y = b;
    2'b10: y = c;
  endcase                    // sel = 2'b11 assigns nothing → y must remember → latch
end
```

Fix: add `default: y = 'x;` (don't care, letting synthesis optimise) or `default: y = '0;`, or put `y = '0;` before the case. The same applies to an `if` without an `else`, and to any output assigned in only some branches of a multi-output block.

```verilog
always @(a)                  // Verilog-2001 style, WRONG: b missing
  y = a & b;
```

Simulation updates y only when a changes. Hardware is a plain AND gate. Use `always_comb`, `always @*`, or VHDL-2008 `process (all)`.

## A.6 State machines
Separate transition conditions, state storage, and outputs. Decide whether each output depends solely on state or directly on inputs too. Enumerate intended reset and recovery behavior; do not assume a synthesis-selected encoding or unspecified-state behavior meets your requirements.

A finite state machine (FSM) has three parts: a **state register**, **next-state logic** f(state, inputs), and **output logic**.

- **Moore** machine: output = g(state). Outputs change only after a clock edge, so they are glitch-free if registered, and they take effect one cycle later.
- **Mealy** machine: output = g(state, inputs). It often needs fewer states and reacts in the same cycle, but an input glitch passes straight to the output, and a Mealy output feeding another Mealy machine can form a long combinational path.

### Worked example: overlapping "101" detector

Input x arrives one bit per clock. Raise y when the last three bits were 1, 0, 1 (overlaps allowed, so 10101 contains two matches).

```text
Moore (4 states; y = 1 in S3)            Mealy (3 states; y = 1 on the S2 --x=1--> arc)
state  meaning     x=0   x=1   y          state  meaning     x=0       x=1
S0     no prefix   S0    S1    0          S0     no prefix   S0 / 0    S1 / 0
S1     saw "1"     S2    S1    0          S1     saw "1"     S2 / 0    S1 / 0
S2     saw "10"    S0    S3    0          S2     saw "10"    S0 / 0    S1 / 1
S3     saw "101"   S2    S1    1
```

Overlap is handled by where S3 goes: after "101", an input 0 leaves the suffix "10" (go to S2), and a 1 leaves "1" (go to S1). In the Mealy machine the final 1 both produces y = 1 and is the start of a new "1" prefix, so it goes to S1.

```systemverilog
module det101_moore (input  logic clk, reset, x,
                     output logic y);
  typedef enum logic [1:0] {S0, S1, S2, S3} state_t;
  state_t state, nextstate;

  always_ff @(posedge clk)                 // state register
    if (reset) state <= S0;
    else       state <= nextstate;

  always_comb                              // next-state logic
    case (state)
      S0:      nextstate = x ? S1 : S0;
      S1:      nextstate = x ? S1 : S2;
      S2:      nextstate = x ? S3 : S0;
      S3:      nextstate = x ? S1 : S2;
      default: nextstate = S0;
    endcase

  assign y = (state == S3);                // output depends on state only
endmodule

module det101_mealy (input  logic clk, reset, x,
                     output logic y);
  typedef enum logic [1:0] {S0, S1, S2} state_t;
  state_t state, nextstate;

  always_ff @(posedge clk)
    if (reset) state <= S0;
    else       state <= nextstate;

  always_comb
    case (state)
      S0:      nextstate = x ? S1 : S0;
      S1:      nextstate = x ? S1 : S2;
      S2:      nextstate = x ? S1 : S0;
      default: nextstate = S0;             // also catches the unused encoding 2'b11
    endcase

  assign y = (state == S2) & x;            // output depends on state AND input
endmodule
```

```vhdl
library ieee;
use ieee.std_logic_1164.all;

entity det101_moore is
  port (clk, reset, x : in  std_logic;
        y             : out std_logic);
end entity;

architecture rtl of det101_moore is
  type state_t is (S0, S1, S2, S3);
  signal state, nextstate : state_t;
begin
  process (clk) begin                       -- state register
    if rising_edge(clk) then
      if reset = '1' then state <= S0;
      else                state <= nextstate;
      end if;
    end if;
  end process;

  process (all) begin                       -- next-state logic (VHDL-2008 "all")
    case state is
      when S0 => if x = '1' then nextstate <= S1; else nextstate <= S0; end if;
      when S1 => if x = '1' then nextstate <= S1; else nextstate <= S2; end if;
      when S2 => if x = '1' then nextstate <= S3; else nextstate <= S0; end if;
      when S3 => if x = '1' then nextstate <= S1; else nextstate <= S2; end if;
    end case;
  end process;

  y <= '1' when state = S3 else '0';        -- Moore output
end architecture;
```

**Trace** (checked with a Python model of both machines). Bit i is applied during clock cycle i and consumed at the rising edge that ends the cycle.

```text
cycle i        0 1 2 3 4 5 6 7 8 9 10 11 12
x              0 1 1 0 1 0 1 0 0 1 0  1  1
Mealy y (i)    0 0 0 0 1 0 1 0 0 0 0  1  0      ← high during the cycle the final 1 is present
Moore y (i+1)  0 0 0 0 1 0 1 0 0 0 0  1  0      ← same pattern, but one cycle LATER
```

The Mealy machine flags the match combinationally while the last 1 is on its input. The Moore machine flags it in the next cycle, after the edge moves it into S3. Practical points: always give the FSM a defined **reset state**, cover unused encodings with a `default` (or VHDL `when others` if the type has unused values) that returns to a safe state, and let the tool choose the encoding (binary, one-hot, Gray) unless an interface needs a specific one.

## A.7 Data types and signedness
Conversions can silently truncate, extend, or reinterpret bit patterns. For example, an unsigned `4'b1000` is 8, but its four-bit signed interpretation is −8. Declaring a wider destination is not a substitute for choosing explicit operand types and checking edge cases.

**SystemVerilog.**

- `logic` is the 4-state type for both variables and nets in new code. Older Verilog uses `wire` for continuous assignments and `reg` for procedural ones; `reg` does *not* imply a register. `bit` and `int` are 2-state (no x), so they suit testbenches but can hide x problems in RTL.
- Vectors are unsigned unless declared `signed`. `$signed()` and `$unsigned()` reinterpret.
- Widening: an unsigned value is zero-extended and a signed value is sign-extended. `logic [3:0] u = 4'b1000;` widened to 8 bits gives `0000_1000` (8). `logic signed [3:0] s = 4'b1000;` gives `1111_1000` (−8).
- **Mixed signedness trap**: if *any* operand is unsigned, the whole expression is evaluated unsigned. With `logic signed [7:0] a = -8'sd3; logic [7:0] b = 8'd1;`, the comparison `a < b` is **false**, because a is treated as 253. Make both operands signed (`$signed(b)`, or declare b signed) before comparing.
- `>>>` is an arithmetic (sign-filling) shift only on a signed operand.

**VHDL.**

- `std_logic_vector` is just a bag of bits with no numeric meaning. For arithmetic, use `unsigned` or `signed` from **`ieee.numeric_std`**. Avoid the non-standard `std_logic_arith` and `std_logic_unsigned` packages.
- Conversions are explicit (strong typing):

```vhdl
u   <= unsigned(slv);                 -- reinterpret bits (same width)
slv <= std_logic_vector(u);
i   := to_integer(u);                 -- for array indexing
u   <= to_unsigned(i, 8);             -- integer → 8-bit unsigned
s16 <= resize(s8, 16);                -- sign-extends a signed; zero-extends an unsigned
```

- `integer` signals synthesize to 32 bits unless constrained: `signal k : integer range 0 to 15;` gives 4 bits.

## A.8 Parameterized building blocks
Expose width or depth when multiple sizes share an interface. A practical minimum-width regression catches ranges like `q[W-2:0]` becoming invalid for `W=1`. Do not claim support for zero-width signals unless the design explicitly defines that case.

```systemverilog
// Parameterized N-bit up/down counter with load
module updown #(parameter int N = 8)
  (input  logic         clk, reset, load, up,
   input  logic [N-1:0] d,
   output logic [N-1:0] q);
  always_ff @(posedge clk)
    if      (reset) q <= '0;
    else if (load)  q <= d;
    else if (up)    q <= q + 1'b1;
    else            q <= q - 1'b1;
endmodule

// Instantiation with a parameter override
updown #(.N(12)) addr_ctr (.clk, .reset, .load(ld), .up(1'b1), .d(start), .q(addr));
```

```vhdl
entity updown is
  generic (N : positive := 8);
  port (clk, reset, load, up : in  std_logic;
        d                    : in  std_logic_vector(N-1 downto 0);
        q                    : out std_logic_vector(N-1 downto 0));
end entity;
-- instantiation:
-- addr_ctr: entity work.updown generic map (N => 12)
--   port map (clk => clk, reset => reset, load => ld, up => '1', d => start, q => addr);
```

Guidelines:

- Derive dependent sizes rather than passing them separately, for example `localparam int AW = $clog2(DEPTH);`.
- Write the code so the smallest legal value works. `q[W-2:0]` is an illegal range when W = 1, and a `generate if` or a whole-word shift avoids it (the repository's scan register shifts the whole word for this reason).
- Test at least the minimum, a typical, and an odd value of each parameter.
- Use `generate` (`for` / `if`) to vary structure, not just width.

## A.9 Memory models
Distinguish combinational reads from registered reads and define read-during-write semantics. RAM, multiport register files, and ROM have different implementation constraints. A convenient behavioral model may synthesize to flip-flops if it does not match the target memory primitive.

```systemverilog
// Single-port RAM, synchronous write and synchronous read ("read-first")
module spram #(parameter int AW = 6, DW = 16)
  (input  logic          clk, we,
   input  logic [AW-1:0] addr,
   input  logic [DW-1:0] wdata,
   output logic [DW-1:0] rdata);
  logic [DW-1:0] mem [0:(1<<AW)-1];
  always_ff @(posedge clk) begin
    if (we) mem[addr] <= wdata;
    rdata <= mem[addr];        // nonblocking: returns the OLD contents when writing the same address
  end
endmodule

// Register file: two combinational read ports, one synchronous write port
module rfile #(parameter int NREG = 16, W = 16)
  (input  logic                    clk, wen,
   input  logic [$clog2(NREG)-1:0] rsel_a, rsel_b, wsel,
   input  logic [W-1:0]            wval,
   output logic [W-1:0]            ra, rb);
  logic [W-1:0] regs [NREG];
  always_ff @(posedge clk)
    if (wen) regs[wsel] <= wval;
  assign ra = regs[rsel_a];
  assign rb = regs[rsel_b];
endmodule
```

```vhdl
architecture rtl of spram is
  type mem_t is array (0 to 2**AW - 1) of std_logic_vector(DW-1 downto 0);
  signal mem : mem_t;
begin
  process (clk) begin
    if rising_edge(clk) then
      if we = '1' then mem(to_integer(unsigned(addr))) <= wdata; end if;
      rdata <= mem(to_integer(unsigned(addr)));
    end if;
  end process;
end architecture;
```

A memory compiler's SRAM macro (Chapter 12) usually has a *registered* read with a defined read-during-write behaviour. A model with an asynchronous read may map to flip-flops plus big muxes instead, which is fine for a small register file but disastrous for a large memory. In ASIC flows, instantiate the compiled macro directly and keep the behavioural model for simulation. A ROM can be a `case` statement (which synthesizes to logic) or a memory initialised with `$readmemh` (simulation, and FPGA block RAM).

## A.10 Testbenches
Drive before the active edge, sample after state settles, and assert outcomes. Test invariants across multiple sequences rather than relying on a waveform from one happy path. The included experiment checks functional parallel capture, hold, reset, and serial scan in the same DUT.

A testbench is a module with no ports. It instantiates the device under test (DUT), generates stimulus, and **checks** results automatically.

```systemverilog
// Exhaustive self-checking test of maj3 (testbench only: not synthesizable)
module maj3_tb;
  logic a, b, c, y;
  int   errors;
  maj3 dut (.a, .b, .c, .y);
  initial begin
    errors = 0;
    for (int i = 0; i < 8; i++) begin
      {a, b, c} = i[2:0];
      #10;                                   // let the logic settle
      if (y !== ((a + b + c) >= 2)) begin    // reference model; !== also catches x/z
        $display("FAIL abc=%b%b%b y=%b", a, b, c, y);
        errors++;
      end
    end
    $display("maj3: %0d errors", errors);    // expected: "maj3: 0 errors"
    $finish;
  end
endmodule

// Clocked test of the Mealy "101" detector against the traced expectation
module det101_tb;
  logic clk = 0, reset, x, y;
  logic [12:0] xin  = 13'b0110101001011;     // bit 12 applied first
  logic [12:0] yexp = 13'b0000101000010;     // Mealy y during the same cycle
  det101_mealy dut (.clk, .reset, .x, .y);

  always #5 clk = ~clk;                      // 10 ns clock

  initial begin
    reset = 1; x = 0;
    @(negedge clk) reset = 0;                // change inputs on the falling edge,
    for (int i = 12; i >= 0; i--) begin      // away from the active rising edge
      x = xin[i];
      #1;                                    // Mealy output settles after x changes
      if (y !== yexp[i]) $error("cycle %0d: y=%b, expected %b", 12-i, y, yexp[i]);
      @(negedge clk);
    end
    $display("det101 test done");
    $finish;
  end
endmodule
```

Good practice:

- **Change inputs away from the active edge** (on the falling edge, or a little after the rising edge), and **check outputs just before the next active edge**. Driving and sampling on the same edge as the DUT invites races.
- Compare with `!==` (4-state inequality), so that an x output fails instead of slipping through.
- Use a **reference model** (an expression, a task, or a file of expected vectors read with `$readmemb`) rather than eyeballing waveforms.
- Cover reset in the middle of operation, back-to-back events, and boundary values. Finish with a pass/fail summary so regressions can run unattended (Chapter 15).
- A VHDL testbench follows the same pattern: an entity with no ports, a clock process (`clk <= not clk after 5 ns;`), a stimulus process, and `assert y = expected report "mismatch" severity error;`.

## A.11 Netlists
Gate-level simulation can show effects of technology mapping and annotated delays, but it does not replace static timing or equivalence checking. Different libraries can implement the same logic using different timing arcs and reset or test cells. Track constraints, libraries, and timing annotation together.

Synthesis outputs a **structural netlist**: instances of library cells joined by wires, written in Verilog. For maj3 mapped to NAND gates (De Morgan: ab + ac + bc = NAND(NAND(a,b), NAND(a,c), NAND(b,c))):

```systemverilog
// cell names are those of a hypothetical library
module maj3_netlist (input logic a, b, c, output logic y);
  logic n_ab, n_ac, n_bc;
  NAND2X1 u1 (.A(a),    .B(b),    .Y(n_ab));
  NAND2X1 u2 (.A(a),    .B(c),    .Y(n_ac));
  NAND2X1 u3 (.A(b),    .B(c),    .Y(n_bc));
  NAND3X1 u4 (.A(n_ab), .B(n_ac), .C(n_bc), .Y(y));
endmodule
```

- **Gate-level simulation** uses the library's simulation models, optionally with delays back-annotated from an SDF file after place and route. It catches reset and initialisation problems, x-propagation differences, and scan-chain errors. It is slow, and it covers only the vectors you run.
- **Equivalence checking** proves the netlist matches the RTL for *all* inputs. **Static timing analysis** checks all paths without vectors (Chapters 10 and 14). Together these replace most gate-level simulation.

## A.12 Processor example in the source
Trace the book's example by asking what state exists, which datapath selects are active, and when memory or register writes commit. Compare architectural register and memory state across a short instruction trace, not just internal signals. This appendix's lab is a separate minimal scan example, not a reimplementation of that processor.

The usual way to write a processor, or any large design, in HDL is to split it into a **datapath** and a **controller**:

- **Datapath**: structural composition of parameterized blocks (register file, ALU, muxes, program counter register, memory interface, A.3–A.9). It contains no decision-making, only select and enable inputs.
- **Controller**: an FSM (A.6) for a multicycle design, or combinational decode for a single-cycle design. It turns the opcode and status flags into datapath controls.
- **Top level**: instantiates both and the memories.
- **Testbench**: loads a short program into instruction memory (`$readmemh`), runs until a known store, and checks *architectural* results (a register value, or memory written at a given address) against a hand-computed or instruction-set-simulator answer.

When reading the book's processor code, list for each instruction which mux selects and write enables are asserted in each cycle, and confirm when each register-file or memory write takes effect (at the clock edge that ends the cycle).

## Common mistakes and synthesis gotchas

1. **Inferred latch**: a combinational block that does not assign every output on every path (missing `else` or `default`). Fix: put defaults at the top of the block.
2. **Incomplete sensitivity list** (`always @(a)` or a VHDL-93 process missing a signal): simulation disagrees with the synthesized gates. Use `always_comb` or `process (all)`.
3. **Blocking in sequential logic / nonblocking in combinational logic**: collapsed pipelines, races, stale values (A.5).
4. **Multiple drivers**: the same signal assigned in two `always` blocks, or by an `assign` and a block. This gives x in simulation and an error or a short in synthesis.
5. **Simulation-only constructs in RTL**: `#delay`, `initial` (ASIC flows ignore initial values, so registers need a reset), `$display`, real numbers.
6. **Width and sign errors**: lost carries, unintended truncation, signed/unsigned mixing (A.2, A.7). Read the synthesis warnings about width mismatch.
7. **X-optimism**: `if (sel)` with sel = x takes the `else` branch in simulation, while the hardware could go either way. Reset all control state, and check that x-producing paths are intentional.
8. **Combinational loops**: an output fed back to its own input without a register oscillates or latches. STA cannot time it.
9. **Gated or derived clocks written in RTL** (`always_ff @(posedge (clk & en))`): these create skew and glitches. Use enables, or a library clock-gating cell inserted by the tool.
10. **Loops misread as time**: a `for` loop builds parallel hardware. A 32-iteration loop that adds builds 32 adders.

## Summary / cheat sheet

```text
Combinational:   assign y = ...;              |  y <= ...;  (concurrent)
                 always_comb begin ... end     |  process (all) begin ... end
                 blocking "=" + defaults first |  default assignment at top of process
Flip-flop:       always_ff @(posedge clk)      |  if rising_edge(clk) then
                 nonblocking "<="              |  signal "<="
Async reset:     @(posedge clk, negedge rst_n) |  process (clk, rst_n): if rst_n='0' ... elsif rising_edge
FSM:             typedef enum; state reg; next-state always_comb; output assign
                 Moore y = f(state) (1 cycle later); Mealy y = f(state, x) (same cycle)
Parameters:      module m #(parameter int N=8) |  generic (N : positive := 8)
                 m #(.N(12)) u (...);          |  entity work.m generic map (N => 12)
Generate:        for (genvar i...) begin : lbl |  lbl: for i in 0 to N-1 generate
Types:           logic, signed, $signed        |  std_logic(_vector), numeric_std unsigned/signed
Pitfalls:        latch, sensitivity list, = vs <=, multiple drivers, width/sign, x-optimism
Testbench:       drive on negedge, check before posedge, !==, reference model, summary
```

## Practice problems

**P1 (spot the latch).** What hardware does this produce, and how do you fix it?

```systemverilog
always_comb begin
  if (load) nxt = d;
  else if (inc) nxt = cur + 1;
end
```

**Solution.** When load = 0 and inc = 0, nxt is not assigned, so it must hold its old value, and synthesis infers a latch on nxt (`always_comb` makes the tool warn). Fix: add `else nxt = cur;`, or put `nxt = cur;` at the top of the block.

**P2 (blocking vs nonblocking).** Registers a and b start at a = 1, b = 0. What are they after one rising edge with (i) `always_ff @(posedge clk) begin a <= b; b <= a; end` and (ii) the same with `=`?

**Solution.** (i) Nonblocking: both right-hand sides read the old values (b = 0, a = 1), so a = 0 and b = 1. They swap. (ii) Blocking: a = b gives a = 0. Then b = a reads the *new* a, so b = 0. Both are 0, and synthesis would describe something different from what you intended.

**P3 (widths and signs).** Give the decimal value of each 8-bit result: (a) `logic [7:0] r = 4'b1010 + 4'b1001;` (b) `logic signed [7:0] r = 4'sb1010;` (c) `logic [7:0] r = {4'b1010 + 4'b1001};` (d) `logic signed [7:0] a = -8'sd5; logic [7:0] b = 8'd2;` is `a < b`?

**Solution.** (a) The context is 8 bits, so 10 + 9 = 19. (b) 4'sb1010 is −6, sign-extended to 1111_1010, so r = −6. (c) Concatenation is self-determined (4 bits): 19 mod 16 = 3, then zero-extended, so r = 3. (d) b is unsigned, so a is treated as 251, and 251 < 2 is false. Use `$signed(b)` to get the intended true.

**P4 (FSM timing).** In the 101-detector trace, the input has a match ending at cycle 4. In which cycle is y high for the Mealy version and for the Moore version? Why might a designer still prefer Moore?

**Solution.** Mealy: cycle 4, while the final 1 is present. Moore: cycle 5, after the edge at the end of cycle 4 moves the machine into S3. Moore outputs depend only on registered state, so they cannot glitch when x glitches, and they do not create a combinational path from x through this FSM into whatever y drives. That makes timing closure and composition easier.

**P5 (write it).** Write a SystemVerilog module `pdet` that outputs a 1-cycle pulse `p` on every rising edge (0 → 1 change) of an input `s` already synchronous to `clk`.

**Solution.**

```systemverilog
module pdet (input logic clk, reset, s, output logic p);
  logic s_d;                      // s delayed by one clock
  always_ff @(posedge clk)
    if (reset) s_d <= 1'b0;
    else       s_d <= s;
  assign p = s & ~s_d;            // high in the cycle where s is 1 but was 0 last cycle
endmodule
```

This is a two-state Mealy machine (state = previous s). For an input that is *not* synchronous, add a two-flop synchronizer in front (Chapter 10).

**P6 (VHDL translation).** Translate the SystemVerilog `reg_ar` (async active-low reset, enable, N bits) into a complete VHDL entity and architecture.

**Solution.**

```vhdl
library ieee;
use ieee.std_logic_1164.all;

entity reg_ar is
  generic (N : positive := 8);
  port (clk, rst_n, en : in  std_logic;
        d              : in  std_logic_vector(N-1 downto 0);
        q              : out std_logic_vector(N-1 downto 0));
end entity;

architecture rtl of reg_ar is
begin
  process (clk, rst_n) begin
    if rst_n = '0' then
      q <= (others => '0');
    elsif rising_edge(clk) then
      if en = '1' then q <= d; end if;
    end if;
  end process;
end architecture;
```

q is only written (never read) inside the architecture, so it can stay an `out` port.

**P7 (scan chain, from the lab).** Two instances of the repository's `scan_register` with W = 4 are chained: u0.scan_out → u1.scan_in. Both are reset to 0. With scan_enable = 1, the bits 1, 0, 1, 1 are shifted into u0.scan_in (first bit first), followed by four 0s. Give u0.q and u1.q after 4 and after 8 clocks, and the first bit to appear at u1.scan_out.

**Solution.** Each shift does q ← {q[W-2:0], scan_in}, so bits enter at q[0] and move toward q[3]. After 4 clocks the first bit (1) has reached q[3]: u0.q = 4'b1011 (q[3..0] = 1, 0, 1, 1) and u1.q = 4'b0000. Each further clock moves u0.q[3] into u1.q[0]. After 8 clocks, u1.q = 4'b1011 and u0.q = 4'b0000. u1.scan_out = u1.q[3], so the first bit shifted in (1) is the first to appear at the chain output after the 8th clock: first in, first out, after a latency of 8 clocks (the chain length).

**P8 (testbench bug).** A student's testbench sets `x` on the *rising* edge with `@(posedge clk) x = v;` and checks y in the same time step. Sometimes the test passes in one simulator and fails in another. Explain, and fix it.

**Solution.** The testbench and the DUT's `always_ff` are both triggered by the same rising edge. Whether the DUT samples the old or the new x depends on scheduling order: a race. Fix: drive inputs on the falling edge (or with a small delay after the rising edge), and check outputs just before the next rising edge, as in `det101_tb`. A SystemVerilog `clocking` block or nonblocking assignment of the stimulus also removes the race.

## Run it
- [Scan-register RTL](../examples/rtl/scan_register.sv)
- [SystemVerilog testbench](../examples/rtl/scan_register_tb.sv)
- [Commands and limitations](../examples/rtl/README.md)
