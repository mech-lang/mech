# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 1.321× | 1.028× | +28.45% | +19.58% to +37.27% |
| atax | screen | entry | 1.790× | 1.371× | +30.58% | +21.09% to +51.23% |
| atax | confirm | whole | 1.416× | 1.119× | +26.54% | +14.73% to +30.84% |
| atax | confirm | entry | 1.933× | 1.334× | +44.93% | +37.47% to +62.11% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after both independent timing stages confirmed ATAX gains at complete call and compiled entry. The original view proof feeds shared product code and the planner replaces the intermediate heap request with scratch.

## Reached work

ATAX already borrowed the transpose. Its consumer now uses the same base pointer and swapped logical axes in the automatic storage graph. The planner keeps the 38-cell producer in scratch until the final product consumes it. Normal calls request one 336-byte final bank. The previous call requested two banks totaling 640 bytes.

Both programs preserve the original reduction order. Source and decoded Objects match the strict C output. The linked comparisons cover intermediate-backed views, product epilogues, escaping transpose values, symmetric products, multiple output columns, input aliases, signed zeros, nonfinite input, empty axes and malformed geometry. Bounded calls preserve source allocation order, failure origins and output integrity. The five previous optimization winners use identical complete-call and prepared executables.
