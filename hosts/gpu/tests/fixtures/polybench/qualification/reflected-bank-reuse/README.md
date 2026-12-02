# Automatic storage for reflected updates

The compiler proves that an ordered update reads the two old members of each reflected pair before either member is overwritten. It checks that the recurrent bank is exclusive and disjoint from other live inputs. Ordinary execution keeps the one initial vector copy. A declined update resumes from its original source position. This is part of the compact entry and requires no caller workspace.

| Durbin confirmation | Previous Mech/C | New Mech/C | Measured speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call, including setup and cleanup | 4.550× | 1.551× | +193.3% | +179.5% to +209.1% |
| Prepared ordinary entry against strict C kernel | 5.887× | 1.867× | +215.3% | +199.9% to +246.2% |

Original and decoded output bits agreed on the normal and changed input and on retry. The 15 optimization Objects were checked prospectively. Only Durbin changed. All 30 programs passed both compilations and both artifact forms. Timing was restricted to Durbin. Each group used fresh control processes. The strict C complete control charges the allocation and release of its visible output. The C declaration for its internal recurrence scratch remains in the upstream kernel.

The MINI input produced 819 update stores over 39 pivots in the new phase. Full replacement previously materialized 1,560 update cells. Successful payload requests fell from 40 to 1 and actual ordinary system allocations fell from 22 to 1. The remaining payload is the 320-byte result bank. The same source proof recognizes alternate signed arithmetic. A dependency on an additional old cell keeps the ordinary implementation.

The scored compiler revision is `cedade075f3ea8f839733e3e4d594aa2c98352f3`. The build receipt, frozen schedules, raw measurements, and independent recomputation are in this directory.
