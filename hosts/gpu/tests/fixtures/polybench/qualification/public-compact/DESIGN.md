# What the compiler proves

The [production compiler](https://github.com/mech-lang/mech/tree/90d0f2feb1150dcacd1fb38bc670eeb89f251585)
receives a canonical program, declared layouts and compiler limits. Test
names, measured inputs, expected results and timing data stay in the test
harness. All MINI source hashes match the starting revision.

## Arithmetic and storage

* [Paired triangular updates](../../../../../src/native_artifact/program/codegen/numeric_phase_paired_cells.rs)
  identify the previous cell, its independent coefficient and the completed
  ordered prefix by their definitions and coordinates. A shared
  [pointwise proof](../../../../../src/native_artifact/program/prepare/numeric_phase/pointwise.rs)
  validates the reachable scalar expression. It admits addition, subtraction
  and multiplication, and division only by an approved original input.
  A test computes a scaled reversed difference without dividing. A future
  coefficient read invalidates the schedule.
* [Prefix rows](../../../../../src/native_artifact/program/prepare/numeric_map_dots/row_prefix.rs)
  classify the two input spans before deriving both the term and the final
  expression. Each term is evaluated in source order. The existing packed
  multiply path remains available for eligible products. LU and LUDCMP
  use this same proof. The forward and backward solve phases retain their
  shared substitution proofs. A contrast transform uses differences
  instead of products and adds the previous cell. A foreign-column read
  disqualifies it.
* [Periodic windows](../../../../../src/native_artifact/program/prepare/numeric_map_dots/cells.rs)
  bind independent dimensions. A literal, a guarded bound or the relationship
  between the last plane and a captured pitch can propose a period.
  The proof requires whole planes and validates every reached index.
  Captures must agree at runtime before stores. A case with a changed pitch
  exercises the ordinary checked native path. Ambiguous layouts are declined.
* [Column reduction consumption](../../../../../src/native_artifact/program/prepare/numeric_phase/projection_consumers.rs)
  separates the ordered reduction, all uses, masked stores, lifetime and
  private mutation. A group can contain multiple rectangular destinations
  in either order and an optional update. The producer must remain private.
  The original two-bank recovery adapter still requires its narrower layout.
  [Ten cases](../../../../../../../scripts/test-column-reduction-groups.py)
  check combinations including mutation alone, differently sized sinks,
  reordered uses and invalid reads.
* The [selected product emitter](../../../../../src/native_artifact/program/codegen/numeric_product_gram.rs)
  groups four adjacent outputs on AArch64. Each original dot retains its
  initial positive zero and its term order. Paired and single-output tails
  handle shorter prefixes. A transposed operand can come from a different
  bank when the producer has a proved selected consumer. Reflection still
  requires identical sources. Longer proved regions have priority over
  overlapping suffixes.

The emitter makes no relaxed floating-point substitutions. The dynamic
input validator, checked ordinary execution and private publication rules
continue to apply. A numerical mismatch, refused proof or failed build
never becomes a successful timed observation.

## Transfer checks

[The generality test](../../../../../../../scripts/numeric-transfer/generality.py)
runs 13 equivalent source rewrites, eleven other computations at two sizes,
eleven negative variants, and one runtime pitch mismatch. It checks the
selected path, original and decoded objects, and live output bits at each
boundary. A negative case must compute the correct output on an alternate
native path. Several programs apply the same optimization, so they share
a transfer test.

| Source exercising the proof | Other computation | Reason to decline |
|---|---|---|
| Cholesky | Scaled triangular feedback | Future coefficient |
| LU and LUDCMP | Column contrast over a prefix | Different destination column |
| Heat-3D | Four-plane directional differences at distinct line width and pitch | Unsupported dependency or mismatched pitch |
| ADI | Mark a scan line selected at runtime | Cell-dependent selection |
| Correlation | Channel energies from measured voltages | Squares also returned |
| FDTD-2D and Jacobi-2D | Two directional passes with different edge values | Interior dependence outside the admitted windows |
| Seidel-2D | Autoregressive residual on a grid | Nonunit advance |
| SYMM | Reflected interactions over several channels | Foreign row in the reflection |
| SYRK | Cross-channel scores with a saved region | Transposed identity arm |
| SYR2K | Skew cross-channel scores from two products | Transposed identity arm |
| TRMM | Unit-gain causal mixing | Nonunit diagonal |

The two directional passes also assert the stencil selection. Their positive
objects contain two fixed window placements each and the negative object
contains none.

The [earlier 24 checks](../../../../../../../scripts/test-polybench-proof-transfer.py)
also run against the frozen compiler. The results apply to these source
forms and dimensions. They provide no estimate of how frequently the
patterns occur in other applications.

## Work and attribution

The [census](../../../../../../../scripts/numeric-transfer/work.py) reads
the actual uninstrumented AArch64 objects used to link the workers. At the
measured geometry the 30 row prefixes cover 465 cells. The old lowering
uses 225 output pairs and 15 singletons. The new lowering uses 105 groups
of four, 15 pairs and 15 singletons. Each inner iteration covers two terms.
The counted loops include the branches at their backedges. The counts
come from disassembly and reached geometry. No hardware event counters
were used. They exclude the epilogue, tail dispatch, allocation and host.

| Program | F64 products and ordered adds, each | Vector loads | Loaded bytes | Conditional branches | Inner instructions |
|---|---:|---:|---:|---:|---:|
| SYRK | 9,300 | 7,050 → 6,000 | 112,800 → 96,000 | 2,400 → 1,350 | 37,500 → 25,950 |
| SYR2K | 18,600 | 14,100 → 12,000 | 225,600 → 192,000 | 4,800 → 2,700 | 75,000 → 51,900 |

Independent sampling found the generated selected-product routines in
both comparisons. The revised objects yielded 1,334 top-of-stack samples
in the one-product function and 1,327 in the two-product function.
The off-state of each wide schedule reproduced the reviewed object
and packet. Disabling the six other selected paths also produced distinct
objects. The ablation checks compare the cost of each schedule with its
ordinary alternative. They cannot establish a speedup from widening the
proof if a source already qualified.

The other seven flagged cases were also sampled at the reviewed revision.
The dominant generated symbols were the borrowed packet entry for 2mm
(927 samples), the numeric phase for Cholesky (1,163), the closed entry
for Correlation (1,185), the numeric phase for Durbin (1,162), the numeric
phase for FDTD-2D (1,270), the numeric phase for Gram–Schmidt (1,158) and
the closed entry for Jacobi-1D (1,174). These samples localize work to a
function. They cannot distinguish instructions within it, determine
complete-call overhead or establish the cause of a small C-relative gap.
The analysis therefore uses matched confidence intervals for performance
decisions. The profiler is a separate executable linked against the same
object. No counters or observations were enabled in the timed compiler.

## Scope of application evidence

The [new calculations](../../../../../../../scripts/numeric-transfer/applications.py)
were written in this project after the compiler and protocol were pinned.
They use fresh data, their own C implementations, and separate Python
oracles. They test interference suppression, directional filtering and
minimum-cost routing. Each application has two predeclared sizes in the evaluation.
The additional filter diagnostic was selected after seeing eligibility.
Its results remain separate. Independent third-party replication and an
external blind corpus are still needed for claims about general compiler
performance.
