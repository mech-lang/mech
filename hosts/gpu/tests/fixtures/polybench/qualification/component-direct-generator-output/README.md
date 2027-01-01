# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.237× | 2.299× | -2.73% | -4.24% to -2.10% |
| deriche | screen | entry | 2.274× | 2.358× | -3.57% | -5.41% to -2.46% |
| deriche | confirm | whole | 2.268× | 2.330× | -2.66% | -3.44% to -1.65% |
| deriche | confirm | entry | 2.288× | 2.366× | -3.32% | -4.53% to -2.63% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The accepted compiler stays in place. The direct private result removed 65,536 copied bytes across two generators and lowered the emitted stack frame from 38,640 to 5,872 bytes. Both original and decoded Objects matched all 4,096 output words. Both bounded and automatic storage tests passed, and the focused release library run passed 55 tests.

A deliberately failing third row showed an allocation of 120 bytes followed by a release of those same 120 bytes before the first ordinary replay allocation. Replay returned the baseline status and origin. The next invocation on the same heap succeeded. The archive retains both source forms and the allocation transcript.

Both screens and confirmations showed a slowdown. The counted arithmetic-containing blocks executed the same 114,688 ordered floating-point instructions per call in both arms. Total instructions in those selected blocks fell from 204,800 to 176,128, and neither arm addressed the stack inside those blocks. The count excludes blocks with no multiply, setup, replay, and allocator work. This evidence leaves the timing difference unattributed. The next experiment targets the compact adapter that declines current rectangular geometry.

The candidate changed only Deriche among the optimization 15. All 30 original and decoded artifacts qualified. No holdout observations were collected.
