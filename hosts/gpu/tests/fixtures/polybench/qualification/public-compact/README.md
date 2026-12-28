# Compact numeric generalization and qualification

**The 30/30 target remains open at both boundaries.** The frozen compiler
has 22 individual wins on MINI at each boundary. With one simultaneous
assessment across both boundaries, 17 entry comparisons and 18 complete
calls clear the threshold. The C-relative geometric means alone do not
establish the suite claim.

[Every ratio, speedup and interval](TABLES.md) ·
[Public build follow-up](CLI.md) ·
[Compiler and transfer checks](DESIGN.md) ·
[Reproduction](REPRODUCE.md) ·
[Raw observations](observations.json.gz) ·
[Development failures](preflight.json)

## Main comparison

All measurements below were collected in this evaluation. The earlier
[qualification results](../compile-time-proofs/RESULTS.md) remain historical.
The change column is 100 × (previous ratio / new ratio − 1). Lower
Mech/C is faster.

| MINI boundary | [Reviewed](https://github.com/mech-lang/mech/commit/5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1) | [Revised](https://github.com/mech-lang/mech/commit/90d0f2feb1150dcacd1fb38bc670eeb89f251585) | Speedup | Individual wins | Open | Confirmed losses | Joint wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| Compiled entry | 0.867× | 0.847× | +2.4% | 21 → 22 | 8 | 0 | 17 |
| Complete call | 0.844× | 0.830× | +1.7% | 21 → 22 | 7 | 1 | 18 |

The reviewed and revised workers used the same inputs and controls in the
same randomized blocks. Twenty-eight programs emitted identical objects
and binding packets. The comparison reuses the exact same launch for
each such pair. This avoids crediting either compiler for a favorable
relink or timing variation. The wider proof coverage remains useful on
other sources even where the original program was already eligible.

| Changed program | Boundary | Previous | Revised | Matched speedup with 95% interval |
|---|---|---:|---:|---:|
| SYRK | Entry | 1.129× | 0.519× | +117.5% [98.7, 131.0] |
| SYRK | Call | 0.681× | 0.600× | +13.5% [8.4, 18.2] |
| SYR2K | Entry | 0.686× | 0.742× | −7.5% [−12.9, −5.5] |
| SYR2K | Call | 0.978× | 0.674× | +45.1% [34.2, 76.6] |

SYRK moved from a confirmed entry loss to a confirmed win. The SYR2K
entry regression is significant even though the result stays below C.
The compiler shares one input across four output dots. Products and
ordered additions stay constant. The two-product schedule carries more
simultaneously live data. Its entry regression needs a controlled layout
and register-pressure comparison before assigning a cause.

### Obstacles to the suite claim

* Cholesky complete call is the one marginally confirmed loss at 1.020×
  [1.006, 1.050]. Its entry is 0.945× [0.899, 0.987]. The call pays for
  one 12,800-byte payload copy as part of the numerical operation, along
  with binding, heap setup and reclamation. The copy is also present in
  the entry. The C controls have different denominators, so subtracting
  the two ratios would not measure that overhead. Disabling the paired
  update worsened the call to 1.573×. The simultaneous Cholesky call
  interval [0.967, 1.077] includes parity.
* Eight entry intervals contain parity for Jacobi-1D, Durbin,
  Gram–Schmidt, 3mm, 2mm, Trisolv, Correlation and TRMM. Seven call
  intervals do so for Gram–Schmidt, Correlation, FDTD-2D, Jacobi-2D,
  Durbin, Trisolv and Jacobi-1D. A point estimate below C in these cases
  is insufficient. The two benchmark partitions were both used during
  development, so these results cannot demonstrate blind transfer.
* Fresh SMALL controls produced 1.074× at entry and 1.113× for the call,
  with 19 individual wins and 11 losses at each boundary. The largest
  failures coincide with lost eligibility. A 120 × 120 F64 bank exceeds
  the current 65,536-byte private-map proof budget and 4,096-cell
  prefix enumeration limit. LU and LUDCMP lost the paired and ordered
  prefix paths. The 20³ Heat-3D grid exceeds the 4,096-cell fixed-window
  search bound. These cases need scalable bounds and lifetime proofs.
  Merely raising a dimension cutoff would leave the underlying proof
  cost unresolved. GEMM still selected automatic storage and lost to C.
  The [SMALL table](TABLES.md#small) retains all results.

## Transfer and public build

The 47 generality cases, 10 column-consumer checks and 24 preceding
proof checks passed on the frozen compiler. The original 30 MINI sources
were unchanged. SMALL used local size instantiations with separate
horizontal and vertical types for rectangular Deriche. Original and
bytecode-decoded objects matched. All variants produced the required
live-outs. The [public guide](../../../../../../../docs/guides/compact-numeric.md)
covers input dimensions, runtime validation, resource limits and failure
behavior. Resident and hosted execution stay separately selectable.

All 30 initial CLI builds reproduced the object and live-out hashes and
rejected an incorrect shape. Performance did not reproduce uniformly.
The initial CLI achieved 0.903× C at entry with 23 wins and 0.955× for
whole calls with 19 wins. The ordinary host uses the checked return
packet. When available, the qualification worker can place the output
directly in a private fixed-size result area on the whole-call path.
The group output symbol is present for GEMVER, Gram–Schmidt, Jacobi-1D
and MVT. Code placement and data alignment also differ between links.

A [same-executable diagnostic](host-diagnostic.json.gz) held instruction
placement fixed within each program. A zeroed cache allocation in place
of explicit fill reduced 2mm entry runtime to 0.778× [0.727, 0.800] of
the original mode and Doitgen to 0.798× [0.775, 0.830]. A separate change
to input reservation produced opposite results on 2mm and GEMM. Only
the cache preparation correction was applied. The [follow-up](CLI.md)
compares both actual public executables with newly sampled C and
qualification workers. It is separate from the frozen experiment.

| Boundary | Earlier CLI / C | Revised CLI / C | Speedup | Individual wins | Joint wins | Same-run worker / C |
|---|---:|---:|---:|---:|---:|---:|
| Entry | 0.911× | 0.882× | +3.3% | 22 → 24 | 18 | 0.848× |
| Call | 0.962× | 0.929× | +3.6% | 19 → 20 | 18 | 0.835× |

All 30 corrected builds again matched the numerical objects and live-outs.
Performance equivalence remains unproved. The two confirmed entry losses
are 2mm and 3mm. Ten calls are confirmed losses. For example, 2mm entry
was 1.810× C in the CLI and 1.023× in the worker. The cache correction
did not change the entry object, so it cannot address code placement,
input-address differences or differences in the return ABI. The full
table also preserves every regression between the two public builds.
The two independently linked builds can differ in placement. Use the
same-executable experiment above to isolate the buffer allocation effect.

### Applications authored after the freeze

All six primary cases compiled and matched the independently computed
output bits. None beat C at either boundary.

* The generalized column proof improved entry performance on the smaller
  interference problem by 34.8% but slowed the call by 7.7%. It slowed
  the larger problem by 11.2% at entry and 12.6% for the call.
* Ordered conditional folding was already present in the reviewed
  compiler. Relative to disabling it, routing entry performance improved
  by 103.0% and 236.8% across the two shapes. Neither result represents
  a new speedup over the reviewed compiler.
* Both original directional filters missed paired execution. Both
  lengths are odd and exceed the paired register budget. The separate
  dimension diagnostic selected the path at widths 18 and 34 with a
  runtime boundary. The literal forms missed it. At 50 and 66 even the
  runtime-boundary versions declined. The original cases were retained.
  This is a limit on transfer, particularly for statically expressed edges.

These programs are original project-authored tests. They do not provide
independent third-party or external blind validation.

## Method

The machine was an Apple M3 on macOS 27.2.1 with Apple Clang 15.0.0
(1500.3.9.4), Rust 1.96.0-nightly (ec818fda3), and Python 3.14.8.
C used double precision, `-O3 -ffp-contract=off -fno-fast-math` and the
MINI or SMALL dataset macro. C is the reference PolyBench implementation,
without an external numerical library. Compiler and process startup,
file I/O, input generation, output inspection and cache preparation are
outside both boundaries. Each process performs a warm call. Entry times
the numerical call with inputs and context ready. Complete call includes
binding, necessary private storage, computation and reclamation. The C
counterpart pays for its required copies, temporary and result storage.

The [fixed protocol](../../../../../../../scripts/numeric-transfer/README.md)
uses 24 randomized blocks and cyclic launch positions. It preserves all
21,408 primary launches including disabled variants. Live-out validation
requires matching shapes and finite results with absolute tolerance
1e−9 or relative tolerance 1e−10. Repeated samples must match their
qualified output hashes. The public and generated application checks also
compare bits. Marginal intervals use 5,000 whole-block bootstrap draws.
Simultaneous intervals use the maximum standardized absolute log-ratio
deviation over the 60 comparisons in one dataset. The threshold is strict
on unrounded values. There was no core pinning. Interval coverage
addresses sampling variation for these executable layouts and this host.
It does not include cross-device or cross-link uncertainty.
