# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| seidel-2d | screen | whole | 1.035× | 0.997× | +3.81% | +0.50% to +4.45% |
| seidel-2d | screen | entry | 1.028× | 0.988× | +4.00% | +2.00% to +6.00% |
| seidel-2d | confirm | whole | 1.031× | 0.992× | +3.95% | +3.71% to +4.40% |
| seidel-2d | confirm | entry | 1.026× | 0.987× | +3.97% | +2.86% to +6.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the source-proved pair schedule. The 24-block confirmation crossed strict C at both boundaries, with the complete-call speedup interval from +3.71% to +4.40%. The original and decoded Objects executed the same ordered additions, divisions, matrix loads and stores as before. Only Seidel changed among the 15 optimization actors.

## Reached native work

The accepted worker executes 24 instructions per continuing update. The new worker executes 36 instructions per continuing pair, or 18 per update. The strict C loop executes 19 per update. The paired Mech loop uses the original ordered additions, division, store and fresh matrix loads for each cell.

| Reached inside the private row loop per complete call | Previous | Current |
| --- | ---: | ---: |
| F64 additions | 231,024 | 231,024 |
| F64 divisions and stores, each | 28,878 | 28,878 |
| F64 matrix loads | 86,634 | 86,634 |
| F64 register copies | 140,590 | 54,716 |
| Integer carry and address operations | 115,512 | 57,756 |
| Compiled phase code bytes | 1,424 | 1,556 |

The untimed counters used the exact original and decoded Objects. Both consecutive calls matched every uninstrumented output word. The independent 5×7 sweep checked 693 coordinate combinations against a scalar oracle, in both source forms with ordinary, sufficient and denied heap storage. It also checked empty and one-cell spans, odd tails, signed zero, nonfinite values, bounds origins and retry. All 55 focused tests passed and the early-region compiler check succeeded. See the source directory for the raw receipts.
