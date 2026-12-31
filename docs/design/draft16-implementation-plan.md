# Draft 16 implementation and verification plan

## Work list for PR #1030

The [six remaining areas of work](measurements/draft16-platform.md#remaining-work)
cover the combined release. Run `python3 -B scripts/draft16_merge_progress.py --status`
to see the current task and the last tested revision. The original language
score excludes native integration, temporal and activation cases, platform
tests and release review.

<!-- draft16-progress -->
**99.6% verified** · 282 of 283 groups complete · 1 partial · 0 unverified

<!-- draft16-temporal -->
**Temporal coeffects** · 0 of 22 cases complete · 22 open · 22 partial · 0 unverified
<!-- /draft16-temporal -->

<!-- draft16-activation -->
**Activation triggers** · 0 of 12 cases complete · 12 open · 12 partial · 0 unverified
<!-- /draft16-activation -->

**Activation extension added December 30, 2026** · [§11.9.4 A01–A12](draft16-temporal-coeffects.md#1194-activation-conformance)
tracks the [five source fixtures](../../src/engine/tests/fixtures/activation),
transactional pairing and cross-route checks in
[#1076](https://github.com/mech-lang/mech/issues/1076) under
[#1032](https://github.com/mech-lang/mech/issues/1032).
These cases add requirements to C-0603. Preserve the original group IDs and
the independent T01–T22 results. A local CPU result supplies partial evidence.
Run the restored compiler, hardware, delivery, retry and downstream gates
before closing any affected case or moving #1030 out of draft.

**Published review candidate** · [`7e6ff08499`](https://github.com/mech-lang/mech/tree/7e6ff0849960584abca43916c1cf5783b08dacec)
combines #1001, #1029, #1024, #1030, #1031 and #1020. The full encoder
passes the source checks for 83 loops, 653 effects and 1,817 row transfers.
Native address verification and the linked compressor tests remain
open under #1073. The 2,061 engine passes apply to `65acc3e996`.
See the [six remaining areas](measurements/draft16-platform.md#remaining-work)
and [the native results](measurements/draft16-platform.md#checked-encoder-and-borrowed-output).
Keep #1030 in draft until the combined build passes the release gates.

**Earlier candidate** · [`2fbe259a35`](https://github.com/mech-lang/mech/tree/2fbe259a356b89e50bf1ba507f92aa3866802847)
includes the [#1030 map changes](https://github.com/mech-lang/mech/commit/301afb9ac268abad65ffdcc4fa35f4680e69684b).
All 20 previously failing native engine map cases passed. See
[the six remaining areas of work](measurements/draft16-platform.md#remaining-work)
and [the exact checks](measurements/draft16-platform.md#checked-map-calls-and-aliases).
The 76-case native backend gate is separate from the engine library.

**Previous candidate** · [`f4f1cb518e`](https://github.com/mech-lang/mech/tree/f4f1cb518e9ea021351405a9799f0b1629cda46b)
adds checked matrix shapes in records and tuples and keeps independent
native buffer layouts from #1030 at `85c26de4bd`. See the
[engine results and remaining native work](measurements/draft16-platform.md#compiler-merge-tracker).
The [earlier candidate at `9ecf8eb4c7`](https://github.com/mech-lang/mech/tree/9ecf8eb4c70ea51eae7a34a6ed7498e4afd94a31)
adds the matrix parser repair from #1030 at `403f5ebfc9`. The focused
core and syntax checks are tracked separately from the earlier engine,
runtime and M3 results. The [combined baseline at `6d6bbadf67`](https://github.com/mech-lang/mech/tree/6d6bbadf67b5e94f3c7f70dcce98e9595c646f0e)
starts at `b195551e26` and includes all six compiler layers. Its type-system
changes correspond to draft #1030 through `20f80a7bfc`. The follow-up
work in [#1076](https://github.com/mech-lang/mech/issues/1076) covers
replacement by semantic identity, typed repeated names, selected blocks,
aliases, explicit steps and schema growth. Keep the [component tree
IDs and qualification results](measurements/draft16-platform.md#published-combined-candidate)
together. A later code change needs a fresh run of each affected gate.

**December 30 stack review** · Rebuild the net layers from `integration/v0.4`
at `b195551e26` in order. Preserve the target profile limits in
[#1072](https://github.com/mech-lang/mech/issues/1072) and the native
invocation and packaging contracts in
[#1073](https://github.com/mech-lang/mech/issues/1073). Recheck the
common compiler with the paired-axis parser repair, then replay
[#1074](https://github.com/mech-lang/mech/issues/1074) and the remaining
[#1020](https://github.com/mech-lang/mech/pull/1020) operations.
Use one public source compiler and one ownership rule for each operation.
Require checked entry, charged context reuse, prepared sampling and an
independent compressor comparison before crediting
[#1024](https://github.com/mech-lang/mech/pull/1024). Keep the
[merge tracker](measurements/draft16-platform.md#compiler-merge-tracker)
and the native CI failures separate from language coverage.

**Scope added December 30, 2026** · Proposal A adds §11.9.3 T01–T22 to
C-0603 under [#1032](https://github.com/mech-lang/mech/issues/1032). The
original 283 groups keep their IDs and denominator. Earlier results give
no credit for these 22 cases. Each needs production evidence on the rebuilt
type-system candidate and another check after the array layer lands.

**Revised Proposal A** · The [language rules](type-system-draft16.md#temporal-requirements-in-kirbies)
and [integration addendum](draft16-temporal-coeffects.md) allow conjunctions
and allow historical data alongside a required current contribution.
T01, T02, T09, T14 and T18 retain their original locators. Keep all T01–T22
open until the rebuilt production evidence exists. Require explicit producer
and activation contracts for simultaneous observations. Track callback
selection during compilation, activation and subsequent turns.

Follow the [compiler merge tracker](measurements/draft16-platform.md#compiler-merge-tracker)
for previous and current failures. The [joint activation](draft16-temporal-coeffects.md#a-joint-observation-in-t08-and-t21)
checks both versions against one admitted batch. Retain the first-use,
suspension, retry and [composed packet tests](../../hosts/gpu/tests/support/temporal_flight.rs)
on the rebuilt stack. A dormant handler must leave an absent port alone.
A selected consumer must check its own producer even when a sibling
branch has a successful check. Verify that decoded programs reject a
missing combined declaration before any reads or deliveries.

Keep the [shared checker and emitter](measurements/draft16-platform.md#standalone-expressions-and-state-machines)
as the only place to lower temporal requirements. Verify that dormant
branches skip checks and that a selected branch checks the first protected
use in order. Exercise GPS/IMU, EKF and array N-body. Inspect actual generated operations, storage
and checks with optimization disabled and enabled on each applicable
backend. Measure recomputation, allocation, scheduling and live checks
separately. Record unchanged costs and regressions alongside any savings.

First compare the [fixed rate](../../src/engine/tests/fixtures/temporal/03-fixed-call.mec)
with the [tick writer](../../src/engine/tests/fixtures/temporal/04-live-call.mec).
Require the exact argument and writer diagnostic, a successful incremental
edit back to the control and identical results through a decoded interface.
Then verify event bounds, current samples, callbacks, aliases and rollback.
Compare source, artifacts and bytecode with optimization off and on. Record
actual placement, state, deliveries and retry. A parser pass earns no credit.
Use `python3 scripts/draft16_progress.py --case C-0603` for individual cases.

Each required group in the [case ledger](measurements/draft16-platform.csv)
counts once. A group earns credit when its parent and **every** recorded
subcase have a completed outcome, test, observation and revision. An expected
refusal counts at its required phase. Partial evidence earns no credit.
This measures documented coverage. It does not estimate engineering time or
predict CI results.

**What would 283/283 buy us?** We could point to a test and an observed
result for every recorded Platform requirement. For example, a programmer
could pass a shorter row to a recursive call and rely on the new width.
Changing the element type or unit in that same call would be rejected.
Together those outcomes earn **one** group (C-0463).

A failed turn can have several obligations. For C-0559 the odd count must
abort, preserve one original owner, dispatch nothing, clean up staged
allocations once and allow an even retry to commit one successor. The combined
coordinator test exercises each obligation. C-0562 earns a separate point.
If the receiver applied the first of two sends and its reply was lost,
a restarted host must hold the second send until it resolves the first.
A fresh process now does so with the synchronous resident journal.

**What did one point buy us?** For C-0589 a host can switch a running
program to a logger that writes once. A replacement that writes twice
fails before it runs. The next turn still runs the first logger. We tested
that behavior with a Mech function and with a registered host callback.
A decoded interface with missing write evidence is refused.

**How does a group move?** For C-0583 the compiler could already count
two writes in a single call and prove a pure loop with a live trip count
silent. The group stayed open until a real writer could run three times
through a replaceable slot. Now `"x" |3> slot(@out, _)` delivers three
lines with three records. Two records fail reservation. Each of the two
linked writers has a separate send site on each iteration.

**What still earns zero?** C-0603 covers checking values and calls.
Evidence for an individual arithmetic expression cannot establish that
all source routes check the same operations and effects before use.
Compare it with the completed suspension checks using
`python3 scripts/draft16_progress.py --case C-0603 --case S-0830`.

The ledger records the revision of each observation. A newly discovered
missing case can reopen its group. Even at 283/283, a release would need a
fresh run on the proposed revision, review of the shared compiler path,
backend qualification and green integration checks.

<details>
<summary>What did the tests demonstrate?</summary>

<!-- draft16-outcomes -->
| Observed outcome | Completed groups |
| --- | ---: |
| Result published | 236 |
| Compile rejection | 159 |
| Admission rejection | 13 |
| Turn aborted | 63 |
| Regression passed | 30 |

These rows overlap. Each of the 282 distinct completed groups earns one point, even when it covers several outcomes.
<!-- /draft16-outcomes -->

The stages come from the [ledger](measurements/draft16-platform.csv).
For example, a valid store, a rejected constant and an aborted live
store can belong to one requirement. A regression records a control
such as a formatting or compiler check. To inspect individual cases, run
`python3 scripts/draft16_progress.py --by-outcome --case C-0559`.

</details>

<details>
<summary>Verification by section</summary>

Each group appears under the section containing its assertion. The overall
percentage uses the total number of groups, so sections with more cases
contribute more. Unverified means the ledger lacks evidence for that group.

<!-- draft16-sections -->
| Scope | Verified | Complete | Partial | Unverified |
| --- | ---: | ---: | ---: | ---: |
| §§1–2 Syntax, names and modules | 100.0% | 12/12 | 0 | 0 |
| §3 Parameters and shapes | 100.0% | 7/7 | 0 | 0 |
| §§4–5 Numbers, units and refinements | 100.0% | 30/30 | 0 | 0 |
| §§6–9 Calls, authority, ownership and turns | 100.0% | 26/26 | 0 | 0 |
| §10 Worked examples | 100.0% | 4/4 | 0 | 0 |
| §11.1 Revised compiler baseline | 100.0% | 30/30 | 0 | 0 |
| §§11.2–11.3 Interfaces, syntax and inference | 100.0% | 33/33 | 0 | 0 |
| §11.4 Numeric and dimensional results | 100.0% | 48/48 | 0 | 0 |
| §§11.5–11.8 Calls, bounds, names and scope | 100.0% | 46/46 | 0 | 0 |
| §11.9 Combined cases, recovery and write limits | 100.0% | 41/41 | 0 | 0 |
| §§12–13 and Appendix A Implementation and migration | 83.3% | 5/6 | 1 | 0 |
<!-- /draft16-sections -->

</details>

<details>
<summary>Where the remaining groups are tracked</summary>

Each group links to the issue on its main assertion. The largest remaining
counts come first. The percentages show the share of assigned groups with
evidence. Issue closure and CI checks are tracked separately.

<!-- draft16-issues -->
| Issue | Verified | Complete | Partial | Unverified |
| --- | ---: | ---: | ---: | ---: |
| [#1034](https://github.com/mech-lang/mech/issues/1034) · 1 left | 75.0% | 3/4 | 1 | 0 |
<!-- /draft16-issues -->

</details>

<details>
<summary>What each open group requires</summary>

Each row gives the whole requirement. Partial means some evidence is
already recorded. Unverified means we still need evidence. Neither status
by itself establishes a bug. Run `python3 scripts/draft16_progress.py --remaining`
to list these groups or use `--case` with a group ID for its individual
observations and missing checks.

<!-- draft16-remaining -->
| Group | Evidence | Required behavior | Issue |
| --- | --- | --- | --- |
| C-0603 · §12.2 | partial | Enforce conversions, witnesses, ownership and provider access before use | [#1034](https://github.com/mech-lang/mech/issues/1034) |
<!-- /draft16-remaining -->

</details>

<details>
<summary>How to reproduce the percentage</summary>

The [counter](../../scripts/draft16_progress.py) fixes the 307 original
locators at `7e6bf7f6fa`. It excludes nine headings or background entries
and four deferred entries, then groups eleven shared setups with their
assertions. That leaves 283 groups. Adding a `P-` probe has no effect.
A new required subcase can reopen a group. Update the parent when the
evidence for the full requirement changes.

```sh
python3 scripts/draft16_progress.py --by-section --by-issue --since 7e6bf7f6fa
python3 scripts/draft16_progress.py --write
python3 scripts/draft16_progress.py --check
```

To inspect the evidence behind two groups, try
`python3 scripts/draft16_progress.py --case C-0463 --case C-0559`.
The report shows the expected behavior, what happened, the tests and the
revision. A subcase such as `C-0559.4` shows the whole group. A related
control on an open row can tell you what has been exercised so far.

For a trend over time, run `python3 scripts/draft16_progress.py --history`.
It reads first-parent ledger commits starting at `7e6bf7f6fa` and also
shows local changes that affect the score or group status. The points
column uses the original counts before rounding. The comparison with
`--since` names every group that advanced or regressed.

To check citations, run `python3 scripts/draft16_progress.py --audit-references`
in a checkout with the cited Git history. The audit checks whether the named
Rust functions exist at their cited revisions and whether the documented
CLI controls appear in the report. It cannot verify assertions, identify
duplicate function names or rerun tests.

The starting ledger had 118 complete groups (41.7%). The counter checks
recorded evidence and the work list. Rerun the tests to verify the code.

</details>

**Release checklist.** On 29 December the [tracker](https://github.com/mech-lang/mech/issues/1032)
had 19 of 38 required issues closed (50.0%). The open work comprises 11
language and qualification issues, five CI issues and three stack issues.
Four follow-ups are outside that count.

**Current checkpoint.** [Standalone and document entry points](measurements/draft16-platform.md#standalone-expressions-and-state-machines)
consume the same verified decisions. All 1,548 tests in the standalone
comparison passed on the public paths. The [retirement audit](measurements/draft16-platform.md#standalone-expressions-and-state-machines)
found none of the former emitters. C-0603 still needs the qualification
run on the combined candidate, followed by the downstream array recheck.

**Earlier checkpoint.** [Source and serialized clients](measurements/draft16-platform.md#source-and-serialized-clients)
give the same decisions, owner, rollback and ordered delivery for C-0653.
[Matching columns](measurements/draft16-platform.md#matching-columns-and-live-bounds)
complete C-0610. All four standalone kernels match on Apple arm64.
The live index probes and [provider checks](measurements/draft16-platform.md#terminal-streams-and-provider-views)
give partial evidence for C-0603. A common document planner still
dispatches to separate checking paths.

**Earlier checkpoint.** [Input admission](measurements/draft16-platform.md#admission-of-finite-input-values)
and [stability across a failed resume](measurements/draft16-platform.md#stability-across-a-failed-resume)
complete S-0377 and S-0830. Invalid samples leave a good queued
value intact. A retry sees the current guard and the saved arguments.

**Earlier checkpoint.** [Scaling record fields and exact products](measurements/draft16-platform.md#scaling-record-fields-and-exact-products)
completes S-0263 and S-0552. A direct conversion and an explicit
intermediate store produce distinct binary32 values. A floating return
cannot conceal an earlier rational overflow.

**Earlier checkpoint.** [Optional lane grouping](measurements/draft16-platform.md#optional-lane-grouping)
completes S-0836. Changing the divisor while keeping the same row shape
can change which error comes first. Both schedules preserve the error
order, the previous result and the order of the writes on retry.

**Earlier checkpoint.** [Lifetime of physical readers](measurements/draft16-platform.md#lifetime-of-physical-readers)
completes S-0867. Two device submissions keep storage reserved after
the owner goes away. A reusable arena offset cannot back a retained
output. A snapshot of dedicated storage stays readable.

**Earlier checkpoint.** [One saved ticket](measurements/draft16-platform.md#cli-suspended-ticket)
completes S-0854. A suspended machine returns 7. Consuming its ticket
twice fails during compilation. Aborting a resume leaves the original
ticket available. A committed successor rejects the previous wakeup.

**Earlier checkpoint.** [Measurements across suspension](measurements/draft16-platform.md#measurements-across-suspension)
complete S-0571. A machine can save a reading in centimeters, then prove
that the resumed reading is a whole number of meters before calling a
helper. If the program instead proves the old reading divisible by 100,
saves a different reading and tries to rely on that proof, compilation
fails. An explicit binding can defer the check until the machine resumes.
Compare the cases with
`python3 scripts/draft16_progress.py --case S-0571 --case S-0836`.

**Earlier checkpoint.** [Powers of measured values](measurements/draft16-platform.md#powers-of-measured-values)
earn one group, S-0509. Squaring a side of 15 meters gives an area of
225 square meters. In an unsigned eight-bit result, 16 meters would
overflow. The turn fails twice and both times readers still see 225.
A valid retry with 12 meters publishes 144. The tests also cover what a
caller can depend on when the result unit changes, from square centimeters
to square meters or from meters to inverse meters. See
`python3 scripts/draft16_progress.py --case S-0509`.

**Earlier checkpoint.** [Measurements as collection keys](measurements/draft16-platform.md#measurements-as-collection-keys)
earn one group, C-0390. A map can keep three nearby inch and meter values
apart until a programmer chooses a storage unit. Converting them all to
binary64 meters deliberately loses that distinction. Checking scalar
comparisons alone left this group open. Use
`python3 scripts/draft16_progress.py --by-outcome --case C-0390` to see
the lookup results and what happens when a tick creates a duplicate.

**Earlier checkpoint.** [Dependent intervals across calls and turns](measurements/draft16-platform.md#dependent-intervals-across-calls-and-turns)
earn one group, S-0324. A helper that accepts an index checked against
a row can pass it to a separately compiled function. If the row changes,
the old measurement cannot authorize a read. Two failed attempts preserve
the committed state and delivery history. A valid retry succeeds. This
includes the [earlier endpoint controls](measurements/draft16-platform.md#checked-intervals-and-measurement-contracts).
Each complete group moves the overall score by about 0.35 percentage
points. Reproduce this one with `python3 scripts/draft16_progress.py --case S-0324`.

**Earlier checkpoint.** [Taking an item from a queue](measurements/draft16-platform.md#consuming-provider-inputs-in-a-resident-turn)
costs one write. An invalid result leaves the item available. Switching the
callback and retrying took that same item once. A process restart inside
preparation, cancellation or commitment recovered the original decision.
The live cases and the decoded contract together earn C-0586.
[The imported relay](measurements/draft16-platform.md#separately-compiled-relay-and-client)
earns C-0546. Revocation during preparation cancelled the reservation.
After retry, both deliveries arrived in order.
[Two clients sharing one issuer](measurements/draft16-platform.md#independent-clients-and-one-ticket)
earn S-0871. Independent journals cannot prevent two requests on their
own. The provider admits only one redemption, even after a process exits.

**Earlier checkpoint.** [What a client can check without the body](measurements/draft16-platform.md#what-a-client-can-check-without-the-body)
completes S-0678. A separately compiled caller can rely on the order of
a guard, an assignment and an observation. A missing provider requirement
or a changed ownership mode prevents admission. Both arms of a row result
now agree on storage even when only one arm builds a collection. All 31
groups assigned to [#1035](https://github.com/mech-lang/mech/issues/1035)
have evidence. At that point [#1042](https://github.com/mech-lang/mech/issues/1042)
still needed a live queue operation, recovery and full write accounting.

**Earlier checkpoint.** [Kind arguments and lexical captures](measurements/draft16-platform.md#kind-arguments-and-lexical-captures)
adds four groups. An imported function that reads its own [2 3] m row
still returns 9 m when adding 4 m, even if the caller uses the same
name for [11 12] m. Passing a kind into two specializations retains the
exact integer and the unit. A stale owner in the second call on a line
is reported at that call. Reordering imports preserves both the error
and the last successful delivery. At that checkpoint 30 of 31 groups for
module boundaries had evidence.

**Earlier checkpoint.** [Public sizes across opaque calls](measurements/draft16-platform.md#public-sizes-across-opaque-calls)
adds seven groups. A caller can demand two equal widths while the module
keeps its readings private. After a callback shortens just one row, two
attempts fail and the last committed counter stays at one. Restoring the
callback advances the counter to two. The graph checks two independent
rows once and needs no width comparison for a row and its alias.
All 16 groups assigned to [#1036](https://github.com/mech-lang/mech/issues/1036)
have evidence.

**Earlier checkpoint.** [Matrix storage and numeric receivers](measurements/draft16-platform.md#matrix-storage-and-numeric-receivers)
adds two groups. Ten additions of a binary64 step of 0.1 to binary32
state reach the same final word through plain and compound assignment.
Dividing two lengths retains the exact rational quotient. Dividing two
integers whose units have already canceled uses integer division. Signed
zeros and subnormals survive aliases, rows and bytecode. The 126 state
tests include a live shape mismatch that fails twice before a valid
retry. The extra tests for each behavior add no extra points.

**Earlier checkpoint.** [Provider assignments and shared observations](measurements/draft16-platform.md#provider-assignments-and-shared-observations)
adds five groups. A single sample of 3 m supports two aliases, two
assignments and two sends. The provider sees 3, 7, 7 and 8 in order.
After a failed turn the provider still has the last committed value.
One group checks that a recursive summary retains the read, both kinds
of write and the possibility of failure even when its write count is
unknown. The other four cover independent permission checks, sampling,
captured payloads and write counts.

**Earlier checkpoint.** [Counted calls and recursive observations](measurements/draft16-platform.md#counted-calls-and-recursive-observations)
adds four groups. A program can choose between a silent function and a
one-write logger and use the result in a one-write slot. A recursive
reader can keep a read-only contract. Diagnostics identify the operations
that exceed a write limit. An indexed quantity store evaluates the
selector once and preserves the prior row on failure. A sample can commit
when a division on a different clock would fail.

The five remaining groups in [#1042](https://github.com/mech-lang/mech/issues/1042)
include counting writes inside a loop. A loop with a live trip count and a
pure body has verified evidence for zero writes. A loop with three calls
to a one-write provider still needs execution support. That group earns
zero until both cases and the two-send control have qualifying evidence.

**Earlier checkpoint.** [Callback replacement and scoped size witnesses](measurements/draft16-platform.md#callback-replacement-and-scoped-size-witnesses)
adds eight groups. A separately compiled client retains the send requirement
of its callback after decoding. Named and compact callback types use the
width provided by their enclosing declaration. A live speed calculation
changes from 12 to 6 m/s when elapsed time doubles. At that point nine callback
groups remained, including combining alternative writers and accounting
for queue removal.

**Earlier checkpoint.** [Restart after a lost reply](measurements/draft16-platform.md#restart-after-a-lost-reply)
adds two groups. The child process exits at six points around preparation,
acceptance and dispatch. A fresh runtime opens the journal and loads
bytecode. The prior owner survives cancellation. The successor survives
a lost reply, and a later send waits for the first outcome. A competing
policy update cannot split the decision. Of the 73 groups left, 24 have
partial results and 49 lack qualifying evidence.

**Earlier checkpoint.** [Recovering a turn](measurements/draft16-platform.md#recovering-a-turn-with-a-participant-and-two-sends)
added five verified groups. Two attempts to store half of 5 m in whole
meters each released two staged payloads. Neither sent a message or
advanced the encoder. Retrying with 6 m stored 3 m and advanced it once.
The same test ran through source, artifacts and decoded bytecode across
four executors with both optimization settings.

**Previous checkpoint.** [Immediate receivers and set migration](measurements/draft16-platform.md#immediate-receivers-and-set-migration)
added two groups. Adding 0.5 m to 1 ft directly in centimeters and converting
the sum from meters differ by one binary64 step. The checked cases also
distinguish an obsolete set operation ID from a rebuilt artifact.

[Distribution and module layout](measurements/draft16-platform.md#distribution-and-module-layout)
passed local checks. The [hosted distribution job](https://github.com/mech-lang/mech/actions/runs/52444783361/job/162236577043)
also passed. The previous GPS/IMU run passed 118 tests. The live arithmetic
control ran on the interpreter, resident CPU, JIT and Apple M3 Metal.
These reruns earned no additional language credit.

The [unit and width update](measurements/draft16-platform.md#scoped-unit-names-and-live-widths)
previously added seven groups. A centimeter result stored as binary32
retains that rounding when a function widens it to binary64.

**Prior checkpoint.** [Ownership across a failed turn](measurements/draft16-platform.md#observable-ownership-across-a-failed-turn)
adds three groups for transfer markers, the encoder calls and a retained
successor. The encoder moved from position 7 to 8. Two failed attempts
left it at 8. After changing the callback, the next tick committed 9.
The position shows whether a failed turn leaked an increment. A separate
test rejects a missing successor before activation.

**Earlier checkpoint.** [Checked activations and host limits](measurements/draft16-platform.md#checked-activations-and-host-limits)
add three groups for writer restrictions, finite-use grants and delivery
budgets. A one-send writer can satisfy its contract and still exceed the
host byte budget. A 100 KiB message failed at 96 KiB and delivered at
256 KiB. C-0588 also requires the right path, payload and live grant.
At this checkpoint C-0586 lacked evidence for removing a queued item
and resolving its decision.

**Earlier checkpoint.** [Callback results, guards and delivery](measurements/draft16-platform.md#callback-results-guards-and-delivery)
add nine verified groups. A function can send a line, return a quantity
and let the caller continue arithmetic on it. If a live store fails
after two sends, both were staged and neither is delivered. Moving the
same store before them leaves zero staged. The earlier committed value
survives both failures. Those observations, rejection at a one-write
binding and a successful retry together earn C-0587. They do not
establish cleanup of a prepared external resource under C-0559.

**Earlier checkpoint.** [Context arguments and restricted reads](measurements/draft16-platform.md#context-arguments-and-restricted-reads)
add three verified groups. A helper can read through a declared context
and pass it to another helper. With the host granting access to both CLI
arguments, a view restricted to the first returned `north`, the wider
view returned `south` for the second, and a forbidden read caused zero
provider observations. The narrow and wide outcomes together earn C-0409.
Staged assignment visibility still needs evidence for S-0781 and C-0411.

**Previous checkpoint.** [Live matrices and call boundaries](measurements/draft16-platform.md#live-matrices-and-call-boundaries)
add five verified groups in §11.9. The compiler can now check two
independently filtered rows at their actual sizes. A mismatch aborts
the turn with the last committed row still visible.

**What changed for a caller?** A parameter requiring whole meters can
accept centimeters when the program proves divisibility by 100. Without
that proof, the author can request a checked binding. On a live input
of 100 cm the function runs once and returns 1 m. On each attempt with
101 cm, the binding fails before entry and the output stays at 1 m.
All of this evidence counts together as C-0481. The other four groups
cover range, refinement, floating overflow and addition before storage.

The [44 CLI comparisons](measurements/draft16-live-matrices.csv)
and extra matrix regressions have no separate weight. Of the 41 groups
in §11.9, 17 remain open, including additional callback contracts.

### Verified milestones

- [Matrix operations and tick publication](measurements/draft16-platform.md#matrix-operations-and-tick-publication)
  added eight groups for broadcasting, promotion, units and rounding.
  All [54 paired CLI programs](measurements/draft16-promotion-pairs.csv)
  agreed on acceptance after the change. Eleven had differed.
- The public checker uses the canonical document collector. Root and
  hidden fences participate in the same scope. Named and disabled fences
  cannot shadow an active unit. Imports keep their declaration identities,
  and different contracts under one producer name fail before binding.
  The [paired CLI comparison](measurements/draft16-platform.md#nominal-identity-and-enum-declarations)
  checks the effect of adding an unrelated unit to 55 programs.
- Stored specializations keep the selected implementation through aliases,
  forwarding, packet and tick handlers. Named arguments evaluate in source
  order. The verifier checks their positions before graph emission.
- The [catalog and projection cases](measurements/draft16-platform.md#configured-catalog-calls-and-projections)
  share overload selection. The [63 paired CLI programs](measurements/draft16-catalog-pairs.csv)
  went from 32 acceptance differences to zero when adding an unrelated unit.
- The [scalar compiler change](measurements/draft16-platform.md#shared-scalar-decisions-and-numeric-output-identity)
  reduced differences caused by an unrelated unit declaration from 16 to
  zero in [97 paired CLI programs](measurements/draft16-numeric-pairs.csv).
- The reference evaluator is test-only. The legacy type switches are gone.
  The Platform parser supplies source locations. The existing resident graph,
  bytecode and coordinator execute the supported programs.
- The [seven composition probes](measurements/draft16-platform.md) cover
  fixed and wildcard receivers, dependent results, a live scalar witness,
  exact call scaling, callback selectors and Boolean table cells.
- Production tests cover mixed-scale matrix arithmetic, comprehensions,
  records, the opaque scan, complex quantities, clock and scene I/O,
  tuple positions and optional payloads. See [#1045](https://github.com/mech-lang/mech/issues/1045)
  through [#1051](https://github.com/mech-lang/mech/issues/1051) and
  [#1062](https://github.com/mech-lang/mech/issues/1062) through
  [#1069](https://github.com/mech-lang/mech/issues/1069).
- A bounded callback can switch between linked silent and one-send targets.
  A rejected replacement leaves the last admitted target active. The
  [general callback issue](https://github.com/mech-lang/mech/issues/1042)
  remains open.

### Current migration and remaining work

| Order | Work | What still needs proof |
| --- | --- | --- |
| **1 · In progress** | [Checked operations](https://github.com/mech-lang/mech/issues/1034) | Ordinary scalar and linked arithmetic share a planner and emitters. Extend the same checks to the remaining catalog calls, receiver conversions, indexed updates and verifier exits. Compare [range evidence](https://github.com/mech-lang/mech/issues/1070), failure order and public schemas. |
| **2 · In progress** | [Document forms and imports](https://github.com/mech-lang/mech/issues/1033) | The [exported interface cases](https://github.com/mech-lang/mech/issues/1035) have evidence for all 31 groups. Use the same environment across mixed roots, enum matches and interactive edits. Check the remaining document forms through the common frontend. |
| 3 | [Expressions, places and collections](https://github.com/mech-lang/mech/issues/1036) | Use the same traversal for selections, activated filters, live shape equations, tuple returns and scatter. Complete [numeric boundaries](https://github.com/mech-lang/mech/issues/1043) and [explicit dimensional operations](https://github.com/mech-lang/mech/issues/1037). |
| 4 | [Calls and ownership](https://github.com/mech-lang/mech/issues/1039) | Unify argument checking and transfer. Test partial moves, valid remainders and invalidated evidence across later versions. |
| 5 | [Control and callbacks](https://github.com/mech-lang/mech/issues/1042) | Generalize bounded calls, [provider authority](https://github.com/mech-lang/mech/issues/1038) and [selected checks](https://github.com/mech-lang/mech/issues/1071) through normal control blocks and comprehensions. The checked document now shares one emitter with its tick and packet handlers. Finish integrating it with ordinary document calls. |
| 6 | [Transactions and recovery](https://github.com/mech-lang/mech/issues/1040) | [Uncertain delivery across restart](https://github.com/mech-lang/mech/issues/1041) and decision recovery now have production tests. Recovery across independent clients now has a single-ticket test. Verify suspended state and stability across dependencies. |
| 7 | [Compiler cutover and qualification](https://github.com/mech-lang/mech/issues/1044) | Remove the document selector and remaining independent typed lowering. Compare source, compiled artifacts and decoded bytes, both optimization settings and applicable executors. Require independent expected outcomes and actual dispatch evidence. |

### Review stack

The local rehearsal orders [#1001](https://github.com/mech-lang/mech/pull/1001),
[#1029](https://github.com/mech-lang/mech/pull/1029),
[#1030](https://github.com/mech-lang/mech/pull/1030) and
[#1031](https://github.com/mech-lang/mech/pull/1031) over `integration/v0.4`.
Rebuild and qualify the cumulative candidates after compiler changes. Keep
the [compact](https://github.com/mech-lang/mech/issues/1072),
[native](https://github.com/mech-lang/mech/issues/1073) and
[array](https://github.com/mech-lang/mech/issues/1074) checks separate from
the [CI failures](measurements/draft16-platform.md#ci-controls) in #1052–#1057.
Keep the PR in draft until the required cases and checks pass. Maintainers
decide when to merge.

Track readable schemas, standalone physics, synchronous Metal and resource
experiments separately in #1058–#1061. MechScript is deferred.

## Earlier demonstrations and controls

The first demonstration asks whether a host can plan a turn with eight action slots while allowing separately compiled callbacks to change. The second asks how much work the checker can remove from 1,080 additions of same-unit readings. The [GPS/IMU replay](measurements/gps-imu.md) tests six passes independently in the reference evaluator across four numeric backends. The compiled graph has a separate acceptance gate. Keep performance measurements and language conformance separate. A type error must have the same outcome with every optimization disabled.

The parent is `codex/clbg-native-unification` at `2c084ec712`. [Run the examples and conformance suites](type-system-draft16.md) or [inspect the measured results and raw samples](measurements/draft16.md).

## Platform integration after ce6b77b561

Keep [#1030](https://github.com/mech-lang/mech/pull/1030) in draft.
The [migration report](measurements/draft16-platform.md) records the starting
failures, commits, duplicate code removed, test commands and outstanding
decisions. The [case ledger](measurements/draft16-platform.csv) and
[tracker](https://github.com/mech-lang/mech/issues/1032) separate observations
from required work. A case with only a related control remains unverified.

The [integer receiver comparison](measurements/draft16-platform.md#integer-receivers-and-initial-values)
covers proven intervals, a changing divisor and two consecutive failures.
Compare the result schema as well as the value. Keep initial evidence out
of later turns. Use `compare_bytecode_turns` for paired measurements of
deterministic programs with a visible result.

The [tuple and optional row checks](measurements/draft16-platform.md#checking-axes-through-tuples-and-options)
use the existing graph assertion at call entry, return and storage. Keep
`fresh_tuple_extents`, `nested_receiver_extents` and
`absent_payload_has_no_result_axis` as controls alongside the
[independent rectangular axes and checked live expressions](measurements/draft16-platform.md#independent-dimensions-and-live-size-expressions).
Keep a 2×3 to 3×2 transition as the equal-element-count control. Require the actual selected width even when the caller
only projects the first member. Check closed arithmetic with
`closed_rational_operations_fail_before_activation`. Keep mutable initial
values separate from immutable evidence.

The [exact receiver tests](measurements/draft16-platform.md#exact-stores-argument-checks-and-tuple-positions)
cover stored float magnitudes, signed limits after rational reduction,
independent argument diagnostics and tuple member conversions. Track live
shape equality separately from member selection. Continue to require the
first failure and unchanged output on a repeated failed turn.

The [current publication and quantity evidence](measurements/draft16-platform.md#nominal-publication-and-checked-quantities)
covers opaque identities, the independent scan observations and exact complex
arithmetic. Keep the CLI catalog test separate from the full runtime build.
The latter enables numeric features the CLI can omit. Continue testing fresh
detached loaders and the public input boundary as the two frontends converge.

The [receiver and native checks](measurements/draft16-platform.md#checked-receivers-and-native-boundaries)
exercise repeated addresses, exact arithmetic in the CLI profile, finite
admission of native collections and record fields across specialized calls.
Keep explicit casts separate from implicit whole-number stores. Run
`host_scaling_at_binary64_limits` for live argument entry and
`checked_platform_composition` for changing filtered populations, empty
iteration and captures. A zero body count on conversion failure does not
yet prove that an affine argument remains available. That combined test
belongs with the ownership and recovery work.

The §11.1 parity fixtures compare a program alone and with an unrelated
unit declaration. Keep the same checks for explicit context arguments,
narrowed views, integer bounds, callable aliases, lambda captures and
catalog availability when migrating the remaining ordinary compiler
decisions. Use `revised_compiler_baseline`, `source_context_obligations_precede_host_access`
and `checked_call_boundaries` for the corresponding production controls.
The latter includes all four numeric configurations on a supported host.
The ledger distinguishes the value of the heading example from a proof
that the compiler could remove every redundant range check.

The retained document now supplies expression operands directly to the
semantic checker. Concrete bodies are verified before graph construction.
Keep migrating ordinary documents, handlers and function plans to the same
checked uses. Remove an old decision only when both its positive and negative
cases reach the existing graph or fail at the required earlier stage.

## Expression boundaries under §§1.5 and 4.2.1

In `x<u32> := 5 / 2 * 2` the division is an operand of multiplication.
Its open operands default to binary64, giving 2.5. The product stores as
`5u32`. The same holds with parentheses around the division. A direct
`x<u32> := 5 / 2` uses the receiving representation and gives `2u32`.
An explicit peer in `5u32 / 2 * 2` selects integer division and gives
`4u32`. The single rational token `1/2` remains distinct from division.

## Size and call boundaries after 63e30a030c

Keep the [seven production regressions](measurements/draft16-call-boundaries.md)
in the release gate. Check input witnesses before entering a body, a named
output before its first use, and every rigid axis before publication.
Compare the committed row after each failed attempt. Keep the control
that allows a fresh result to shrink. Run this suite independently of the
long physics replays. A compiler refusal and a failed live assertion test
different guarantees.

## Refactoring checks after 5b69fac79b

The [composition and latency ledger](measurements/draft16-composability.md)
records the four reproduced compiler failures, further width tests, the
six-field EKF packet contract and verification on source and both artifact
routes. Keep #1030 in draft. The checker records each receiving kind and
operation inside the concrete body being checked. The graph builder must
carry these decisions through named intermediates, arguments, helper bodies
and updates. New forms need direct, named and extracted cases plus a
failure test that checks the committed state.

## Physics and option follow-up at 14f52c001d

See the [physics ledger](measurements/draft16-physics.md) for the original
option failures, retained replacement checks, EKF validity tests, hardware
coverage and array dispatch counts. The [examples](type-system-draft16.md#step-the-physical-examples)
use the same checked operations and resident publication boundaries as other
programs. The current qualification still requires a resident coordinator.

## Follow-up at 454918c512

See the [follow-up ledger](measurements/draft16-follow-up.md) for the
starting observations, executable checks, backend counters and limits.
The implementation stays on the existing compiler, graph and coordinator.

| Decision | Where it is made |
| --- | --- |
| Direct optional stores | Literal resolution reads the payload representation before decoding. The enclosing option remains the store target. |
| Filter return | The comprehension checks the selected population against the function result before the receiving store. A new turn invalidates mutable value evidence. |
| Table conversion | A fixed source table supplies cells already rounded in its column kinds. Literal, named and retained values share the receiving conversion. |
| Guards and calls | The checker records operations and calls in a body per defining declaration and specialized signature. Guard lowering keeps the caller depth. |
| Writer capacity | Activation verifies selector exclusivity from the graph. One reduction computes independent maxima for record count and byte estimates. |
| Compact native | The resident binder supplies the checked scale witness. Cranelift emits the exact quotient and rounding step. Fixed table columns use the existing aggregate operations. |

### Physical calculations

[Step the physical examples](type-system-draft16.md#step-the-physical-examples)
to run the ten-body integrator and the three-state range and bearing EKF.
The canonical catalog owns floating-point overload selection. The checker
verifies dimensionless arguments for `math/sqrt`, `math/atan2`, `math/sin`
and `math/cos`. The checked call carries the canonical name, argument
conversions and selected result into graph construction. The lowerer
validates the distribution's declaration and emits a checked operation.
The same call rules apply to other programs using these functions.

### Follow-up verification

The two examples ran on interpreter, resident CPU, native JIT and Apple
M3 Metal. Each ran from source, compiled artifacts and decoded bytecode,
with optimizations off and on. The Metal tests extend the per-turn time
limit for scalar dispatch. The [qualification ledger](measurements/draft16-follow-up.md#qualification)
separates dispatch from CPU work, browser checks and standalone coverage.

The locked runs passed 474 core, 603 syntax, 508 compiler-only engine,
1,193 full engine, 978 runtime, 201 CLI and host, and 13 native and
hardware conformance tests. The manual source-admission profiler was
ignored. Standalone native coverage includes the scalar and fixed-table
journeys. The two physical models still require the resident coordinator.

## Composition review after 56b8a87986

The [case ledger](measurements/draft16-composition.md) gives each source
program, independent expectation and before/after result. The branch
started at the exact reviewed commit. The [journey](../../examples/draft16/journey.mec)
is a short end-to-end example of column units, indexing and dimension
arithmetic.

| Step | Changes | Decision and owner |
| --- | --- | --- |
| 0–1 | `ac6cd728ee`, `69a239bfc0`, `41d77eb217` | Core resolves the numeric operands and operation. The ordinary chain no longer forwards an outer expectation into its first nested pair. The linker inspects the import closure. The scalar and event emitters consume checked operations at recorded sites, removing event peer inference. |
| 2 | `28c1e2b5ea` | The aggregate emitter uses checked input element kinds and the table's own headers. A receiving kind no longer retypes operands or erases a column's first rounding. |
| 3 | `9cd60076fd` | Assignment lowering selects the leaf before decoding the literal. Core's store conversion plan covers nested values and map keys and values. An explicit occurrence cast retains its separate behavior. |
| 4 | `c06c9bdcc3` | The checker scopes integer scaling evidence to the guarded input. Call arguments use the caller's scope and closed constants use the defining module. |
| 5 | `80db0f078c` | Resident activation reconstructs exclusivity from the graph. Provisioning no longer equates the number of provider sites with the maximum simultaneous intent count. |
| 6 | `d4d0ea2465` | The tick builder emits ordered blocks in place of the writer-first pass. A silent alternative retains dormant requirements for preflight and replacement. |
| 7 | `84cab69920`, `6874e07c90`, `c806b37f11`, `49e0e1727b`, `9231c8d5d0`, `59e8b15cba` | Retained place updates, checked call signatures, positional filters, linked writer arguments, whole-owner transfers, output identity, independent events and numeric sends have production tests. |

### Qualification changes

`938d3cf6b0` checks the physical output against independent unit metadata
and runs grant denial and tampering tests across all writer variants.
`db018fd8d4` binds the actual compact entry ABI and exercises two
standalone scalar executables. The [dispatch and qualification record](measurements/draft16-composition.md#execution-evidence)
distinguishes the resident coordinator, JIT, Metal, browser software
adapter and standalone build. The separate `834e578ccf` repair restores
`no_std` imports in composite snapshot preparation.

### Remaining integration work

The checker records decisions for each concrete function specialization.
The scalar and row lowerers consume those records. Full occurrence and span
coverage across all lowering sites is open. The current tests cover
whole-owner forwarding, positional masks and linked terminal writers.
Partial moves with remainders, arbitrary fresh size equations, unrestricted
higher-order effectful functions, cross-client redemption and a
readable semantic output schema still need broader implementation and
qualification. Keep the PR in draft.

## What the new guarantee buys

The client compiles against the serialized relay interface. The eight calls to the same replaceable slot are independent of which body the host will install next. An eight-slot host can ask whether `module.handler_writes("tick")` is at most `Bound::Finite(8)` before activation.

| Contract for the installed callback | Can install a logger? | Can replace it with a two-send function? | Can prove an eight-action ceiling? |
| --- | --- | --- | --- |
| `no-writes(writer)` | No | No | Yes, the ceiling is zero |
| `writes-at-most(writer, 1)` | Yes | No | Yes, eight calls have a ceiling of eight |
| `writer` | Yes | Yes | No. The same call sites can issue sixteen actions after replacement. |

The new fact is the combination of a positive static ceiling and safe replacement across a compilation boundary. An unrestricted queue could also be implemented with opportunistic buffer reuse. The experiment measures the current planner's reservation policy. The contract alone gives no bound on message lengths, wall time or total memory.

## Demonstrations and decision criteria

| Experiment | Evidence available before execution | Optimization and observable prediction | Negative control |
| --- | --- | --- | --- |
| Eight replaceable callbacks | The decoded slot accepts at most one write per invocation. Eight calls in sequence give an upper bound of eight. | Reserve eight intent slots before entering a callback. Reuse empty queue storage across turns and transfer the queue at commit. On a warmed, drained queue, expect no growth and no element moves at publication. | Change only the slot to an unrestricted writer. Keep the installed implementation, grants and payloads identical. The bound must become unknown and dynamic staging must still work. |
| Same-scale row addition | Both operands have the same element representation, normalized scale and concrete extent. No refinement narrows either operand. | Resolve one arithmetic plan for the row, reuse that plan for matching lanes and still execute all 1,080 additions. Count planner calls, actual kernel lanes, allocations and requested bytes. | Change the right operand from meters to feet. Keep its physical representation. Conversion and rounding must remain visible. Compare a plain f64 row with the meter row as a storage and work control. |
| Filter and bounded history | Prove at most one append per input element for a specific body. Prove a maximum delay of two committed updates on one producer clock. | Allocate output capacity once. Retain two prior committed GPS rows. For 1,080 u16 elements bound current plus history payload by 6,480 bytes. Report snapshots, metadata, scratch, queue and readers separately. | Replace the body with an opaque fresh width, change a mask without changing its width, hold a reader over an abort and interleave IMU-only turns. No stale size proof or speculative history may survive. |
| Checked integer access | The index and the matched width have the same versions on every path. A nonzero divisor and successful remainder prove the resulting range. | Eliminate redundant bounds checks for a verified index or heading. Count checks at specialization, activation and per invocation separately. | Replace width 10 with 5, retain index 8, skip a guarded call and exercise signed MIN divided by −1. Retain all necessary failure checks. |

Only the first case requires the new public guarantee. A replaceable slot remains open even if the implementation installed during a benchmark is known. The second case measures work avoided using existing facts made explicit by Draft 16. The final two cases are follow-up experiments. Their predicted savings are hypotheses.

## Implementation sequence

1. **Establish the baseline.** Record the parent optimization commit, build profile, features, compiler, machine, device and data. Run the base corpus unchanged. Triage separately any failures that reproduce on the parent. Use one build for each paired comparison and switch optimization inside the program.
2. **Admit source once.** Resolve imports and nominal origins in defining scopes. Keep typed operations, transfer modes, input and result witnesses, scales, paths, recovery requirements and bounds in the checked interface. Round-trip the interface and link against the implementation before execution. Compare source and decoded diagnostics. Reject absent safety evidence. Preserve the document planner for artifact-owned state, external drivers, catalog operations and existing bytecode.
3. **Collect facts before optimizing.** Record every handler's bound as well as the activation bound. Add sequences, take the maximum over complete branch paths, count tests and guards, and use checked multiplication for trips. Treat unproved recursion as unknown. Associate numeric plans with the resolved operands, scale, operation and destination. Validate versions and guards before reuse. Independently record the reason an optimization was declined.
4. **Lower through the existing executors.** Keep ordered calls, checks and turn ownership in the common engine. Send eligible primitive lanes to the resident, native or GPU kernel after resolution. Preserve both input conversion and final store. Reject unsupported compiled operations before activation. Keep the reference evaluator in engine tests for differential checking. Never retry after a backend has begun executing and failed.
5. **Optimize queue staging.** Use finite counts only for optional storage planning. Preflight capacity without changing failure timing. Keep a checked dynamic path for unknown or large counts, unavailable storage and a nonempty outbox. Never infer payload bytes or authorization from the count. Roll back unpublished intents and reauthorize during dispatch. Require confirmation for an uncertain send.
6. **Optimize homogeneous rows.** Require equal normalized kinds, compatible shapes and identical rounding boundaries. Check live shapes before kernels, keep refinements and mixed scales on the general path, and verify finite output in lane order. Count plans and physical execution separately. Only consider unboxed retained storage after proving snapshot and reader lifetimes.
7. **Complete artifact coverage.** Define versioned representation for any typed operations still missing from the existing artifact, validate them on decode and compare source, bytecode and AOT execution. Preserve state migration and provider contracts. Require an explicit refusal for unsupported targets. Gate expanded default routing on the full parity suite.
8. **Extend retained analysis.** Track shape, contents, selection and guard versions independently. Add producer-clock history and filter-capacity proofs. Preserve prior committed owners through cancellation and check provider recovery across revocation. Keep the sequential schedule until alternative CPU and GPU schedules preserve observations and ordering.

## Delivery and remaining work

| Stage | Present on this branch | Exit criteria for the remaining work |
| --- | --- | --- |
| 1–2. Source and interfaces | The canonical document parser supplies retained syntax. Core owns semantic kinds, substitution, size solving and variance. The compiler checks linked bodies against decoded interfaces. An import requires import authority even when the root has no URI. | Generalize mixed-module linking, preserve source ranges through specialization, and unify remaining provider schema declarations. |
| 3–4. Lowering | The graph builder emits ordinary activation, state, projection, arithmetic and send nodes. A checked call may send and return a quantity. Selectors can forward to another selected target. | Extend handler lowering and host callback protocols beyond fixed deferred sends. Carry transfer evidence through selected callbacks. |
| 5–6. Measured optimizations | The GPS/IMU graph measures seven passes independently. Ordinary compiled filters can also select the packed path. | Repeat on other comprehensions and workloads. Preserve the unoptimized control and the negative cases. |
| 7. Portability and recovery | Source and bytecode use the same graph, revision, resident coordinator and evidence API for the closed relay. The counter exercises retained migration and abort. The isolated native build owner generated standalone Rust applications for the scalar counter and relay. Both ran using ordinary bytecode. | Verify whole-program Cranelift lowering, provider protocols beyond terminal sends, revocation during commit and retry after uncertain delivery. Preserve typed metadata through decoding before enabling broader storage reuse. |
| 8. Retained planning | The resident graph runs multi-event handlers with actual filter widths, two retained lags, rollback and pinned readers. The planner indexes allocation families and shares immutable type contracts. It measures live footprints and checks limits on each path. | Compare activation cost and retained storage on other programs, including finite managed accounts and dynamic shapes. |

### Review gate for PR #1030

The release architecture has a single executable boundary.
The CLI, embedders, interactive loaders and generated hosts consume the same
resident graph. A source root reaches it through canonical parsing, type
checking, specialization and graph compilation. Bytecode reaches it through
decode and validation. Activation checks grants and resource limits before
any provider access. Only engine unit tests can run the language oracle.

| Review findings | Evidence and scope |
| --- | --- |
| 1–3, 12 | [CLI](../../tests/draft16_run.rs) compares selectors and revisions. [Retained tests](../../src/runtime/src/runtime/program/tests/projection_refresh.rs) exercise annotated recurrence and a tick with a dependent matrix, abort, decode and edit migration. Bare digits default to f64, so `1 / 2` gives 0.5. The distinct token `1/2` is rational. |
| 4–5 | [Resolver tests](../../src/runtime/src/resolver/file.rs) exercise root and import permissions. The [relay test](../../src/runtime/tests/draft16_graph.rs) checks one receipt for three ordered sends and denial without a grant. A send-only callback contract cannot accept an assignment. |
| 6–9, 13–14 | [Checker regressions](../../src/engine/tests/draft16/contracts.rs) cover consumed aggregate roots, pending observations, wildcard erasure and opaque projections. A local declaration cannot masquerade as a qualified function. The checker keeps a mutable target open. Pure linked callbacks use retained selectors. |
| 10–11, 15–16 | [Numeric tests](../../src/engine/tests/draft16/numbers.rs) cover column-major selection, storage bounds independent of sampled values, open-literal scaling, and an indexed filter over 64, 128 and 256 elements. These tests exercise the unit-test oracle. |
| 17 | Locked fixture projects carry the new numeric dependency edges. All nine locks resolved under locked mode. The isolated full-source fixture passed 14 catalog cases. Keep the source and native owner builds in the gate. |

### Conformance after the review of `dbe8bd485c`

| Concern | Production regression |
| --- | --- |
| Replacement across modules | [Linked writer](../../examples/draft16/replaceable.mec) and [receipt assertions](../../src/runtime/tests/support/writer_parity.rs) check quiet, limited and unrestricted slots, a forwarded call, rejected replacement, live grant changes and failure before publication. |
| Checked storage | [Store tests](../../src/runtime/tests/support/draft16_parity.rs) cover assignment, compound update, return, scale divisibility, interval limits, integer overflow and retry. |
| Equivalent types | Bare `m` and explicit `m_f64` must resolve to the same representation and scale. The comparison tests distinguish exact stored inch magnitudes even when rounding them to meters would erase the difference. |
| Source compatibility | Keep the runtime CI profile, including EKF and activation analysis, in the gate. A finite guard preserves the source shape and can propagate validated closed evidence. |

Release remains gated on compatibility and coverage. The graph still uses
specialized lowering for linked typed declarations. The available writer
targets are fixed at link time. The checker accepts additional nominal,
generic, affine, complex and aggregate programs that the graph cannot yet
execute. A passing GPS/IMU replay alone cannot establish full conformance.

### Conformance after the review of `19fdaba4ae`

The [production fixture](../../src/runtime/tests/support/draft16_parity.rs)
runs through the public compiler, then activates both source and decoded
bytecode. It compares scalar kinds, stored bits, successful updates and
publication after a rejected turn with optimizations enabled and disabled.
The [four-executor harness](../../hosts/gpu/src/bin/draft16_gps_imu/main.rs)
also checks selection of linked writers in event handlers.

| Boundary | Cases covered |
| --- | --- |
| Operand resolution | A typed peer on either side of division, a separate unit declaration, an explicit float suffix, direct signed integers above 2^53 and direct binary32 rounding. |
| Storage and repeated addresses | A valid integer matrix store followed by a fractional lane, a fractional promoted update, repeated powers that overflow then mask the failure, and a successful repeated update. |
| Linked functions | Unit-inheriting match results, tuple patterns with a skipped failing conversion, nominal construction and legal unwrapping, consuming generic and concrete scalar calls, stale reuse and missing transfer markers. |
| Units and columns | Column initializers, both orders of cell selection, conversion on update, binary32 live scaling, and exact residual scales for a quotient and product. |
| Reactive state | Ordinary consumers after either form of handler read a retained version. Changing an independent input updates the output while the handler is dormant. A failing sample stays dormant until its own trigger fires. |
| Effects | Replace a one-send GPS logger with a quiet callback and restore it, then reject a two-send alternative while preserving the selected logger. |
| Compute | A [browser canary](../../scripts/smoke-canonical-compute-browser.py) checks that an overflowing intermediate invalidates a frame even when the final result would be finite. |

The local core and engine run passed 478 core tests, 997 engine tests
and 195 canonical and EKF integration tests. The runtime CI profile
passed 890 unit tests, 69 source acceptance tests and 10 graph tests.
The manual admission profiler stayed disabled. The four-executor test
ran on an Apple M3 with Metal required. The separate browser compute
canary used Chrome's software WebGPU adapter and the scalar CPU path.
The native checks covered five canonical artifact cases, three lowering
cases and three conformance cases.

Remaining release work includes unifying the full document and linked
expression builders, richer aggregate and size witnesses, general affine
storage, additional callback protocols and independent target qualification.
The experiments below measure earlier revisions. This correctness campaign
does not update the performance claims.

### Default readiness

The [source and bytecode suite](../../src/runtime/tests/support/draft16_parity.rs)
tests the five programs that failed graph compilation at `97c62530d3`.
Full builds now use Draft 16 by default. The same test runs through
the [four-executor harness](../../hosts/gpu/src/bin/draft16_gps_imu/main.rs)
with Mech optimization disabled and enabled.

| Program | Required result | Resident implementation |
|---|---|---|
| `x<cm_f64> := 1<m>` | 100 cm | Convert the open literal directly into the receiving unit. |
| `a<m_f64> := 0.5`, `b<ft_f64> := 1`, `x<cm_f64> := a + b` | 80.48 cm, bits ending in `1f`. A separate meter binding gives `1e`. | Convert each stored operand with one rounding before addition in centimeters. |
| `d<m_u32> := 10`, `t<s_u32> := 3`, `x := d / t` | Exact 10/3 m/s | Reduce the factors before checking r64 storage. |
| `rate(10<ft>, 2<s>)` from §10.2 | Exact 5 ft/s, or 381/250 m/s | Bind the source unit and specialize the parameter and result before converting arguments. |
| `~slot<f64 => f64> := inc` with `slot(1)` in a tick | Invoke the selected target on each tick | Dispatch through a retained index and lazy compiled match arms. Only compatible linked exports are selectable by the host. |

Check each form against independent expected values and the same artifact
revision. Confirm real float dispatch, incompatible replacement denial and
recovery after a failing call. The full sensor replay also checks observation
and effect counts, retained history, pinned snapshots and failed turns.
The release replay on Apple M3 checked 528 attempts across 11 settings,
with 484 commits and 44 expected aborts. This single replay verifies behavior.
The earlier paired measurements remain the basis for timing comparisons.
The resident coordinator always runs control flow. The interpreter, resident
CPU, Cranelift JIT and GPU options select eligible floating arithmetic.
Standalone AOT is separate.

The shared-expression controls compare `1 / 2` with and without an unrelated
annotation, string equality, `[8 -11 -3]` and `[8 - 11 - 3]`. Compilation
rejects `1.0 / 0.0` and a typed `u64` passed directly to an `f64` parameter.
Use a checked divisor or an explicit rounding store as appropriate. See the
[migration notes](type-system-draft16.md) for commands and graph coverage.

The stored callback table uses graph wire revision 17. A host may only
select compatible linked exports. The [edit tests](../../src/runtime/src/runtime/program/tests/projection_refresh.rs)
retain a compatible selection and reset it after a target list change,
while preserving compatible numeric state. The [numeric checks](../../src/engine/src/resident/numeric/checked_boundary.rs)
compare 350 signed scaling cases with exact arithmetic, including ties,
subnormal inputs and overflow.

### GPS/IMU experiment

The [resident graph benchmark](measurements/gps-imu-planning.md) uses the
same source and trace with ordinary bytecode, driver packets and a pinned
reader. It checks the three retained rows, IMU state, rates, pending effects
and delivery after every attempt. A fixed installed callback and one
coordinator are shared across the four numeric executor choices.
The historical [reference benchmark and data](measurements/gps-imu.md) cover the event trace, pinned
readers, failed and retried turns, provider grants, per-pass controls and the
sequential schedule on four numeric backends. The following acceptance criteria
also include follow-up work on opaque filters, journaling and alternate schedules.

Use one GPS producer and an independent IMU producer. Replay a trace containing startup, IMU-only, GPS-only, simultaneous updates and a failed GPS turn followed by a retry. Skip new-GPS work on IMU-only turns. Test empty, full and alternating masks, including two masks of the same input width with different outputs. Supply a retained reader across one abort.

1. Start with the checked sequential implementation. Record committed row widths, checks, source versions, action IDs, failures and hashes of the raw values after each event.
2. Enable only the one-append-per-visit capacity proof. Compare allocations and copies while enforcing every checked append. Withhold the proof from an otherwise identical opaque filter and verify the conservative path.
3. Enable history only, then combine it with capacity. Verify that the history advances exactly once per committed GPS update. Compute the separate payload, rollback, scratch, queue and pinning totals. Leave the total unknown when any component is unknown.
4. Add a replaceable status callback and fail after staging. Compare zero, one and unknown limits. Revoke a grant on each side of acceptance. Require one committed owner and no duplicate delivery, including a lost acknowledgment.
5. Test alternative CPU and GPU schedules only after proving isolation. Compare first failure, arithmetic bits, ordered actions and state against the sequential trace. Include transfer and synchronization costs. Retain the sequential path when evidence is missing.

## Verification gates

| Gate | Required observations |
| --- | --- |
| Grammar and interface (§§11.2–11.3) | Round-trip aliases, kinds, selectors and roles. Test both delimiters, opaque construction, competing names and absent schemas. Recompile each client against the interface alone. |
| Numeric (§§11.4–11.5, 11.7, 11.9) | Compare raw bits including subnormals and signed zero, exact reduced ratios, promotion failures and mixed-scale direct versus indirect stores. Test invalid host inputs, skipped checks and first failing lane. |
| Effects and ownership (§§11.6, 11.8–11.9) | Cover all nine callback admissions, forwarding, replacement, read-only providers, silent callbacks without grants, max_uses, rollback, consumed owners, repeated sends and recovery. Count issued prefixes, accepted turns and deliveries independently. |
| Backend parity | Run the same source and decoded-interface matrix on interpreter, resident, native and hardware GPU, with optimization disabled and enabled. Assert actual dispatch counters and adapter identity. Treat missing required hardware as a failed qualification. |
| Compatibility | Re-run CLI, retained documents, resolver, bytecode, interactive migration, N-body, EKF and particle fixtures. Preserve authorized provider paths. Track any remaining unsupported programs and compare every failure with the parent. |
| Performance | Verify each result and action sequence before comparing costs. Report compile, activation and warmed turn measurements separately. Require a deterministic reduction in the targeted work counter. Claim a latency improvement only if repeated paired samples support it. |

### Test ownership and earlier measurements

The following runs cover specific fixtures at different revisions. The complete proposed conformance matrix remains a release gate. Build commands and feature choices are in the [run notes](type-system-draft16.md).

| Suite | Verification on this branch |
| --- | --- |
| [Syntax](../../src/syntax/tests/canonical_draft16.rs) and [core](../../src/core/src/type_system) | 555 syntax unit tests, 48 focused syntax integration tests and 489 core tests passed. Includes canonical dimensions across the wire, interval arithmetic, version invalidation, authorization, turn rollback and queue reuse. |
| [Contracts](../../src/engine/tests/draft16/contracts.rs), [numbers](../../src/engine/tests/draft16/numbers.rs), [tables](../../src/engine/tests/draft16/tables.rs) and [turns](../../src/engine/tests/draft16/turns.rs) | All 67 Draft 16 cases and the 22 canonical structure tests passed. The [shared pure-source harness](../../src/engine/tests/draft16/support.rs) compares visible bindings, aggregate fields and signed numeric results between interpreter and resident runs under both optimization policies. Check negative cases once at the common compiler boundary. |
| [Runtime](../../src/runtime/src/runtime/program/tests/graph_loading.rs) and [CLI](../../tests/draft16_run.rs) | 891 runtime tests passed and one was ignored. Nine [graph integration tests](../../src/runtime/tests/draft16_graph.rs) passed, including [rectangular matrix addition](../../examples/draft16/matrix.mec). All 194 CLI and host tests passed with run, build and both hardware backends enabled. The counter, matrix and relay produced byte-for-byte identical CLI output from source and decoded bytecode. |
| [Backend matrix](../../hosts/gpu/tests/draft16_conformance.rs) | With GPU execution required, 66 library and three cross-backend tests passed. The reference evaluator has separate Apple M3 Metal coverage. The four executors matched the raw results for both 1,080-element rows over two ticks and both optimization settings. Tests also covered decoded interfaces, invalid replacement, overflow after staging and ordered delivery. |
| [GPS/IMU bytecode](measurements/gps-imu-planning.md) | The release build verified 5,808 attempts across four numeric executors, including 484 aborts. The paired profile isolates four planner changes on top of the [packed loop](measurements/gps-imu-packed.md) and [admission change](measurements/gps-imu-turns.md). Three release harness tests passed. The separate source control checked the stock scheduler against the same oracle. The [first graph report](measurements/gps-imu-graph.md) preserves the original 3,888 observations. |
| [GPS/IMU reference](measurements/gps-imu.md) | The historical reference benchmark timed 3,888 attempted turns. Four backends ran nine configurations over nine paired replays of 12 events. The host checked each attempt against an independent reference, including the aborted turn and retry. |

The packed-filter review added [constant and live overflow tests](../../src/runtime/tests/draft16_graph.rs),
[unit and row shape checks](../../src/runtime/src/runtime/program/query.rs),
[live replacement of committed rows](../../src/runtime/src/runtime/program/tests/resource_input_schema.rs)
and [ordinary source through decoded packed selection](../../src/engine/src/source_semantics/comprehension.rs).
The [admission profile](measurements/gps-imu-turns.md) isolates observation
binding. The [memory planning profile](measurements/gps-imu-planning.md)
separates footprint measurement, call derivation and budget refinement.
Regression tests exercise explicit state maps, pending and held provider
samples after unit changes, and finite results of `matrix/dot` and
`math/sqrt` through source and decoded graphs.

The local compiler-only CI profile passed 425 tests with warnings denied.
It used `--no-default-features --features full_compiler` and ran the
engine library, `memory_runtime` and `canonical_source_semantics`. The
core run also passed 23 memory plan and 14 canonical type contract tests.

The default-switch run passed 910 engine library tests in the ordinary build.
The earlier phase recorder run passed 910 tests at the previous revision. Both builds used
`full_compiler,serde,resident-artifact,mech-core/full`. This includes the
nested map carrier, closed producer inventory, tuple row axes, decoded
filters and metered fallback. The minimal `resident-artifact` build also
passed `cargo check`.

Earlier repository checks still need separate verification. The standard distribution graph rejects `u64` in `mech-core` and `mech-set` on both branches. The unsafe-boundary audit stops on the existing code generator in `hosts/gpu/build.rs`, which is unchanged from the parent. The type-system architecture and semantic type authority checks passed. Keep these results visible when assessing readiness.

## Measurement protocol

- Use a release build and identical typed source in each off/on pair. Select the same executor, inputs, number of calls, grants and byte budget. Disable constant reuse and the new specialization when measuring the control. Use a fixed optimized resident kernel for the primary comparison, then repeat with the ordinary switch that also changes kernel policy. Keep live operands in the kernel. Measure a widened slot and a mixed-scale row separately.
- Warm each variant, alternate which variant runs first, retain every sample and report median time per turn with a spread. Separate cold compilation and activation from warm turns. Include in-memory dispatch in the callback timing and measure real provider dispatch separately in future host trials. Use a deterministic in-memory sink to avoid terminal speed dominating the result.
- Count allocation requests and requested bytes during a separate untimed pass. Include reallocation requests. These totals do not measure peak resident memory. Count queue growth, intent moves, staged actions, delivered payload bytes, plan calls and executed lanes. Report backend transfers separately from logical payload.
- Compare every optimized result to its own control. A slower or neutral run with fewer allocations is evidence about allocations only. Treat changed output, checks, authority, action order or committed state as correctness failures regardless of timing.
- Archive commands and raw samples with the branch. Repeat on an idle machine before drawing release conclusions. Keep optional optimizations independently reversible. Do not turn uncertain cost estimates into source rejections.

## Release decision

Treat an admission difference, changed bit pattern, reordered failure, leaked owner or unauthorized action as a blocking correctness defect. For each optimization require both a positive witness and a counterexample that keeps the conservative path. Report time together with actual work. Require reduced work on a deterministic counter before keeping a pass. Repeat timings on an idle target and a second machine before treating them as a general speedup. Retain paired source, flags, device, samples and test results with the change. Track compatibility failures reproduced on the parent separately from new failures.
