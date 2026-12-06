`timescale 1ns/1ps
module scan_register_tb;
    logic clk=0, rst=0, scan_enable=0, enable=0, scan_in=0;
    logic [3:0] data=0, q;
    logic scan_out;
    logic single_q, single_out;
    scan_register #(.W(4)) dut(clk,rst,scan_enable,enable,scan_in,data,q,scan_out);
    scan_register #(.W(1)) edge_case(clk,rst,scan_enable,enable,scan_in,data[0],single_q,single_out);

    task tick;
        #5 clk=1;
        #5 clk=0;
    endtask

    initial begin
        logic [3:0] observed;
        logic [3:0] expected;
        rst=1; scan_enable=1; enable=1; scan_in=1; data=4'hf;
        tick();
        if (q !== 0 || single_q !== 0) $fatal(1,"reset must beat both input modes");
        rst=0;
        for (integer w=0; w<16; w=w+1) begin
            scan_enable=0; enable=1; data=w[3:0]; tick();
            if (q !== w[3:0]) $fatal(1,"parallel capture failed w=%0d",w);
            enable=0; data=~w[3:0]; tick();
            if (q !== w[3:0]) $fatal(1,"disabled capture changed state w=%0d",w);
            scan_enable=1; enable=1;
            observed=0; expected=~w[3:0];
            for (integer i=3; i>=0; i=i-1) begin
                observed[i]=scan_out;
                scan_in=expected[i]; tick();
                if (single_out !== scan_in) $fatal(1,"width-one serial capture failed");
            end
            if (observed !== w[3:0] || q !== expected)
                $fatal(1,"scan both readout and preload failed w=%0d",w);
        end
        $display("scan register: 16 exhaustive loaded words, hold, readout, preload, reset priority and W=1 passed");
        $finish;
    end
endmodule
