# Draft 16 in the resident graph

Full source builds use the resident artifact. The canonical parser retains
the document. Ordinary documents and linked modules still differ in
semantic coverage. See the [current evidence and limitations](measurements/draft16-platform.md).
The compiler resolves typed calls
and lowers operations, checks, state and provider requirements to a
`ProgramArtifact`. The resident coordinator activates that graph from
source or bytecode. Unsupported programs fail during compilation.

See the [verification percentage and work list](draft16-implementation-plan.md#work-list-for-pr-1030).

**Saving one owner.** A machine can move an opaque ticket into a saved
state. Guards may inspect it. Only the selected arm can consume it, once.
An aborted resume keeps the ticket available for retry. Committing a new
saved state invalidates the previous wakeup even on the same machine.
Use `same_root` to compare scheduling identities and
`accepts_continuation_wakeup` to check a particular saved state.
See [the ticket example](measurements/draft16-platform.md#cli-suspended-ticket).

**Measured machine inputs and outputs.** A machine can retain a length
in centimeters and return meters. State fields keep their declared units
when a continuation resumes. Check a conversion on the resumed value.
An earlier guard alone does not establish that a new reading still fits.
Functions and machine arms use the same local assignment rules. Existing
bytecode loads as before. Recompile a source module to use the new checks.
See [the guard and conversion examples](measurements/draft16-platform.md#measurements-across-suspension).

**Integer powers.** A quantity needs a fixed, dimensionless integer
exponent. For example, `side<cm_u32> := 10` followed by
`area<(m ^ 2)_r64> := side ^ 2` gives exactly 1/100 square meter. The
exponent determines the unit of the result. A changing exponent is
invalid even if its current value is 2. Use an immutable expression.
Existing scalar and row syntax stays the same. Graphs that use the new
`core/quantity-power` primitive require a runtime with that operation.
See [power checks and compatibility](measurements/draft16-platform.md#powers-of-measured-values).

**Use the same equality for measurement keys and comparisons.** An
inferred map can distinguish three lengths that would round to the same
binary64 number in meters. Use `keys{distance}` or `keys[distance]`.
A map with an explicit storage unit converts its keys at that boundary.
A duplicate after conversion is an error. No source migration is needed
for a homogeneous map. Mixed keys use `core/quantity-key` and require a
runtime with that operation. See the [lookup and rollback cases](measurements/draft16-platform.md#measurements-as-collection-keys)
for details of the physical tuple stored in snapshots.

**Check the receiver and its inputs.** A helper can forward an index
bounded by its row width. A test such as `i <= row_length` can supply
the upper bound in the selected arm. A measurement of a different row or
an earlier version cannot prove the call. A retained value such as
`~i<u64:1..=limit> := 2` has a standing requirement. When the limit
changes, a new valid value may replace the old one before any read.
An invalid read or store fails even if a later update would fix it.
Publication and state migration check the final pair. Recompile older
artifacts to include these [checks](measurements/draft16-platform.md#dependent-intervals-across-calls-and-turns).
The bytecode format is unchanged. Rust callers that exhaustively match
`ResidentActivationError` should handle `LexicalIntegrity` for a failed
assertion in a selected block.

**Use explicit measurement operations.** The [Platform examples](measurements/draft16-platform.md#explicit-measurement-library)
provide named temperature points, differences, angles, phase, roots,
levels, transforms and rates. Import the relevant module and supply its
origin, reference or conversion inputs. The level conversions require a
catalog with `math/log10`. The tests use the full compiler catalog.

**Rebuild exported functions and their clients.** The [source interface](measurements/draft16-platform.md#what-a-client-can-check-without-the-body)
uses revision 17. Revision 16 exports of types and constructors alone
still decode. When importing a function, use a checked producer's
`Interface` and its `Callable` for host registration. A summary now owns
a private plan. Rust integrations that inspected `ProviderAccess.assignment`
should match `ProviderAccess.protocol` on `ProviderAction` instead.
A sample, send, assignment and consuming operation have different contracts.
The [resident graph can now take an item from a provider](measurements/draft16-platform.md#consuming-provider-inputs-in-a-resident-turn).
A selected take returns a checked value and uses one write. Two takes of
the same path use two writes. An observation still costs zero writes.

**Hosts that supply consuming inputs.** Handle `Consume` when matching
`ResourceIntent` and `RuntimeResourceWriteIntent`. Bytecode v1 uses intent
tag 4 for the new operation. Earlier readers refuse this tag. Existing
tags retain their numbers. A consuming graph requires an updated resident
runtime. Standalone native resource binding does not support this operation.

```mech
@queue := feed://system/queue{:consume(next<mm_u64>)}
~half<mm_f64> := 0
~> tick {
  input<mm_f64> := @queue/next
  half = input / 2.0
}
half
```

Grant `consume` on the exact path. Implement
`RuntimeResourceProvider::resident_consumer` and have
`RuntimeConsumingParticipant::prepare_consume` reserve an item under
the supplied ID and idempotency key. Return its snapshot while the item
is reserved. Support idempotent commit and cancellation through
`RuntimeParticipantRecovery`, including cancellation when the provider
never received the request. The [test provider](../../src/runtime/tests/support/queue.rs)
shows the live contract. Replaying captured receipts uses the stored
replies and does not reissue a take. Older receipts omit that list.

The [declaration migration](measurements/draft16-platform.md#declarations-and-decoded-interfaces)
removes `CanonicalTypedModule` and `lower_typed_module`. Embedders with a
retained document now call `CanonicalSourceFrontend::check_module` with
the module name, dependency interfaces and optional catalog. The string
entry points `Module::compile` and `Module::compile_with_catalog` still work.
The syntax adapter's `Form::Import` now carries the canonical import body
with its original nodes. Use its module, alias and item accessors.

Recompile clients using [nested functions and kind arguments](measurements/draft16-platform.md#kind-arguments-and-lexical-captures).
A closed constant comes from the function's defining scope. A same-named
caller binding cannot replace it. Pass live values and contexts explicitly.
A kind like `<u8>` can itself be an argument. A function taking `t<<*T>>`
can return `t` as `<<T>>` or use `T` to constrain a separate value.
The existing canonical kind encoding preserves unit scales, representation,
axes and opaque origin for the tested forms. The bytecode and interface
formats are unchanged. Newly generated operation diagnostics include
one-based line and byte positions.

In a unit expression, `m/s` looks up one name and `m / s` computes a
quotient. The formatter now honors the same pending and imported names
as the checker. A local declaration can shadow a prelude abbreviation.
See the [unit and width checks](measurements/draft16-platform.md#scoped-unit-names-and-live-widths).
Embedders using `mech-core/semantic-compiler` get the same scoped kind
operations as `mech-core/compiler`. The former now includes the function
contracts needed by the compilation context. The generator remains a
separate engine dependency. These changes preserve encoded data.

Recompile sources to get the new diagnostics. A value and a function in
the same value namespace cannot share a name. Import a constructor under
a new name, for example `+> birth-month := calendar/month`. [Enum declarations](measurements/draft16-platform.md#nominal-identity-and-enum-declarations)
and variant construction use the existing nominal keys, schemas and graph
operations. Keep the defining document origin stable across rebuilds. The
artifact bytecode format is unchanged. A linked interface can now contain
`Kind::Enum` and `Kind::Atom`. Update Rust consumers that match kinds
exhaustively and rebuild producers and clients together. Older readers
cannot decode interfaces using these new variants. Payloads needing unit
metadata and the general match path remain open in [#1034](https://github.com/mech-lang/mech/issues/1034).

Rebuild programs using [matrix promotion or an implicit tick](measurements/draft16-platform.md#matrix-operations-and-tick-publication).
A trailing independent output declared before a tick now observes the
candidate state. An equation the handler reads keeps its input position.
Numeric rows and scalars share operand conversion and comparison plans.
Check build diagnostics for invalid constant lanes that used to fail
during activation. This matrix change preserves both encodings. The separate
function export migration above requires a producer rebuild.
[Live matrices and call boundaries](measurements/draft16-platform.md#live-matrices-and-call-boundaries)
extend checked conversions, comparisons and arithmetic to two live matrix
operands. A declaration's initial magnitude cannot prove a later implicit
argument conversion. Use a guard proving divisibility or convert at an
explicit checked binding. The operation names and bytecode encoding stay
the same. A runtime built before these changes can reject the newer matrix
port layouts. Upgrade the runtime and rebuild producers together.

Host input defaults now come from the same checked document as the live
program. A zero default is not evidence that a host-provided divisor is zero.
Mixed coordinator functions must declare their context inputs. You can
pass a sampled value or [forward a context](measurements/draft16-platform.md#context-arguments-and-restricted-reads)
to a helper with an explicit view. The helper may narrow that view.
Access through a wider sibling cannot extend it. Check typed payloads
against the sampled host port, which may differ from compute storage.
Named view aliases and richer payload evidence in mixed documents remain
open in [#1038](https://github.com/mech-lang/mech/issues/1038).

Recompile modules using [stored generic functions and named arguments](measurements/draft16-platform.md#stored-functions-and-argument-order)
to pick up the corrected bindings. An immutable alias keeps the concrete
implementation. A mutable selector retains its contract across replacements.
The labels on a public function slot determine the call spelling, even when
the body uses different parameter names. The caller evaluates each supplied
argument once in written order. A repeated parameter now fails at declaration
even when the function is unused. These decisions are compiler records.
Existing graph edges carry them through serialization without a wire change.

Recompile modules that use catalog imports or projections to pick up
[shared call selection](measurements/draft16-platform.md#configured-catalog-calls-and-projections).
The wire format is unchanged. The runtime passes its configured function
catalog to dependency discovery and checking. Embedders can pass the
same catalog to `Module::compile_with_catalog` and graph construction.
An explicitly empty catalog exposes no library functions. The standalone
`Module::compile` entry point supplies a limited set of intrinsic
declarations when there is no distribution. Rust code matching
`ReceiverMemberCompatibility::Available` exhaustively must account for
the selected `rule` field or use `..`.

Rebuild arithmetic artifacts to pick up the [integer domain and initial
value checks](measurements/draft16-platform.md#integer-receivers-and-initial-values).
The bytecode format is unchanged. A newly inferred public interval can
change the semantic key, and a known error on the unconditional first
evaluation can now be reported during compilation. Explicitly widening a
result to its plain integer kind drops that interval at the receiver.

Recompile programs that use public size arguments on an opaque kind.
The client can require equal widths without access to the elements. A
stored width and the value it constrains must agree on the current turn.
Older bytecode can lack this check. The wire format is unchanged.
The Rust visitor `Kind::visit_extent_pairs` replaces `visit_matrix_pairs`.
It supplies the tuple path, axis index and both size terms, including
observable public sizes. See [opaque sizes and filtered rows](measurements/draft16-platform.md#public-sizes-across-opaque-calls).

Recompile programs with live rectangular matrices or optional rows. A
change from 2×3 to 3×2 now checks each promised axis independently.
Deploy a matching engine for graphs containing `core/matrix-extent` or
integer `compare/min` and `compare/max`. See the [dynamic shape cases](measurements/draft16-platform.md#independent-dimensions-and-live-size-expressions).
A present empty row supplies width zero. Absence supplies no width.

Rebuild programs that rely on a size shared between tuple members or on
a size declared inside a tuple. Older artifacts can lack the required check
even when they decode successfully. Newly compiled graphs check the actual
members before entering a call, using a return or publishing a store.
For optional matrices, absence supplies no result axis. A present sibling
can supply a shared size. See the [size and option cases](measurements/draft16-platform.md#checking-axes-through-tuples-and-options).

Recompile modules that refer to a locally declared unit before defining
it, including through aliases. Earlier builds could bake a prelude scale
into the artifact. Decoding preserves the compiled scale. The corrected
compiler gives local definitions precedence throughout the module and
diagnoses cyclic unit definitions before activation.

For exact stores, an already stored floating value retains its binary
magnitude through scaling. A whole-number destination checks the exact
scaled fraction. Recompile older programs that accepted reduced `r64`
denominators above `i64::MAX`. These results now fail at the literal or
arithmetic operation. The snapshot format is unchanged.

The compiler also preserves tuple positions and their individual units.
Both `p.1` and `p[1]` select the first position. A live ordinal needs a
homogeneous tuple. See the [receiver evidence](measurements/draft16-platform.md#exact-stores-argument-checks-and-tuple-positions)
for failure and retry cases.

| Command | Result |
| --- | --- |
| `mech check` | Resolve imports and compile the root without activation, device selection or program effects. |
| `mech check --run` | Activate the checked artifact with the ordinary runtime and grant checks. |
| `mech run` | Compile source or load bytecode. Use `--runtime-info` to inspect the route and program revision. |
| `mech build` | Compile the graph and emit bytecode or a supported native target. |

Remove `--draft16`, `--legacy-types` and `--draft16-reference` from scripts.
The CLI rejects all three. Backend selection and `--no-opt` govern numeric
execution and optional graph transformations. Neither changes the source
language. Existing bytecode retains its compiled operations. Rebuild from
source to apply the current checks.

Pass every provider context that a function uses as an explicit parameter.
A function cannot close over a document's `@out`. A narrower view retains
its restrictions when another binding names the same provider. Adding a
quantity declaration does not enable an unavailable library export.
Grant admission and delivery still depend on the host.

For refined integers, the inputs constrain the operation's possible results.
A receiver has its own interval. For example, 8 and 3 in `1..=10` sum to
11. An explicit `1..=10` destination rejects that sum. A runtime violation
leaves the committed value in place.

Rebuild bytecode for tick programs that published interactive bindings
before their program result. New graphs publish the result first so
the loader and the CLI agree with a live query. Identify retained
bindings by name or output identity when migrating. A previous ordinal
can refer to a different output after rebuilding.

For older source, check divisors before division and use an explicitly
typed binding to round a wide integer before passing it to a floating
parameter. Draft 16 rejects constant nonfinite results and implicit calls
that can lose precision, even when the current integer fits.

The [default parity checks](draft16-implementation-plan.md#default-readiness)
exercise both input forms on four numeric executors. The [GPS/IMU graph measurements](measurements/gps-imu-graph.md)
exercise decoded bytecode. Earlier [callback and row measurements](measurements/draft16.md)
and [GPS/IMU reference measurements](measurements/gps-imu.md) exercise the
reference evaluator.

## Temporal requirements in Kirbies

The rules below are the revised Draft 16 specification for Proposal A.
The [addendum](draft16-temporal-coeffects.md) defines verification and
the [ledger](measurements/draft16-platform.csv) records what has run.

### 1.6. Temporal qualifiers in a Kirby

```mech
rate<u64> := 60
~counter<u64> := 0
~> tick {
  counter += 1
}
seconds := counter / rate
minutes := seconds / 60
```

All four bindings hold `u64`. The compiler knows `rate` is 60. The only
writer of `counter` runs on tick, so the strongest change bound for
`counter`, `seconds` and `minutes` is `:on(tick)`. A minute can stay
unchanged across many ticks. An ordinary definition can depend on a
changing input without being writable.

| Value position | Evidence required at the use |
| --- | --- |
| `<u64>` | Accept any timing and preserve what the checker inferred. |
| `<u64 ~ :constant>` | The typed value is known at compile time. |
| `<u64 ~ :fixed>` | The value stays fixed throughout one activation. A later activation can supply another value. |
| `<u64 ~ :on(tick)>` | Every possible update after activation occurs on tick. |
| `<u64 ~ :on(gps, imu)>` | GPS, IMU or both may update the value. |
| `<u64 ~ :fresh(gps)>` | Every successful path contributes current GPS data. |
| `<u64 ~ {:on(gps), :fresh(gps)}>` | Both the GPS update bound and the current GPS contribution hold. |
| `<u64 ~ {:fresh(gps), :fresh(imu)}>` | Both producers contribute current data in this attempt. |

```ebnf
temporal = "~" (clause | "{" clause { "," clause } "}")
clause   = ":constant" | ":fixed"
         | ":on" "(" event-name { "," event-name } ")"
         | ":fresh" "(" event-name ")"
```

A value position admits one suffix, including on a named parameter or
result. Place it after the payload, optionality, shape, bounds and any
input transfer marker, as in `e<encoder! ~ :on(tick)>`. ASCII and Unicode
brackets are equivalent. The marker `!` transfers ownership, `~x` declares
writable state and `~>` introduces an activation. A temporal requirement
does not capture a snapshot, install a trigger, grant a read or change
storage. To require a stable argument, write `n<u64 ~ :fixed>`. Passing
`counter` there is a compile error even when its initial value is known.

Resolve event names in the declaring scope. Local triggers shadow the
reserved tick. Aliases and re-exports retain the producer's identity.
A single clause and a one-element set are equivalent. A set is a
conjunction. Reject empty sets, unknown or ambiguous producers, repeated
bounds, duplicate producers within a bound, repeated freshness for the
same producer and redundant or contradictory combinations with
`:constant` or `:fixed`. Test duplication after resolving aliases.
An event can appear in both a change bound and a freshness requirement.

### 6.4.3. Parameters, results and replacement

```mech
configure(n<u64 ~ :fixed>) => <u64 ~ :fixed> := n.
identity(x<u64>) => <u64> := x.
```

Unqualified inputs accept any timing. A closed function carries symbolic
dependencies from its body through each result. Substituting `rate` or
`counter` into `identity` preserves the respective guarantees. Check a
declared result on every successful return and each named component before
packing. Check a destination on every store. A retained value cannot keep
a guarantee tied to a past attempt.

At a callback slot, the slot's input promises must imply the target's
requirements. The target's results must imply the slot's guarantees.
Keep transfer modes exact and check capabilities, failure order, effects
and write bounds independently. A failed replacement leaves the prior
target installed. An open call can rely only on the declared guarantees.
The choice of target also contributes dependencies. Selecting between
different constant-returning functions at compile time can leave a known
answer. Selection at activation can leave a fixed answer. Selection on tick
can yield a tick-dependent answer.

An explicit callback type also bounds an immutable binding. For example,
`chosen<f64 => f64>` promises no result clock. Even a call with a literal
argument cannot establish `:on(gps)` from the selector clock alone. Keep
this widening when the optimizer knows every target.

An exported callable carries its requirements, guarantees and closed
dependencies. A value port carries verified component facts and the
producer identity of any exported trigger. Recheck these against the
linked implementation. Treat absent evidence as unrestricted.

### 7.6. Current data and effects

```mech
correct(x<m ~ :fresh(gps)>, bias<m ~ :constant>) => <m ~ :fresh(gps)> :=
  x + bias.
```

A genuine current GPS contribution must reach the result as data on
**every successful path**. Older contributions are allowed. For example,
`current-position - previous-position` satisfies `:fresh(gps)` when the
first operand is a current GPS observation, even if the difference is zero.
A held position alone, a discarded argument, a literal chosen by a GPS
guard and an IMU sample alone all fail. A guard can establish that a
reading exists. Only using the reading supplies data.

The provider and activation contracts must identify the supplied
observations. A joint activation can supply both readings if its contract
establishes both. A trigger that can fire on either does not establish that
both arrived. Event spelling, similar handler bodies, elapsed time and equal
payload bits supply no proof. A GPS sample stored only on tick can have
the change bound `:on(tick)`.

For example, the [two-observation program](../../src/engine/tests/fixtures/temporal/15-joint-observations.mec)
uses `~> both`. Its provider declares that the activation can supply GPS
through `@feed/row` and IMU through `@feed/accel`. The sum uses both readings.
It satisfies `{:fresh(gps), :fresh(imu)}` when the current attempt supplies
both. Substituting either operand alone drops the other contribution.
The retained sum can change on `both`. The observation names do not change
that writer into two separate handlers. Qualifying the sum cannot change
which inputs schedule the handler.

Check live evidence after authorization at the first protected use. For a
call, evaluate the arguments in source order, then check the requirement
before entering the consumer or transferring ownership. A preceding
argument failure takes priority. A skipped branch performs no check.
An earlier check can cover a use only if it dominates that use and the
producer, version and attempt are the same. A compiler may move a check
earlier only if reaching it is certain and no observable action or failure
can intervene. Commit, abort, suspension and invalidation expire the
evidence. Revalidate on retry and resume. The calibration above needs
no provider handle. Sensor reads and log writes still require their own
authority and respect existing per-path counts.

In the [flight example](../../examples/draft16/gps-imu.mec), the GPS
activation takes a row and elapsed time. A first IMU-only packet needs
neither. A packet that does activate GPS must supply the inputs that its
body uses or have a valid retained value where holding is allowed. Only
a current row can meet a fresh GPS requirement. Implementing a simultaneous
packet by scheduling the individual bodies once requires equivalent
observations and ordered behavior. Every protected port must have the
same producer on the individual and simultaneous activation contracts.
The loader checks both declarations, including for decoded bytecode.

### 9.1.1. Inference before optimization

Keep the typed constant and activation stability, possible changes,
current and historical data origins, and operational requirements
independent for each occurrence, component and version.

* A known literal is fixed. An activation input can be fixed without
  having a compile-time value. A fixed value satisfies every change bound.
* Collect all reaching writers, including host writers. Union possible
  updates of contributing operands, selectors, controls and guards.
  Test inclusion against `:on`. Unknown change evidence is unrestricted.
* Combine current data contributions in transformations. At alternatives,
  intersect guaranteed current origins and union possible historical ones.
  Preserve fixed dimensions independently from changing matrix contents.
  A fold with a possible empty input cannot assume any element contributed.
* Substitute actual dependencies into checked summaries. Solve recursion
  conservatively on the effect worklist. An incomplete cycle supplies no
  proof. Keep access and ordering obligations even for an ignored argument.
* Reject an unmet explicit requirement at its use. Optimization cannot
  change acceptance or remove observable checks, effects or failures.

## Activation triggers and pattern matching

Use a comma when the most recent arrival from each side should wait for
the other. Use `&&` (or `∧`) when both must arrive on the same turn. Use
`||` (or `∨`) when either should wake the observer. Its payload keeps the
two alternatives distinct even if both have the same kind.

```mech
~result<u64> := 0u64

~> c, (a || b)
  | (x, :a(y)) => { result = x + y }
  | (x, :b(y)) => { result = x * y }
  | (x, :both((y, z))) => { result = x + y + z }
```

With the [three declared inputs](../../src/engine/tests/fixtures/activation/c-latest.mec),
a(2) followed by b(3) replaces the right child. A subsequent c(10)
pairs with `:b(3)` and stores 30. If a and b arrive together, c(10) pairs
with `:both((2, 3))` and stores 15. A later b(4) before c would replace
that whole tag and give 40. The next cycle begins only after commit.
The [conformance rows](draft16-temporal-coeffects.md#1194-activation-conformance)
cover failure, guards and producer evidence.

The checker constructs ordinary tuples and a closed enum per disjunction.
Inferred labels use the source identifiers. Composite or colliding operands
use `:left`, `:right` and `:both`. A comma list stays flat unless grouped.
The two logical operators share a precedence level and associate to the
left, so `a || b && c` groups as `(a || b) && c`. To let a alone fire,
write `a || (b && c)`. Comma binds more loosely than either operator.
A constant can be captured, but its initialization supplies no arrival.

An arm must cover the simultaneous tag or supply a fallback. The pattern
checker tracks semantic kinds through tuple positions, selected variants,
array elements and residual rows. Repeating a name requires a valid equality
comparison between those projections. Convert compatible scales as for an
ordinary comparison before evaluating an explicit guard.

The selected arm executes its ordinary checked block. Each statement sees
the candidate values of preceding statements. A handler can update different
state slots in different arms. All candidate writes, deliveries and pending
consumption share one commit. A failure rolls back the whole turn.

An immutable alias of an attested observation shares its evidence when every
firing supplies that observation. A retained sample never acquires currency
by aliasing or destructuring. A fixed binding has no occurrences on a step.
Only an unbound `tick` denotes the explicit step. Captures keep
their lexical meaning. Reading one does not add an event. Provider access
and transfer checks still apply to selected uses. Use a copyable payload
for retained pairing until affine transfer and destruction are qualified.

## Calculate a speed from a table

[Run this example](../../examples/draft16/journey.mec) with
`mech run examples/draft16/journey.mec`.

```mech
<journey> := <| distance<m> duration<s> |:1>
trip<journey> := | distance<ft> duration<s> | 100 10 |
speed<(m / s)_f64> := trip[1].distance / trip[1].duration
```

The table literal records 100 feet over 10 seconds. The receiving column
stores 30.48 meters. Dividing the two cells produces 3.048 meters per
second. Changing the literal's distance header from `ft` to `m` makes the
speed 10 meters per second. A distance header of `s` fails the dimension
check at compilation.

A separate source binding preserves the feet column, including the first
rounding to its declared representation. This form gives the same result.

```mech
<journey> := <| distance<m> duration<s> |:1>
raw := | distance<ft> duration<s> | 100 10 |
trip<journey> := raw
speed<(m / s)_f64> := trip[1].distance / trip[1].duration
```

The [scalar form](../../examples/draft16/speed.mec) converts its literal
directly into the destination unit. Its result has the same dimensions
and value as the table example.

```mech
distance<m> := 100<ft>
duration<s> := 10
speed<(m / s)_f64> := distance / duration
```

For a CLI built with `cranelift_build`, the empty file supplies an empty
input list to this closed program.

```sh
mech build --backend compact --profile debug -o target/journey examples/draft16/journey.mec
touch target/journey-inputs
target/journey target/journey-inputs
```

The CLI prints the physical result. The graph preserves a separate
semantic identity. The compact compiler emits checked binary64 scaling
and packs fixed tables from scalar cells in column order. It can select
a statically named column and a constant row in this layout. Dynamic
table extents and live row selectors still require other lowering.
The [standalone tests](../../tests/draft16_run.rs) run the executables
with their source and bytecode removed.

## Divide complex quantities

```mech
voltage<V_cr64> := 3<V> + 4i<V>
amperage<A_cr64> := 1<A> + 2i<A>
impedance<Ohm_cr64> := voltage / amperage
approx<Ohm_c64> := impedance
impedance
```

The exact result is `11/5 − (2/5)i` ohms. The CLI currently displays its
two rational components as `tuple (11/5, -2/5)`. Use `imag(impedance)`
for the exact imaginary part or `imag(approx)` for the rounded component.
The declared store into `approx` rounds each component to binary64. A zero
current fails at the division. If the current becomes zero during a turn,
the previous result remains visible. These operations run on the host.

## Step the physical examples

The [array program](../../examples/draft16/n-body-arrays.mec) advances
the same ten bodies as the [resident scene](../../examples/resident-n-body/n-body.mec).
Positions, velocities and gravitational parameters share a ten-element
row shape. The input velocities use AU per day. Stored velocities use AU
per model year of 365.24 days. Each body's gravitational parameter `GM`
has units of volume per time squared.

The immutable pair matrix supplies two index vectors shared across ticks.

```mech
ids<bodies(u64)> := 1..=10
pairs := combinatorics/n-choose-k(ids, 2u64)
left := pairs[1,:]
right := pairs[2,:]
```

Inside a tick, each column names one of 45 interactions.

```mech
  dx := x[left] - x[right]
  dy := y[left] - y[right]
  dz := z[left] - z[right]
  squared := dx * dx + dy * dy + dz * dz
  distance := math/sqrt(squared / 1<area>) * 1<au>
  factor := step / (squared * distance)
```

Dividing by one square AU makes the root's argument dimensionless.
Multiplication by one AU restores length. Multiplying displacement,
`GM` and `factor` gives AU per year. Each occurrence in a repeated index
adds its contribution to the current working velocity. Positions advance
only after all velocities have been updated. The program exposes the
six retained rows and publishes the x row. The [scalar comparison](../../examples/draft16/n-body.mec)
publishes all positions in one 10 by 3 matrix.

The [range and bearing EKF](../../examples/draft16/ekf.mec) cycles through
the first three deterministic synthetic frames of the [fixture](../../tests/fixtures/resident-ekf/ekf-input-v1.bin).
The estimate stores two lengths and an angle. The six independent entries
of the symmetric covariance have units of square meters, meter-radians
or square radians. The filter predicts pose and covariance, computes
innovations for a fixed landmark, solves for the gain and performs the
Joseph covariance update. For example, the first row of the gain has
a dimensionless range coefficient and a length-per-radian bearing coefficient.

```mech
  c := math/cos(heading / 1<rad>)
  predicted-x := x + speed-now * c * dt
  x = predicted-x + (kxr * residual-r + kxb * residual-b)
```

Both examples use a retained `tick` handler. A single load initializes
state. The [demo host](../../src/runtime/examples/typed_physics.rs)
steps both programs and prints the Earth coordinates and EKF pose for
the initial state and the next three ticks. Each program has its own
time step.

```sh
cargo run --profile test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --example typed_physics
```

The first and third steps give the following results. Each N-body step
advances the model by 0.01 years. Each EKF step advances it by 0.05 s.

| Tick | Earth position (AU) | Estimated position (m) | Heading (rad) |
| ---: | --- | --- | ---: |
| 1 | (−0.23922532, 0.95158738, −0.00000320) | (2.132796, 0.955508) | 0.16862693 |
| 3 | (−0.36014217, 0.90840571, −0.00000177) | (2.159106, 0.948413) | 0.16847558 |

The [comparison tests](../../src/runtime/tests/support/typed_physics.rs)
check the published state after every tick. A separate input driver supplies
each of 4,096 fixture frames to the same equations. See the
[physics ledger](measurements/draft16-physics.md) for the thresholds,
abort tests and hardware coverage. The [refactoring tests](measurements/draft16-composability.md)
also run the same equations after naming a gathered row or extracting
subtraction into a helper. The trace driver requires a complete frame of
speed, yaw rate, range, bearing, landmark east and landmark north for each
step. Incomplete frames cannot borrow a held observation. The example assumes
its fixed initial covariance. Checking positive posterior diagonal entries
alone cannot establish positive semidefiniteness for arbitrary restored state.

```sh
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --test draft16_graph -- typed_physics --nocapture
```

## Repeat a typed function

A measurement starts at 10 m. Each step adds a meter. The result
declaration converts the final 13 m to 1,300 cm.

```mech
next(x<m>) => <m> := x + 1<m>.
result<cm> := 10<m> |3> next
result
```

A row of counts can apply the same step to each element a different
number of times. This program produces `[1100 2300 3200]` in centimeters.

```mech
next(x<m>) => <m> := x + 1<m>.
seed<[m]:1,3> := [10 20 30]
result<[cm]:1,3> := seed |[1 3 2]> next
result
```

The [production checks](measurements/draft16-platform.md#counted-calls-and-recursive-observations)
also cover a changing count, replacing the step between turns, and a
failure in the second lane. A failed turn preserves the entire prior row.
The resident iteration block requires a pure body. Repeating a function
that delivers a message on each call remains open in [#1042](https://github.com/mech-lang/mech/issues/1042).

## Try a bounded callback

From the repository root, build the CLI and run the
[client](../../examples/draft16/client.mec). Its import resolves the
sibling [relay](../../examples/draft16/relay.mec). The file stem names
the module and the client checks against the decoded public interface.

```sh
cargo build --locked --bin mech --no-default-features --features run,build,pretty_print,draft16-native,draft16-gpu
target/debug/mech run --quiet --runtime-info examples/draft16/client.mec
target/debug/mech build --emit bytecode -o target/client.mecb examples/draft16/client.mec
target/debug/mech run --quiet --runtime-info target/client.mecb
```

Each run prints three lines in order after commit, followed by a JSON
record. Expect `resident-external`, one resource requirement, three effects
and the same program revision. The bytecode already contains the selected
operations.

```text
hello
audit
x
```

The `run` Cargo feature includes `check`. The command compiles file and
inline source roots. For a configured compute host use the project's
normal run command or build target.

The last source argument to `check` is the root. The compiler resolves
its imports. Optional preceding files must be dependencies of that root.
Checking alone reports the dependency count. Use `--run` to execute
the compiled artifact with the same permissions as `run`.

```sh
target/debug/mech check examples/draft16/relay.mec examples/draft16/client.mec
target/debug/mech check --run --runtime-info examples/draft16/relay.mec examples/draft16/client.mec
```

The relay declares a typed path and three callback contracts.

```mech
<logger> := <@{:write(line<string>)}>
<writer> := <(logger, string) => string>
<limited> := <writes-at-most(writer, 1)>
<quiet> := <no-writes(writer)>
```

| Slot | `echo` | `log` | `twice` |
| --- | --- | --- | --- |
| `quiet` | yes | no | no |
| `limited` | yes | yes | no |
| `writer` | yes | yes | yes |

Change `one<limited> := log` to `one<limited> := twice` in a copy of the
client. Checking fails at the binding. The diagnostic gives the limit of
one and the candidate's bound of two at `:write(line)`. No provider runs.

An open `writer` gives no finite bound. The client's summary therefore says
`unknown` even though the example execution stages exactly three sends.
Binding a callback to a broader slot loses the stronger guarantee. The
count covers logical actions before coalescing, including actions on a
path that fails. A host budgets payload bytes independently.

For this client all call targets are fixed at compilation. The compiler
checks write limits before specializing the calls into ordinary
`resource/send` operations. The graph still needs the host's stdout grant.
Running the client with `--deny-default-capabilities` fails before
delivering a line.

## Replace a linked writer

The [replaceable writer](../../examples/draft16/replaceable.mec) imports a
separately checked `log` from `relay`. Its retained slot starts with `echo`.

```mech
~slot<limited> := echo
~> tick {
  slot(@out, "x")
}
```

Load this source or its bytecode with the stdout line grant. Activation
publishes the initial state. This example uses an inline root named
`main`. For a root compiled from `replaceable.mec`, pass `"replaceable"`
for local exports such as `twice`. The imported `log` belongs to `relay`
in either case.

```rust
runtime.step_active_program()?;                         // echo, no send
runtime.select_callback("slot", "relay", "log")?;
runtime.step_active_program()?;                         // x
assert!(runtime.select_callback("slot", "main", "twice").is_err());
runtime.step_active_program()?;                         // still x
```

Each admitted choice is a linked implementation. The compiler verifies its
signature, transfer modes, write bound and provider protocol before assigning
an index. A resident match enables the `resource/send-if` operations for that
choice. The Boolean input stays within the graph. Each provider sees only
the checked text payload. The host must authorize every possible path even
when `echo` is selected. A `quiet` slot needs no write grant.

A host can supply an implementation before compilation. Register the
decoded `Callable` with `register_host_callback` for the named slot in
the function catalog. Supply a trusted, deterministic resident kernel and
the ordered `HostSend` declarations. Each send identifies a declared
requirement and takes its payload from an argument or the returned value.
The kernel only receives copyable inputs and must have no external effects.
The graph stages the sends under the caller's authority. Activation of
decoded bytecode needs matching registration evidence. A kernel factory
alone cannot supply it. Use the same `select_callback` call between turns.
See the [host registration tests](../../src/runtime/tests/support/host_callbacks.rs)
for both admission and rejection examples.

The [writer tests](../../src/runtime/tests/support/writer_parity.rs) check
receipt counts, a two-line unrestricted writer, revocation, and rollback
when the same turn would store a fractional meter count. They run the
decoded graph in an instance with no source resolver for `relay`.

## Run the resident examples

The [counter](../../examples/draft16/counter.mec) uses one retained state
slot and publishes the count alongside its double. The CLI shows the
initial row. A host calling `step_active_program()` twice gets
`[1 2]` and `[2 4]`. The [retained regression](../../src/runtime/src/runtime/program/tests/projection_refresh.rs)
checks the same sequence after bytecode decoding. It aborts a turn,
then changes the multiplier and checks that the migrated count is still 2.

The [matrix example](../../examples/draft16/matrix.mec) adds two 2 by 3
matrices of meters. Its [artifact test](../../src/runtime/tests/draft16_graph.rs)
compares the operation with plain f64 addition and checks every cell
against `[11 22 33; 44 55 66]`. The graph carries the underlying f64
matrix. An output identity key distinguishes unit-bearing results even
when the printed matrix has the same magnitudes.

```sh
target/debug/mech run examples/draft16/counter.mec
target/debug/mech run examples/draft16/matrix.mec
target/debug/mech build --emit bytecode -o target/counter.mecb examples/draft16/counter.mec
target/debug/mech run target/counter.mecb
```

## Selecting numeric backends

Use `mech run` with `--backend interpreter`, `--backend resident` (the
default), `--backend native` or `--backend gpu`. The last two require
`draft16-native` or `draft16-gpu`. Each executor receives eligible f64
arithmetic. Control, exact scaling and rational operations, validation,
history and effects run in the resident graph. The interpreter selector
runs the checked scalar primitive on the CPU. It keeps the resident
program and its revision. A requested unavailable executor is an error.

The separate binary32 compute path preserves elementwise axes through
`core/require-finite`. Invalid host samples and overflowing input conversions
fail at admission. Checked CPU and WebGPU dispatches publish only successful
turns. A rejected turn preserves the last accepted state and outputs.
A checked GPU plan supports at most 255 checks and reads one eight-byte
fault record per attempted turn. See [device and browser results](measurements/draft16-platform.md#checked-compute-execution).

For Rust callers, `Repr::promote`, `Number::resolve_binary` and
`Number::resolve_comparison` return `BinaryError` on failure.
`NoPromotion` carries both representations in operand order. The compiler
uses the source occurrence to name the operand that would round.
`String::from(error)` preserves the text API for callers that need it.
The executable artifact format is unchanged.

`--no-opt` turns off optional type-driven graph rewrites, packed filtering,
lane batching and numeric specialization. Mandatory checks remain active.
Configured compute hosts keep their own backend selectors and require the
default source and optimization settings. For Cranelift AOT on eligible
graphs, build a CLI with `cranelift_build` and select
`build --backend cranelift`. AOT has a separate operation support matrix.

Compare the [matrix example](../../examples/draft16/matrix.mec) with
and without the optional passes.

```sh
target/debug/mech run --backend resident --runtime-info --no-opt examples/draft16/matrix.mec
target/debug/mech run --backend resident --runtime-info examples/draft16/matrix.mec
```

## Running a GPS/IMU host

The [benchmark](../../hosts/gpu/src/bin/draft16_gps_imu/main.rs) compiles the
[Mech source](../../examples/draft16/gps-imu.mec) and its relay import,
encodes the resident artifact and loads the bytes into a new runtime. The
[driver](../../hosts/gpu/src/bin/draft16_gps_imu/graph_sensor.rs) authorizes
and samples only the paths present in the packet. A GPS packet carries both
the row and elapsed time. An IMU packet carries acceleration. A simultaneous
packet supplies both in one turn. Idle periods submit no packet.

The existing resident scheduler runs the filter, history shifts, length
projections, state updates and deferred send. The four backend choices
select the f64 arithmetic implementation. The combined handler must
concatenate the independent handlers in order.

The example exports both a quiet alternative and an incompatible writer
so the host can exercise the one-write ceiling on the same artifact.
The harness compiles the inline root as `main`. After loading source or
bytecode, select the writer between packets with the runtime API.

```rust
runtime.select_callback("status", "main", "echo")?;
runtime.select_callback("status", "relay", "log")?;
assert!(runtime.select_callback("status", "main", "twice").is_err());
```

The last attempted change leaves `log` active. Every GPS packet still
requires the declared permission to write a string at `line`.

A variable-width u16 row must declare both axes, as in
`~current<[mm_u16]:1,*> := []`. The event compiler rejects an omitted
shape, an unknown first axis, a non-row or a fixed u16 width. It supports
fixed-width f64 rows separately.

The compiler keeps the checked scale on filtered u16 rows, including
aliases. A store at another scale emits an exact checked conversion. The
ratio must fit two positive u64 constants. A fractional or oversized
result aborts the turn. The graph checks floating samples and arithmetic
results for finiteness. It rejects specialization if the handler would
lose any required provider operation, even at the same write count.

Retained event rows have a migration key derived from the normalized
dimensions and exact scale. A replacement with matching units can inherit
its predecessor's row when the other state checks pass. A change from
millimeters to centimeters or seconds keeps the replacement's initializer.
An explicit state map follows the same rule. Strict reactivation rejects
an incompatible map without advancing the epoch. Reset mode keeps the
new initializer. Neither policy rescales old history. Pending, sampled
and published input rows also require a matching observation unit to
survive a live edit.

These keys participate in program identity. Callback selectors require
wire graph revision 17. Without a selector, graphs carrying observation
units use revision 16. State-only unit evidence uses
revision 15. Untagged graphs keep revision 14. This lets older loaders
refuse graphs whose migration rules they cannot enforce.

On activation, the [resident planner](../../src/engine/src/resident/general/packed_filter.rs)
recognizes a single unsigned row generator, a comparison against a literal
and an optional checked multiplication after the guard. It verifies the
bound implementations again after decoding. The packed loop reserves up to
the current input length and publishes the actual output length. Other
forms and hosts with custom per-call limits keep the ordinary builder.

See the [planning measurements](measurements/gps-imu-planning.md),
the [resident phase profile](measurements/gps-imu-turns.md),
the [packed loop measurements](measurements/gps-imu-packed.md) and
the [earlier graph results](measurements/gps-imu-graph.md).

```sh
cargo run --release --locked -p mech-gpu --features gps-imu --bin draft16-gps-imu -- \
  --backend all --samples 11 > gps-imu.csv
python3 scripts/summarize-gps-imu.py gps-imu.csv
```

## Embedding

Use `RuntimeBuilder::build_compiler()` or `RuntimeBuilder::build()`
with the usual catalog. `ProgramCompiler::compile_executable` accepts a
retained `SourceDocument` and `compile_root_executable` accepts a resolved
root. Pass the result to `MechRuntime::load_executable`. A detached
executable holds an artifact and a projection policy. Each activating
host checks its own grants. Reduced builds enforce their compiled subset.
A retained document keeps its canonical URI for sibling resolution.
`SourceRequest::new` selects a host root. Use `SourceRequest::import` for
dependencies, including inline code with no referrer. A capability-checked
filesystem resolver requires import permission for the dependency and
every file it includes. Read and resolve permissions alone cannot authorize
an import.

Use `ProgramCompiler::with_graph_optimizations` or
`MechRuntime::set_graph_optimizations` before compilation. Use normal
resident steps and host input packets to advance the program. A rejected
turn keeps the last committed state and projections. See the
[loader tests](../../src/runtime/src/runtime/program/tests/graph_loading.rs)
for retained documents, explicit packets, denied grants, rollback and retry.

For separate module checking, `Module::compile` accepts checked interfaces.
`Interface::encode` and `Interface::decode` preserve origins, typed paths,
modes and write bounds. `Program::link` verifies the imports and requested
specializations. This API produces compiler evidence. Execution requires
lowering to an artifact. The language specification tests have a private
oracle compiled only into engine unit tests.

The core turn module supplies context path rules, versioned evidence and
history bounds. The resident coordinator owns provider admission and
publication. Its [synchronous journal](measurements/draft16-platform.md#restart-after-a-lost-reply)
can recover committed state and interrupted participant decisions on Unix.
Enable `mech-runtime/resident-recovery`, configure a private directory and a
byte limit with `create_resident_journal`, then load an external graph using
`ResidentDurabilityPolicy::SynchronousDurable`. Use `resume_resident_journal`
with the same revision to restart. The existing `Retained` policy keeps
its evidence in the running process.

Participants must explicitly support durable decisions. Capabilities whose
policies can change concurrently must return a shared
`resident_publication_lock` and hold its write side during each such
change. The runtime checks current grants again before dispatch. Journal
recovery does not restore authority. Suspended continuations cannot yet
be checkpointed.

[Two independent clients](measurements/draft16-platform.md#independent-clients-and-one-ticket)
can each have a well-typed request and a separate journal. The provider
must enforce exclusive redemption. If a client stops after a reservation,
the issuer must keep the claim until recovery resolves it. A cancellation
can release the item. A prior commit must stay effective even when its
acknowledgment was lost.

## Coverage and boundaries

[Matrix negation and storage](measurements/draft16-platform.md#matrix-storage-and-numeric-receivers)
use the document builder's unary operation for computed scalars and
matrices. Checked operands keep their units, dimensions and lane
representation until the receiver. A comprehension can publish a
snapshot even with known axes. The planner propagates that storage
through unary matrix operations and all-elements selection.

The canonical document parser retains annotations as syntax nodes. The
compiler checks scalar kind names for units, including bare `m` in an
annotation or suffix. The [promotion rule](../../src/core/src/type_system/conversion.rs)
is shared by physical scalars, matrix elements and quantity components.
Specialization of linked declarations still covers fewer language forms
than the checker. Both local and linked graphs pass through artifact
construction and provider preflight. A type error ends compilation.

The [numeric planner](../../src/core/src/type_system/quantity/operations.rs)
resolves open operands before promotion. The result records both operand
kinds, any residual scale and the result kind. The canonical frontend uses
the same exact literal conversion for typed peers and destinations.
For example, `n<u32> := 5` followed by `x := n / 2` gives `2u32` with or
without unrelated quantities. An explicit `2<f64>` yields `2.5`. An interval
or matrix peer supplies its base representation only.

The [ordinary Draft 16 arithmetic builder](../../src/engine/src/source_semantics/numeric_boundaries.rs)
checks known f32 and f64 results at the operation precision. It inspects
the result schema of calls and operators, including `matrix/dot` and
`math/sqrt`. It retains `core/require-finite` on unproved floating results
including compound updates and selected matrix stores. A repeated index
uses the checked result of the preceding visit. A failed intermediate aborts
the turn even if a later visit would produce a finite value. Browser compute
preserves these guards as per-lane integrity conditions. The [source and decoded tests](../../src/runtime/tests/draft16_graph.rs)
check that failed updates leave the previous publication readable.

### Explicit IEEE intermediates

Source arithmetic defaults to `checked`. To allow transient infinities
throughout a project, put this in `mech.mcfg`.

```mech
config := {compiler: {float-intermediates: "ieee"}}
```

The only choices are `"checked"` and `"ieee"`. An explicit
`--float-intermediates checked` or `--float-intermediates ieee` wins over
the project setting for `mech check`, `mech run` and `mech build`.
`--no-config` skips project settings. Managed Cranelift builds accept
a config containing only the compiler option. For a project with host
settings, use `--no-config` and an explicit flag. A compiled `.mecb`
keeps its arithmetic mode when the config changes
and rejects an explicit override.

For example, bind the input to `-1010.583223419007` in this program.

```mech
+> math
logistic(value<f64>) => (activation<f64>) :=
  activation := 1.0 / (1.0 + math/exp(0.0 - value)).

logistic(x<f64>)
```

In checked mode the exponential overflows. The turn aborts and the
previous output remains visible. In IEEE mode the exponential and sum
are positive infinity. The reciprocal is positive zero. At zero both
modes give 0.5. Evaluation order and the rounding point of each operation
stay the same with optimizations on or off.

The option applies across the source root and its imported functions.
`ProgramCompiler::with_ieee_intermediates(true)` overrides the source
document's choice for a compilation. A root built with
`SourceDocument::with_ieee_intermediates(true)` carries its own choice.
Ordered roots must agree. Compiled bytecode fixes the operations and
guard positions. Recompile the source to change modes.

Eligible operations are binary64 addition, subtraction, multiplication,
division, negation, exponential and square root. Scalar and two-dimensional
elementwise arithmetic use the same rule, including broadcasts.
Overflow may give a signed infinity. A finite nonzero numerator divided by
either zero gives infinity with the quotient sign. Zero divided by zero
and invalid combinations of infinities give NaN. Reciprocal signs follow
the operands, including for signed zero. NaN payloads are unspecified.
Exceptional constants stay as operations in the graph.

The same rule applies to binary64 quantities. If `a<m_f64>` is one
meter, `a / (a / -0.0)` returns negative zero in IEEE mode whether
the divisor is a literal or a live value. Converting a unit or applying
a remaining scale factor, as in meters divided by centimeters, still
requires a finite result.

An implicit finite check can move to the end of an expression only when
all intervening uses accept IEEE intermediates. This applies inside a
pure function, comprehension or control arm. A shared producer with a
checked use retains its check. Explicit finite checks, input admission,
conversions, reduction boundaries, loop carries, collection elements,
state, effects and public outputs stay checked. A nonfinite result at a
checked boundary aborts the turn. Integer, rational, complex and binary32
rules are unchanged. The interpreter, resident and Cranelift executors
support the binary64 operations. The GPU numeric executor reports an
unsupported operation for this mode.

The [call builder](../../src/engine/src/source_semantics/emission/invocation.rs)
binds contexts and function inputs alongside the checked argument values.
A call can send a line and return a quantity for use in an expression.
[Ordered blocks](../../src/engine/src/source_semantics/ordered_effects.rs)
keep the checks and sends in source order. A silent target preserves
the grant requirements of a slot that permits writes. The [scalar lowering](../../src/engine/src/source_semantics/emission/values.rs)
keeps open literals exact up to their destination, specializes real scalar
functions with unit parameters, and emits checked `core/rescale-f64`
and `core/quantity-ratio` operations where needed. When units cancel with a
residual scale, a [scaled product or quotient](../../src/engine/src/resident/numeric/quantity_float.rs)
combines the binary significands and exact ratio before rounding once to
binary32 or binary64. Live ratios of unit scales use positive u64 factors. Rational division cross-cancels factors
before validating the reduced signed numerator and positive denominator.
A lossless change such as `ft_u32` to `m_f64` widens before scaling.
`core/quantity-compare` compares exact scaled real magnitudes, including
stored binary fractions, without rounding one side to the other. A checked
integer store rejects a fractional input before conversion. Scaled integer
stores cancel factors before testing both endpoints in the target unit.
For `~d<m_u32> := 10` and `~> tick { d /= 2 }`, the first step stores 5 and
the second aborts. No retry can publish 2.

An explicit occurrence cast still requests a conversion. For a plain
scalar `value := 3.9`, the expression `value<i32>` truncates to 3.
An integer destination such as `count<i32> := value` checks for a
whole number. The compiler keeps this distinction through lowering.

An existing numeric option keeps its presence tag through a store or
return. For example, `p<f64?> := 2.0` followed by `x<i64?> := p` gives
present 2. Absence remains absent. A present 2.5 fails the whole-number
check. An option still requires explicit handling before ordinary arithmetic.

The [linked aggregate lowering](../../src/engine/src/source_semantics/emission/collections.rs)
uses ordinary matrix and table packing, field selection and indexed updates.
A literal header types the cell before conversion to the receiving column.
Named and live fixed tables project the original cells through the same
column stores. A binary32 column therefore rounds first, even when stored
in binary64. A failed integer scale conversion aborts publication.
The same checked update handles a selected table cell in an initializer or a
retained tick. Later assignments cannot give a bare nonzero literal a unit. A floating or rational row stored in an integer row must
pass the same whole-number check in every lane. The graph supports real
scalar functions returning a selected match arm, including tuple patterns,
and consuming or forwarding affine numeric wrappers in checked calls.
Opaque owners cannot be published as raw scalars.

An indexed assignment resolves its selectors and right side once. Repeated
addresses use the candidate left by the preceding occurrence. For example,

```mech
~a<[m_f32]:1,2> := [16777216 2]
b<[cm_f64]:1,2> := [100 100]
~> tick { a[[1 1]] += b }
a
```

Each addition uses binary64 and stores to binary32. Both ties round to
16,777,216. Adding the increments together first would give 16,777,218.
The graph uses the existing ordered fold when the receiving conversion
must run inside the loop. A first failed store aborts the turn even if a
later update would cancel it. The
[receiver tests](measurements/draft16-platform.md#checked-receivers-and-native-boundaries)
also cover repeated whole-meter division and changing index rows.

Naming a gather or extracting a subtraction need not change its dimensions.
For example, `left` below is a row of ordinals. The checked gather
`positions[left]` therefore supplies a 1 × 2 row to `difference`.

```mech
difference(a<[m]:1,*n>, b<[m]:1,n>) => <[m]:1,n> := a - b.
positions<[m]:1,3> := [5 7 8]
left<[u64]:1,2> := [1 2]
right<[u64]:1,2> := [2 3]
xl := positions[left]
dx := difference(xl, positions[right])
```

The result is `[-2 -1]` in meters. The compiler checks each concrete
specialization and carries the operand kinds into the graph. The same
function can use another width at a different call. For live rows with
a shared width binder, equality must hold for the current values.

The compiler types each operand of supported matrix sums and differences
before narrowing the result. It preserves binary64 subtraction when a
binary32 row receives the difference. A positional filter over one input
row and a boolean mask carries the actual result width through a generic
identity call. A function promising a fixed width must satisfy it at its
own return. A constant mask over the whole input axis can prove or refute
that promise during compilation. A live mask produces a turn-local extent.
Changing the mask invalidates its previous population even if the input
length stays fixed. In a receiver of kind `<[f64]:*,3>`, the first axis
can vary and the second must still be 3. A `<[f64]:1,*>` receiver allows
a row to shrink.

```mech
pass(n<u64>, x<[f64]:1,n>) => <[f64]:1,n> := x.
~n<u64> := 3
~> tick { n = 2u64 }
out := pass(n, [1 2 3])
out
```

Activation publishes three values. The tick fails before `pass` runs,
even though the body never uses `n`. The previous value of `n` and the
three-element output remain committed. The [boundary tests](measurements/draft16-call-boundaries.md)
also cover relationships between independent filtered rows, exact
centimeter arguments, replaceable selectors and Boolean table cells.

An opaque aggregate owner can pass through a retained whole-value transfer.
The previous version survives a failed turn. A move from a field consumes
its container. To retain disjoint fields, return them together in one
tuple or record. The checker rejects overlapping projections and a second
use of the consumed root. See [owners, callback versions and suspension](measurements/draft16-platform.md#owners-callback-versions-and-suspension)
for the restrictions on loops and continuations.

For outputs with a semantic identity, graph revision 18 stores a key
accessible through `ProgramArtifact::slot_unit_key`. Equal magnitudes in feet
and meters have distinct keys. The key supports identity comparisons.
Reading a complete unit expression from the physical snapshot still
requires a separate schema. Revision 19 adds private nominal state and
output keys for graphs that need them. The decoder still accepts revisions
14 through 18 with their original metadata.

Use `RuntimeValueSnapshot::opaque_identity()` to compare opaque result
kinds. The CLI displays `<opaque>`. Two different values of one kind have
the same key and can compare unequal. Use an exported accessor to read a
public projection. A consuming affine export needs a transfer boundary.

The [checked document emitter](../../src/engine/src/source_semantics/emission/mod.rs)
binds observations and emits declarations, ticks and independent handlers
in one traversal. Rebuild mixed-trigger programs to use this scheduling
and to retain both axes of a rectangular observation. Each mutable state
has one activation writer. Every history reader captures its candidate
before the group publishes. See the [activation tests](measurements/draft16-platform.md#checked-activations-and-host-limits).
For example, the following retained row changes units on the right operand
before addition.

```mech
a<[m_f64]:1,2> := [1 2]
~b<[cm_f64]:1,2> := [25 50]
out<[m_f64]:1,2> := a + b
~> tick { b[2] = 75<cm> }
out
```

Activation publishes `[1.25 2.5]` meters. One tick publishes `[1.25 2.75]`.
An operand measured in seconds fails the dimension check. Some conversions
still need fixed axes, and elementwise updates requiring a differently
represented accumulator need a checked store on every visit.

A tick handler can invoke a mutable scalar callback. The compiler builds one lazy match
arm per admitted target. The selected index lives in a retained slot.
Use `MechRuntime::select_callback(slot, module, export)` between
turns to select a compatible linked export. An incompatible target leaves
the current choice active. The selector table first appeared in wire graph revision 17.
Changes to the signature or alternative ordering invalidate migration of
that index. The host cannot install arbitrary new code in a compiled slot.

An unbound `tick` is an explicit resident step trigger. A declared trigger
keeps its existing event identity. Bytecode and AOT consume ordinary
graph operations. Backend restrictions on those operations still apply.

Linked callbacks use the checked argument order and conversions in both
tick and packet handlers. A function can receive two independent slots.
A selected callback can call another selected target. A matched arm
stages only its own sends plus any sends from guards evaluated on the
way to that arm. The [callback tests](measurements/draft16-platform.md#callback-results-guards-and-delivery)
include a false guard followed by a second send in the selected result.
Calls use the current selections, and captured constants
come from the defining module. At activation the resident planner sums
the record counts within each case and takes their maximum across
proven exclusive cases of one stable selector. The ledger applies the
same grouping independently to the host's byte estimates. Independent
selectors and unknown guards pay the sum. Physical sites keep their
own ordinals and payload regions. At preparation, a payload larger than
its estimate can use unreserved bytes. Its record count remains bounded.
A change to a document-level callback takes effect on the next invocation.
Selecting a target cannot replay a send that already ran at load time.

Event handlers can also send a typed scalar directly to a compatible
provider. Multiple independent triggers can share one artifact. The GPS example's `status` slot can switch
between a quiet body and a one-line logger between packets. A two-send body
fails selection before staging anything. Admission retains the typed path
and grant of the declared slot, including while the quiet body is installed.
A [deferred assignment](measurements/draft16-platform.md#provider-assignments-and-shared-observations)
updates the current sample for later reads through any authorized view.
A send retains the sample and captures its own payload. Each consumes
one write. Aliases retain separate permission checks. A linked callback can take an owner if its transfer mode and
checked target agree with the slot. Host kernels with provider reads,
variable send counts or an unverified ownership protocol remain unsupported.
The host can edit a selector between turns. Replaying a sequence of edits requires the host to
reapply them. Pending deliveries block edits. Imported generics with
borrowed affine parameters require additional evidence. Guard inference recognizes a direct
remainder-equals-zero proof. More general proofs may need a checked
binding. Checkpointing suspended continuations, automatic scheduling
and history planning remain integration work.

## Verification

The runtime CI job runs the graph and source-acceptance tests together.
The native tests lower original and decoded artifacts and exercise the
Cranelift JIT and object emitter. The finite check is a separate metered
instruction. It checks the exponent before publication and preserves the
word on success, including subnormals and negative zero.

Run the following from the repository root on a host with a hardware GPU.
The single-sample replay checks the event trace. Use repeated samples for
timing comparisons.

```sh
cargo test --locked -p mech-core --features full --lib
cargo test --locked -p mech-syntax --features compiler,serde --lib
cargo test --locked -p mech-syntax --features compiler,serde \
  --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows \
  --test canonical_multiline_comprehensions --test canonical_document_classification
cargo test --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full \
  --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --lib --test source_acceptance --test draft16_graph
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu --no-default-features \
  --features gps-imu --bin draft16-gps-imu -- --test-threads=1 --nocapture
cargo rustc --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu -- --test
MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --test-threads 1 --nocapture
cargo build --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu
MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --backend all --samples 1 --check > target/graph-check.csv
python3 scripts/summarize-gps-imu.py target/graph-check.csv
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance
MECH_REQUIRE_GPU=1 cargo test --locked -p mech --no-default-features \
  --features run,build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host
```

Repeat the engine command with `--release`. The cross-backend and turn
suites exercise both graph optimization modes in one process.
The CLI tests check that the flags stay independent, source and bytecode
have matching revisions, denied grants prevent delivery and sends stay
in order. Setting
`MECH_REQUIRE_GPU=1` makes missing hardware a failure. The build profile
and the Mech optimization setting are independent.

## Source and artifact migration

For the two renamed set operations, update the source and rebuild the
artifact. Loading an old operation ID reports `StaleOperationIdentity`
and the canonical replacement. Preserve underscores in projections,
quantity annotations, digit separators and resource paths. See the
[decode, rebuild and native tests](measurements/draft16-platform.md#loading-a-migrated-program).

Rebuild expressions that mix refined integers or a real value and an
imaginary literal. Ordinary expressions now use the same checked scalar
operator plans as linked modules. For example, `x<r64> := 1/3` followed
by `z := x + 1i` keeps two exact components. An inferred `cr64` result
carries the same identity as an explicitly declared one. An ordinary
pair of rationals remains a pair. Existing bytecode retains its original
operation choices and output metadata.

Use `set/proper-subset` and `set/not-equals`. Rebuild artifacts that name
the previous underscore operations. Their canonical operation IDs changed.
Identifiers use hyphens. The underscore in `counts_keys` projects a member,
and the one in `m_f64` separates a unit from its representation. Leave
context paths, digit separators and the empty literal unchanged. In particular
`@browser/body/content/mech-sandbox/input/_value` names a resource.
Preserve the final path component byte for byte. When updating the old
examples, use `dot-result-1`, `dot-result-2`, `slice-1` through `slice-4`,
`slice-formula`, `brace-index`, `swizzle-result` and `swizzle-combined`.
Recompile producers and clients together when upgrading to opaque results.
Earlier runtimes cannot load graph revision 19. Bytecode remains version 1.
A host linking checked complex operations without the compiler can select
`mech-engine/quantity-arithmetic` with `resident-artifact`.
