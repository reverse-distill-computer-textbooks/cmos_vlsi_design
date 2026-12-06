`timescale 1ns/1ps
// Teaching RTL. A real scan flow replaces/maps sequential cells under test constraints.
module scan_register #(parameter integer W = 4)(
    input  logic clk, rst, scan_enable, enable, scan_in,
    input  logic [W-1:0] data,
    output logic [W-1:0] q,
    output logic scan_out
);
    // Assigning the shifted W-bit word first handles W=1 without an empty slice.
    logic [W-1:0] shifted;
    always @* begin
        shifted = q << 1;
        shifted[0] = scan_in;
    end
    assign scan_out = q[W-1];
    always_ff @(posedge clk) begin
        if      (rst)         q <= '0;
        else if (scan_enable) q <= shifted;
        else if (enable)      q <= data;
    end
endmodule
