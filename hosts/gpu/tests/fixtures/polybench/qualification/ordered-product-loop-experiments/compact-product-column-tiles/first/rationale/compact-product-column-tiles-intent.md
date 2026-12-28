# Share left operand loads across dense product columns

The compact automatic-storage compiler currently emits one SIMD column pair per four
rows in dense product chains. The next column pair repeats the term loop and all four
left-operand broadcasts. This candidate reuses the resident register tile for two
column pairs when the existing geometry admits four rows and four columns. Each
cell starts at positive zero and accumulates products in the original term order.
The output layout, epilogues, allocation and checked call boundaries remain the same.

Measure the dense product chains selected before timing, 2mm and 3mm. Compare
original and decoded packets and the exact Object and executable fingerprints for
all optimization programs. Use the current compiler and fresh strict C observations.
