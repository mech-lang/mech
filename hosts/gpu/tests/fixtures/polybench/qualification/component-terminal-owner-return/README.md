# Return owners directly for terminal F64 pairs

An admitted shared product has two complete writable spans and one published reference per span. The existing pair allocator initializes those references and returns its first owner in a register. The entry loads both data pointers from the owner records. The four-word temporary descriptor packet, the separate workspace query and the two publication retains disappear.

The allocator still refuses the bounded workspace before any allocation. The compact entry then replays the original source operations. The two payloads retain independent release and reuse. Both callers initialize their returned spans completely before publishing the descriptors. The original paired allocator ABI continues to serve earlier Objects.

The standalone runtime suites passed 40 and 37 tests. Original and decoded edge cases matched the prior output bits, failure origins, and logical storage receipts. The checks include split release, aliased and owned inputs, swapped output fields, signed zero, exceptional terms, inline and heap-backed sizes, allocation denial, and retry.

Selected compiler source commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Both original and decoded A/B actors linked against the current runtime. The following table uses fresh strict C controls in two 24-block confirmations.

| Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.423× | 1.219× | +16.81% | +6.52% to +26.12% |
| MVT | Compiled entry | 1.041× | 0.876× | +18.86% | +8.86% to +28.48% |
| BICG | Complete call | 0.747× | 0.680× | +9.81% | +3.49% to +19.83% |
| BICG | Compiled entry | 0.741× | 0.604× | +22.81% | +13.36% to +39.11% |

A separate 48-block comparison includes the exact previously published workers, the controls relinked with the current runtime, the candidate, and strict C. MVT improves at both boundaries against the published workers. BiCG improves on complete calls and remains below C at compiled entry. Its compiled-entry change against the published worker is inconclusive.

| Program | Boundary | Published Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.454× | 1.333× | +9.08% | +2.21% to +14.58% |
| MVT | Compiled entry | 1.176× | 0.970× | +21.24% | +12.07% to +33.33% |
| BICG | Complete call | 0.796× | 0.694× | +14.72% | +5.62% to +29.45% |
| BICG | Compiled entry | 0.769× | 0.769× | +0.00% | -7.76% to +20.64% |

Run `python3 verify.py` in either matched comparison directory to reconstruct the score and its intervals. The fixed holdout remained untouched during component selection.
