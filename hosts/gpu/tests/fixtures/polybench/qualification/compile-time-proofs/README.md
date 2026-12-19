# Compile-time proofs for compact numeric schedules

See the [full measurements, transfer tests and original observations](RESULTS.md).

## Scope

The [published comparison](../parity-confidence/inlined-stencil-placement/README.md)
used compiler `38373ecb6ea23a8856168c5e5904cca962b362b3`. Its archived
geometric means were 0.798× for the complete call and 0.824× for the compiled
entry. All 30 individual upper bounds were below 1× in that campaign. Each
case and boundary had 144 matched timing triples.

The result describes this compiler's experimental compact native configuration
on one Apple M3 and these 30 MINI programs. Both partitions eventually became
optimization targets. The historical holdout results describe transfer at the
time they were taken. The final suite has no unseen partition. This audit
makes no claim of a general advantage over Clang or about ordinary CLI
performance.

The [qualification driver](../../../../../examples/polybench_qualification.rs)
passes declared matrix dimensions to `with_matrix_input_shapes`. Generated
code checks the current input views. The host supplies actual cells at run
time. Clang sees fixed dimensions through the dataset headers. The managed
entry has a different resource and recovery contract. Work-observer mode can
change schedule selection, so all comparisons here use ordinary unobserved
compact objects. A selection marker describes generated code. It cannot
establish which runtime guards succeeded on every call.

## What the compiler proves

