# ADI after bounded row staging

[Compiler change](https://github.com/mech-lang/mech/commit/55070b5a722f22e0a8c3c43a030e87fdfff4cafd) · [Profile and reproduction](README.md) · [Observations](observations.json.gz) · [Frozen survey](../full-scale/RATIOS.md)

Mech relative to strict Clang C. Lower is better. For MINI through MEDIUM each boundary has four matched triples with alternating actor order. The ratio uses each actor’s median divided by the same C median. Speedup is the previous ratio divided by the new ratio, minus one. LARGE and EXTRALARGE have one new Mech/C pair per boundary. The expensive old path was not rerun there. All cells at both boundaries matched C bit for bit. These observations are descriptive and carry no confidence claim.

| Size | Entry before | Entry now | Speedup | Complete before | Complete now | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| MINI | 0.915× | 0.983× | -6.9% | 0.875× | 0.875× | -0.1% |
| SMALL | 3.467× | 0.698× | +396.7% | 3.805× | 0.675× | +464.1% |
| MEDIUM | 7.235× | 0.553× | +1208.5% | 7.225× | 0.553× | +1205.3% |
| LARGE | — | 0.643× | — | — | 0.607× | — |
| EXTRALARGE | — | 1.256× | — | — | 1.284× | — |

MINI had identical executable hashes. Its observed difference measures variation between launches. The earlier LARGE survey recorded 50.414× at entry and 50.222× for the complete call. The interrupted EXTRALARGE baseline has no ratio.

## What changed inside the entry

In the original MEDIUM executable, 402 of 460 numerical samples (87.4%) reached four memmove calls. The trace covers warm-up and the timed invocation. An independent untimed run recorded each copy length and caller in that same binary. Counts below are per single invocation.

| Size | Copies | Bytes per copy before | Bytes per copy now | Total before | Total now |
|---|---:|---:|---:|---:|---:|
| SMALL | 9,280 | 28,800 | 480 | 267,264,000 | 4,454,400 |
| MEDIUM | 79,200 | 320,000 | 1,600 | 25,344,000,000 | 126,720,000 |

## Residual cost on the EXTRALARGE grid

A separate 16-step diagnostic on the same 2,000 × 2,000 executable found 1,591 of 2,075 direct numerical samples (76.7%) in the two boundary constructors. Each scans 4,000,000 cells to replace 3,996. The profile omits time in external helpers from this denominator. All 4,000,000 diagnostic outputs matched the same shorter computation in C. The diagnostic contributes no measurement to the timing table.
