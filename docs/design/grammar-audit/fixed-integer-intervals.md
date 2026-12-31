# Fixed integer interval contract

## Draft 16 source rules and migration

A lower endpoint is inclusive. The last member of `u8:1..10` is 9 and
the last member of `u8:1..=10` is 10. Negative literals and already visible
size witnesses can supply bounds on integer kinds. No value can inhabit
an empty interval. An interval fits its base kind and any enclosing
interval of that base. Check membership at each receiver, including
returns, elements, provider values and values read from bytecode.

```mech
x<u8:1..=10> := 8
y<u8:1..=10> := 3
total := x + y
```

The addition succeeds with value 11 and bounds `2..=20`. Annotating
`total` with `u8:1..=10` rejects that known value at compilation. Compute
the mathematical bounds first. For `200..=255` plus `1..=10` on u8 the
successful results lie in `201..=255`. Keep the overflow check for every
input pair that can exceed 255. A later destination check cannot recover
an overflowed intermediate.

```mech
w<u64> := 3
~i<u64> := 1
~> tick { i += 1u64 }
j<u64:1..=w> := i
j
```

Here `w` supplies the upper bound. The accepted results are 1, 2 and 3.
Trying to store 4 aborts the turn and leaves 3 visible. A live witness
must be checked with its current value even when the candidate integer
did not change. An index must independently fit `1..=u32::MAX` and the
selected axis. A call needs evidence for its parameter refinement before
entry.

Run `operand_intervals_and_receiving_intervals_remain_distinct`,
`interval_receivers_follow_their_declared_size_witness` and
`a_changed_interval_endpoint_rechecks_an_unchanged_value` in the runtime
`draft16_graph` suite. The [case ledger](../measurements/draft16-platform.csv)
tracks outstanding combinations under S-0324.

## Earlier fixed-literal grammar and migration controls

The following restrictions describe the original fixed-literal contract
in [#865](https://github.com/mech-lang/mech/issues/865). Keep its schema
and publication checks as controls. For Draft 16 source, use the widening,
propagation and receiver rules above.

The supported domains are the exact signed and unsigned integer widths 8, 16,
32, 64, and 128. Both endpoints must be closed decimal integer literals that
fit the declared width. Mixed-width endpoints, fractions, floating point,
complex, rational, NaN, infinity, and all noninteger scalar domains are
rejected at the range annotation. Three-operand ranges and their step semantics
are deliberately unsupported in this first form; they receive a positioned
diagnostic rather than an inferred interval meaning.

Endpoints are evaluated once at source admission. Names, effects, captures,
activation-dependent values, and turn-dependent values are not admitted as
endpoints. A constrained kind has distinct kind and schema identity. Its
canonical schema and reified-kind encodings include signedness, width, both
endpoints, and the upper-inclusion flag. Artifact transport must retain that
identity and revalidate values after decoding or rebinding.

An exact-base integer constant can enter its interval only after a membership
check. A live plain integer cannot be implicitly narrowed to an interval.
An interval value can be rebound to its exact base kind by a checked lower
layer, but source typing does not implicitly widen it. Different intervals
do not implicitly subtype one another, even when one contains the other.
Aggregate members and checked mutable or external snapshots are checked by the
schema-directed snapshot finalizer. Initialized fixed-width interval regions
are separately checked against their exact integer bounds under retained
storage authority before publication; initialization and shape alone are not
membership evidence. An out-of-range value must fail without publishing a
partial state change.

The following paired outcomes are the minimum acceptance evidence: lower and
last admitted value succeed; the value below lower and the excluded upper fail;
the included upper succeeds with `..=`; invalid width, empty interval,
unsupported domain, dynamic endpoint, and stepped expression fail at the
source location; reified identity, aggregate members, external input, state
update, and bytecode roundtrip retain the same interval and rejection behavior.

### Earlier semantic capabilities and templates

Valid intervals are Equatable, Keyable, and Ordered whether constructed directly
or derived from a schema. They do not gain Number, arithmetic promotion, or
range-endpoint capabilities. Structural child evidence uses the same classifier;
table and map roots remain non-keyable, and aggregates do not gain scalar ordering.
Comparison accepts equal interval identities and preserves exact integer values.
Mixed intervals and implicit base-integer conversions are rejected.

Scalar addition (`+` and `math/add`) accepts two identical interval kinds and
retains that exact kind on the result. It does not widen the integer width or
infer a larger interval. For example:

```mech
foo⟨u8:1..=10⟩ := 3
bar⟨u8:1..=10⟩ := foo
bar + foo
```

The result is `6` with kind `u8:1..=10`. Adding `8` and `3` in that same kind is
rejected because `11` is outside the interval. Both integer overflow and interval
membership are checked before publishing the result; a refused live turn leaves
previously accepted values and state unchanged. A later valid turn can succeed.
This addition contract covers scalar intervals only. Other arithmetic operators,
mixed interval identities, plain-integer mixing, and interval matrix/broadcast
addition remain unsupported.

Output templates require exact equality between the resolved interval and its
schema: signedness, width, bounds, and upper inclusion all participate. Recursive
aggregate materialization preserves that identity and existing dimension witnesses.

## Candidate publication

Single and batch readiness validate initialized interval candidates before locking
cells or entering the infallible commit gate. Validation reads exact typed views;
it does not construct a canonical payload copy. Matrix membership uses logical
coordinates, not padding or spare capacity, and reports row-major member indices.
Empty geometry requires no scan of an empty large axis.

A read lease remains held from membership validation through commit or abort so
writers and host-arena projections cannot invalidate the checked bytes. Required
in-place candidates use their matching retained exclusive undo lease. Refusal
retains rollback authority and leaves accepted values, aliases, schemas, shapes,
and publication revisions unchanged. A later valid candidate can use the same
cell or activated runtime instance.

## Positional selectors and transport

Managed positional-index binding selects physical integer backing from the
interval base width while retaining the exact input schema, shape, identity, and
publication authority. One-based portable index limits still apply: zero, negative
members, or overflow may belong to the interval while being invalid selectors.
A late invalid matrix member must reject without committing any output prefix.

Checked host conversion validates membership before admitting a base value.
Unconverted live base snapshots cannot implicitly narrow. Source and decoded
artifacts preserve scalar and aggregate identity, exact 64/128-bit values, and
same-instance rejection and retry. The core type, snapshot, managed publication,
registered selector, and public runtime suites own these contracts.