The initial compiler commits are [8fcdeec566](https://github.com/mech-lang/mech/commit/8fcdeec5662700f055f43259da9be53778ab4ec8)
and [03d2ee9df1](https://github.com/mech-lang/mech/commit/03d2ee9df13412d4d41a6dfa9d8711295e409513).
The first fixes unfinished Cranelift block transitions and checks whether SSA
construction has already sealed a split edge. The second changes admission
and emission. Neither adds compiler switches, workload identifiers, fixture
dimensions or precomputed results.

| Schedule | Evidence required at compile time | Remaining limits |
| --- | --- | --- |
| Ordered prefix rows | The private destination is the only writable bank. The next row depends on its solved prefix. The empty prefix supplies positive zero. Interval comparisons prove the same path for every interior row. Each operand in the scalar result is bound to a prior definition. | A guard that varies within the interval declines the whole traversal. The paired schedule still requires compatible contiguous row spans. |
| Column projection | Every active read binds by coordinates to the old cell, per-row factor or completed column reduction. A closed scalar dataflow graph retains the operations, order and repeated uses. Unselected cells are identities. | The row store, phase control, disjointness, exact shape, and replay requirements still apply. |
| Connected products | A rank-updated matrix feeds a transposed product. The compiler follows actual uses through zero or more further products in either orientation. Each predecessor must match the next reduction extent. Input stability, single entry and exit, nonescape and owner liveness are checked before fusing. | The updated matrix must fit the existing private storage budget. Adjacent columns use different banks. A bank can be reused only after its reader finishes. |
| Reflected maps | Intersect the predicates over the three orderings of index and cutoff. The old reads in the active prefix must stay inside one reflected pair. Load both sides before either store and emit the source DAG lane by lane. | The endpoint must be independent, the suffix unchanged and every operation total. Optional dot forwarding has a separate proof. |
| Alternating vector stencils | Exact window offsets, same-cell boundaries, alternating state transitions and valid private bank lifetimes are required. Last uses determine the live temporaries. The schedule estimates pressure for the carried bank, neighbors, endpoints and expression. | Register pressure guides profitability. It does not prove legality or guarantee spill-free code. The borrowed seed path also needs a closed magnitude bound. |
| Ordered conditional fold | Trace both Boolean outcomes. They must agree on two affine read streams, a typed arithmetic term, predicate, selected result slot and sole induction increment. Preserve operand order and both alternatives exactly. | The two streams still need a proved span and the carry must be unchanged outside the two updated fields. |

The shared pointwise proof accepts topologically ordered F64 addition,
subtraction and multiplication. A row schedule may authorize division by
its original diagonal input. Division by an intermediate is excluded because
an infinite intermediate could disappear into finite zero. Every computed
slot must reach the result. A [follow-up](https://github.com/mech-lang/mech/commit/b4a9f2a1e4427104ad17714bfe9b60320c39a83b)
places a packed factor on the right of a multiply in a private update.
Finite multiplication preserves signed zero in either operand order. The
closed slice propagates exceptional results to source-order replay. Term
order, subtraction and division are unchanged. The compiler emits instructions
before execution. The graph is never interpreted inside the measured call.

## Experiment

1. Build the unmodified published revision and a second driver in a clean,
   detached checkout of the same revision. A temporary guard at each of six
   proof constructors lets the second driver decline that schedule. The build
   helper restores the tracked files. No runtime guard or observer is inserted
   into the generated object.
2. Emit both original and decoded programs for the unmodified driver, the
   guarded driver with every pass enabled, six individual exclusions, and
   the joint exclusion. The no-exclusion diagnostic control must match the
   unmodified object and packet bytes. Reuse a worker only for an identical
   object and packet within that checkout. Validate each distinct worker on
   warm and actual calls, at both boundaries.
3. Check six equivalent rewrites against the original output hashes. Check
   alternative arithmetic, independently authored programs and intentional
   proof failures against ordered Python reference calculations, including
   signed-zero bits. The expected acceptance is fixed in the test generator.
   These are targeted transfer witnesses. They are not a random sample of
   programs. A second script obtains independent SMALL inputs and outputs
   from the local upstream C suite. Only type extents and fixed comprehension
   endpoints are resized in temporary copies of the Mech sources.
4. Compare three configurations with fresh strict C controls. The published
   driver and joint exclusion isolate the effect of those schedules on the
   historical compiler. The PR head includes other compiler changes since
   publication. Differences between the PR and published code cannot be
   attributed solely to this patch. Each individual exclusion must yield
   either the published object and packet or the jointly disabled version
   for each case. Otherwise the timing script stops.

### Timing protocol

The C controls use the repository's pinned double-precision MINI build with
`-O3 -fno-fast-math -ffp-contract=off`. The entry measurement compares the
prepared Mech entry, including its internal allocations, with the C kernel
after its declared buffers have been prepared. The complete call includes
binding, heap and output management and release on the Mech side, and
corresponding non-caller allocations, kernel work and reclamation on the C
side. Each side starts with initialized caller input. Verification is outside
both timers. The program, host and controls are frozen before measurement.

One diagnostic run uses 12 randomized blocks with seed 38373. For each case
and boundary, rotate the randomly ordered workers through every position.
When two or three workers are distinct, also use the reversed rotations.
This gives 48 or 72 observations per distinct worker. Identical executable
hashes share all observations. Every timed process warms up, then produces
one checked observation. Retain every block. A failed validation stops the
run. There is no repeat-until-parity rule.

Ratios divide the median Mech observation by the median Clang observation.
Average across programs with equal geometric weights. Resample paired blocks
5,000 times with replacement, keeping the within-block observations together.
The two-sided 95% percentile interval uses ordered draws 125 and 4,876.
Report both point counts and counts whose upper endpoint is strictly below
1×. The intervals are per case, with no simultaneous coverage guarantee.
They cannot remove systematic effects of code placement or CPU assignment.
This shorter diagnostic has different precision from the archived campaign.

### Follow-up for the packed operand correction

The first run compared `03d2ee9df1` with the published and disabled
configurations. Its results are retained in `initial-evidence.json.gz`.
The pointwise lowering increased the number of stack references in one
projection function from 15 to 137. The correction restores the packed
multiply operand and the 15 stack references. Only one program's workers
changed. The full executable hashes differ from the published ones.

Run one fresh comparison after the correction, using the same protocol
and both boundaries. Include the previous driver as a fourth Mech arm
where it produced different executable bytes. This gives five positions
and 60 observations per distinct worker for that program. The other 29
programs use the same 48- or 72-observation design. Keep both complete
experiments separate. Use the second comparison for the corrected
compiler even if a point estimate or confidence count gets worse.

## Reproduction

Run from the repository root using the branch containing this audit. Set
`SUITE` to a local, unmodified PolyBench/C 4.2.1 beta directory. Upstream
sources, generated adapters and executables stay in local temporary storage.
The C preparation checks the archived compiler and executable fingerprints.
Use the pinned toolchain for the historical comparison. A different machine
or toolchain needs a separately qualified control.

```sh
set -eu
: "${SUITE:?set SUITE to the absolute path of the local PolyBench/C tree}"
out=$(mktemp -d)
current=$PWD
frozen=$out/published
previous=$out/previous-source
git worktree add --detach "$frozen" 38373ecb6ea23a8856168c5e5904cca962b362b3
git worktree add --detach "$previous" 03d2ee9df13412d4d41a6dfa9d8711295e409513
build_driver() {
  (cd "$1" && CARGO_TARGET_DIR="$out/build-$2" cargo build --release \
    -p mech-gpu --features canonical-native-program,jit --example polybench_qualification)
  cp "$out/build-$2/release/examples/polybench_qualification" "$out/$2-driver"
}
build_driver "$frozen" frozen
python3 -B scripts/polybench-proof-ablation.py "$frozen" "$out/ablation-driver" "$out/build-frozen"
build_driver "$current" final
build_driver "$previous" previous
python3 -B scripts/qualify-polybench-proofs.py --repo "$frozen" \
  --driver "$out/frozen-driver" --diagnostic "$out/ablation-driver" --out "$out/ablation"
python3 -B scripts/qualify-polybench-proofs.py --repo "$current" \
  --driver "$out/final-driver" --out "$out/final"
python3 -B scripts/qualify-polybench-proofs.py --repo "$previous" \
  --driver "$out/previous-driver" --out "$out/previous"
python3 -B scripts/test-polybench-proof-transfer.py --repo "$frozen" \
  --driver "$out/frozen-driver" --reference "$out/ablation" --baseline \
  --out "$out/published-final-variants"
python3 -B scripts/test-polybench-proof-transfer.py --repo "$current" \
  --driver "$out/final-driver" --reference "$out/ablation" --out "$out/final-variants"
python3 -B scripts/qualify-polybench-small-proofs.py --repo "$frozen" \
  --suite "$SUITE" --driver "$out/frozen-driver" --out "$out/frozen-small"
python3 -B scripts/qualify-polybench-small-proofs.py --repo "$current" \
  --suite "$SUITE" --driver "$out/final-driver" --out "$out/final-small"
python3 -B "$frozen/scripts/prepare-polybench-c.py" --suite "$SUITE" --output "$out/c-raw"
python3 -B scripts/prepare-polybench-complete-suite.py --repo "$frozen" --suite "$SUITE" \
  --raw-build "$out/c-raw" --strict-dir "$out/c-raw" --out "$out/controls"
python3 -B scripts/benchmark-polybench-proofs.py --frozen "$out/ablation" \
  --candidate "$out/final" --previous "$out/previous" --controls "$out/controls" --out "$out/timing"
git worktree remove "$frozen"
git worktree remove "$previous"
```

The published driver has no expectation about admission on the new variants.
The branch driver requires an exact match to the declared positive and
negative cases. Both drivers must pass every output check. The MINI and
SMALL checks compare every finite live output using the larger of 1e-9
absolute and 1e-10 relative error. The generated variants additionally
require exact output bits.
