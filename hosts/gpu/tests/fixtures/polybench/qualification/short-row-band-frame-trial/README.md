# 2mm short automatic row band

The trial chose a smaller frame when the checked producer has at most 32 columns. It retained the original large frame for wider bands. The original and decoded outputs, statuses, and allocation accounting agreed for 174 edge calls per compiler.

The measured arithmetic function reserved 1,088 B instead of 8,256 B. Its 489 machine instructions differed at exactly two words, the stack reservation and restoration. Both forms retained the same 6,960 packed multiplies, 6,816 ordered additions and 6,624 combined loads and broadcasts. The linked trial adds the width dispatch and changes function placement.

| Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 1.357× | 1.726× | -21.39% | -25.12% to -16.75% |
| Compiled entry | 1.683× | 2.158× | -22.03% | -27.10% to -17.44% |

A diagnostic installed the two frame instructions emitted by the trial at their original linked addresses. The original workers, an exact byte copy, an unchanged signed control and a signed two-word variant used the same launch pathname. The same text and symbols were verified outside the changed words.

| Fixed-path diagnostic | Boundary | Previous Mech/C | Trial Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Exact byte copy | Complete call | 1.420× | 1.440× | -1.40% | -10.78% to +9.18% |
| Re-signed control | Complete call | 1.420× | 1.867× | -23.93% | -35.84% to -16.80% |
| Only frame instructions changed | Complete call | 1.867× | 1.687× | +10.68% | +2.99% to +31.20% |
| Exact byte copy | Compiled entry | 1.729× | 1.687× | +2.46% | -2.46% to +11.23% |
| Re-signed control | Compiled entry | 1.729× | 1.677× | +3.10% | -4.61% to +11.42% |
| Only frame instructions changed | Compiled entry | 1.677× | 2.406× | -30.31% | -34.30% to -25.44% |

The exact-copy control tests startup from a separate file under the common launch pathname. Re-signing affected measured latency even with the original executable text and symbol addresses. The smaller frame itself slowed the compiled entry in the paired signed workers. Complete-call performance also depends on the surrounding executable. The selected compiler uses its original row-band frame.

[First matched experiment](compact-short-row-band/README.md) · [Independent confirmation](compact-short-row-band-recheck/README.md)
