# Straight-line packed product reductions

In the strict C control, the reached vector loops fully unroll the inner dimensions. This experiment tests the same control structure in the existing Mech packed row schedule. A runtime extent in the admitted range 1–32 selects the start of a straight-line sequence. The original matrix shapes remain runtime values. Each output keeps its original positive-zero seed and the same order of separately rounded products and additions.

| Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.195× | 1.469× | -18.69% | -24.71% to -13.54% |
| Compiled entry | 2.036× | 2.191× | -7.07% | -11.99% to -2.25% |

The reached numerical body executes 1,487 integer adds per call, down from 2,271. It uses an indirect dispatch for each tile and grows from 3,916 to 22,748 bytes. Both versions perform 3,592 numerical vector reads, 512 numerical vector writes, 6,816 ordered vector adds and 6,960 vector multiplies. The number of vector register copies matches. Three stack scalar loads and three stack scalar stores are added. The profiles put 97% of the captured trial execution in arithmetic. The measurements establish the loss, and the precise contribution of instruction footprint and dispatch remains unresolved.

The original and decoded Objects match the selected output bits and checked errors. The additional edge cases cover every admitted reduction length, signed zeros, distinct quiet and signaling NaNs, shape validation and allocation refusal. The three other focused programs have byte-identical Objects and executable workers. The selected compiler retains the previous packed schedule.
