# Private projection width and alignment

Both trials use the unchanged Gram–Schmidt source and the selected compiler at `8fe00f6064901bb076696c1bf9c51b7094954eeb` as a fresh matched control. Each confirmation uses 24 balanced triples of previous compiler, trial compiler and strict C. No holdout programs were timed.

| Trial | Confirmation | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
|---|---:|---|---:|---:|---:|---:|
| Eight columns | 1 | Complete call | 1.231× | 1.347× | -8.59% | -12.23% to -6.47% |
| Eight columns | 1 | Compiled entry | 1.162× | 1.254× | -7.37% | -14.39% to -2.85% |
| Eight columns | 2 | Complete call | 1.262× | 1.387× | -8.99% | -15.13% to -4.75% |
| Eight columns | 2 | Compiled entry | 1.120× | 1.203× | -6.96% | -13.08% to -2.10% |
| Even-column SIMD pairs | 1 | Complete call | 1.307× | 1.277× | +2.37% | -2.82% to +6.74% |
| Even-column SIMD pairs | 1 | Compiled entry | 1.148× | 1.191× | -3.61% | -7.08% to +1.04% |
| Even-column SIMD pairs | 2 | Complete call | 1.229× | 1.205× | +1.99% | -4.71% to +7.33% |
| Even-column SIMD pairs | 2 | Compiled entry | 1.169× | 1.163× | +0.52% | -4.48% to +6.25% |
| Even-column SIMD pairs | 3 | Complete call | 1.235× | 1.229× | +0.51% | -4.78% to +4.47% |
| Even-column SIMD pairs | 3 | Compiled entry | 1.157× | 1.133× | +2.12% | -2.13% to +7.43% |
| Even-column SIMD pairs | 4 | Complete call | 1.253× | 1.217× | +2.97% | -3.49% to +7.40% |
| Even-column SIMD pairs | 4 | Compiled entry | 1.151× | 1.121× | +2.69% | +0.55% to +7.10% |
| Even-column SIMD pairs | 5 | Complete call | 1.241× | 1.271× | -2.37% | -8.64% to +3.54% |
| Even-column SIMD pairs | 5 | Compiled entry | 1.139× | 1.121× | +1.60% | -5.70% to +6.62% |
| Even-column SIMD pairs | 6 | Complete call | 1.256× | 1.214× | +3.42% | -0.47% to +8.61% |
| Even-column SIMD pairs | 6 | Compiled entry | 1.140× | 1.146× | -0.52% | -6.27% to +7.21% |
| Even-column SIMD pairs | 7 | Complete call | 1.273× | 1.249× | +1.95% | -3.67% to +8.18% |
| Even-column SIMD pairs | 7 | Compiled entry | 1.133× | 1.169× | -3.08% | -7.64% to +1.56% |
| Even-column SIMD pairs | 8 | Complete call | 1.295× | 1.241× | +4.37% | -2.32% to +8.91% |
| Even-column SIMD pairs | 8 | Compiled entry | 1.177× | 1.128× | +4.32% | +1.05% to +8.99% |

Both trial Objects match all 2,100 output words and the exercised source replay behavior. The unchanged original and decoded Objects and both timing executables for nine additional optimization cases match the base compiler. The edge receipts cover signed zeros, nonfinite values, partial execution, allocation refusal, and 7×10 and 7×11 layouts.

The eight-column loop executes 139 fewer integer comparisons, shifts, and additions and the same numerical operations and bank traffic. Its phase increases from 3,532 B to 5,820 B, with no new vector stack reloads. In equal 160,000-call repeated profiles, the two periods put 2,858 and 1,660 samples in the prior arithmetic phase and 2,942 and 1,637 in the candidate phase. Those warm diagnostics do not isolate the cause of the regular-call regression. Both fresh complete-call confirmations favored the prior schedule.

The even-column schedule uses the existing four- and two-column vector loops and executes an odd leading column as a singleton. The address probe records 4,200 unaligned 16-byte loads and 2,205 unaligned stores before the change and zero afterward. Both arms execute the same 8,400 vector bank loads, 4,410 vector bank stores, and ordered numerical operations. The phase measures 3,520 B and its frame drops from 592 B to 576 B.

Across eight matched confirmations, even-column pairs moved the complete call from 1.261× to 1.238× C (+1.88%, 95% interval −0.43% to +3.29%), with positive point estimates in seven confirmations. Compiled entry moved from 1.152× to 1.146× C (+0.47%, interval −1.21% to +2.50%). The estimates allow a small negative effect. Retain the alignment improvement on the exact address evidence and the repeated direction of complete-call measurements. This selection does not establish a parity crossing.

Each comparison's `verify.py` checks the original process logs, timed executable digests, output values and paired timing statistics.
