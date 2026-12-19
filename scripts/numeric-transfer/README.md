# Transfer of compact numeric schedules

## Scope and decision rule

The [previous audit](../../hosts/gpu/tests/fixtures/polybench/qualification/compile-time-proofs/RESULTS.md)
checked three independent examples for ordered prefix rows, reflected
updates and chains of products. This test covers the other three families.

Freeze the compiler before writing three new applications. Use one application
each for consuming a column reduction, alternating stencils and ordered
conditional folds. Supply two static shapes per application. Author the
Mech sources and C controls separately from the PolyBench fixtures. Provide
a separate ordered reference calculation and compare all output bits.
Retain compilation failures, declined plans and performance losses. Do not
adjust the compiler, application, dimensions or measurement count based on
the results. A later tuning effort must use different data for evaluation.

The applications are selected for relevant operations. They are authored
in this project. This is evidence about those operations, not a blind
third-party benchmark or a representative sample of scientific applications.

## Controls

Compare the reviewed revision `5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1`,
the frozen revised compiler, and a diagnostic copy of the latter with one
schedule disabled at planning time. No diagnostic switch is included in
production. The diagnostic driver with the gate open must reproduce the
unmodified object, packet and planning marker. Use the previous compiler
to measure the effect of the change, and the disabled version to measure
the contribution of each schedule. Those are different comparisons.

All source and decoded objects must agree. Link the same compact workers as
the original audit without the work observer. The control uses separate
translation units for input data, output verification and the numerical
kernel, with no link-time optimization. The two compilers know the array
dimensions. Inputs and iteration counts are runtime parameters of the
kernel. Use Clang with `-O3 -ffp-contract=off -fno-fast-math`. The compiler
must not receive initialized matrix contents when producing the native
function.

* **Entry** compares the compact call with caller bindings and heap ready
  against the C kernel with its destination and scratch ready. Allocations
  performed by the generated function are inside the entry timer.
* **Complete call** includes binding, output preparation, computation and
  reclamation on Mech. C provides initialized caller inputs and pays for
  allocating and releasing its destination and scratch. Copies needed to
  initialize a result are kernel work at both boundaries.

Run a warm call in each process. Walk the same size cache buffer before
the measured call. Check the complete output independently outside both
timers. The C executable returns a duration only after both checks pass.

## Timing and analysis

Use one fixed run of 24 blocks with random seed 521609. Shuffle cases and
boundaries, then rotate the distinct workers through every launch position
equally. With fewer than four workers, include reversed rotations. Within a
case and boundary share every measurement for identical binary hashes.
Retain every sample. Each executable gets 96 observations with two or
four distinct workers and 144 with three. Timing validation failure stops
the comparison.

Report median Mech divided by median C. Speedup is 100 × (old ratio / new
ratio − 1). Resample complete matched blocks 5,000 times with seed 521610.
Use sorted draws 125 and 4,876 for the two-sided 95% percentile interval.
Confirm an improvement only when the lower endpoint for speedup exceeds
zero. Confirm a result below C only when the upper endpoint for the ratio
is below one. Intervals are per comparison. They do not account for
multiple testing, CPU placement or systematic effects from code alignment.

## Frozen PolyBench comparison

The production revision for this evaluation is
`90d0f2feb1150dcacd1fb38bc670eeb89f251585`. The direct comparator is
`5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1`. Freeze both before writing
the three transfer applications. Training and historical observations
have no weight in these measurements.

* Rebuild both qualification drivers and the public `mech` binary.
  Verify entry and whole calls, original and decoded objects. Run
  `generality.py`, the preceding proof checks and the public build check.
  Use the upstream MINI and SMALL dimensions. The SMALL generator changes
  size parameters in local copies only. Keep upstream C sources local.
* Build one additional compiler from a disposable source copy. Compare
  its open gates with the unmodified compiler by object and packet hashes.
  Disable a single proof for each of the paired updates, two prefix cases,
  guarded windows, carried rows, reduction consumption and two wide product
  cases. A bypassed proof can expose another valid optimization. If the
  disabled compiler fails, retain the failure. Reuse a worker only when
  the object and packet coincide under the same host.
* For MINI, measure reviewed Mech, revised Mech, strict C, the revised CLI
  executable and applicable disabled variants. For SMALL, measure revised
  Mech and strict C. CLI and qualification objects must agree. Validate
  complete outputs separately at each boundary.
* Use a single campaign with 24 blocks, seed 531004. Shuffle all dataset,
  program and boundary triples, then shuffle the workers and all cyclic
  rotations within each triple. Every executable occupies each position
  once per block. No rejection of outliers, optional stopping or retries
  based on ratios. Keep the commands, hashes and every sample. A failed
  validation invalidates that campaign.
* Report ratios of medians and paired speedups. Use 5,000 common draws
  of 24 whole blocks with replacement, seed 531005. The marginal interval
  uses ranks 125 and 4,876. For a simultaneous band, take each log ratio's
  bootstrap standard error and the 95th percentile (rank 4,750) of the
  maximum absolute standardized deviation from the observed log ratio.
  Multiply each standard error by this critical value, construct the
  symmetric log interval and exponentiate. Do this separately for MINI
  and SMALL, jointly over both boundaries of all 30 revised workers.
  Zero estimated variation cannot establish simultaneous confidence.
  Claim full parity only if all 60 upper limits are strictly below 1.
  Report individual CLI ratios separately. The bootstrap estimates
  sampling uncertainty on this machine with these linked binaries.
  It cannot account for uncontrolled core placement or layout bias.


### Preflight correction

The first CLI check exposed a generated Rust integer-width error for a
borrowed matrix layout. Comparing objects also exposed a selected suffix
taking priority over an overlapping, longer two-product proof. Both are
corrected in the frozen revision above. No timed comparison or new transfer
application preceded the correction. The sampling rule is unchanged.

### Separate stencil diagnostic

Both preregistered directional filters missed the paired path during
preparation. Keep those cases in the main analysis. Separately compare
a literal and a runtime endpoint on the same signal at 8, 16, 24 and 32
interior pairs (widths 18, 34, 50 and 66). These sizes span the AArch64
register budget used by the proof. `compare.py prepare --filter-diagnostic`
selects these additional cases under a separate output directory. The
dimensions were selected after examining eligibility. This is a mechanism
test only. There are no subsequent compiler changes for this experiment.
