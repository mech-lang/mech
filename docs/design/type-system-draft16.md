# Draft 16 in the resident graph

Full source builds use Draft 16 by default. The canonical parser supplies
one retained document. The compiler lowers checked expressions, control
flow and provider actions into the existing graph. Source and bytecode use
the same resident coordinator.

| Command | What runs |
| --- | --- |
| `mech run` | The resident graph. `--runtime-info` reports the route and program revision. |
| `mech build` | The graph compiler followed by the chosen bytecode or native build. |
| `mech run --legacy-types`, `mech build --legacy-types` | The earlier typing rules for existing source. |
| `mech run --draft16-reference` | The in-memory conformance evaluator with volatile state. |
| `mech check` | Check named modules in dependency order. An explicit `--run` calls the reference evaluator. |

The old `--draft16` flag still selects the default. Selecting a backend
or disabling optimizations preserves the source rules. Unsupported graph
programs fail compilation. Bytecode keeps its compiled operations, including
when a source compatibility flag is present.

For older source, check divisors before division and use an explicitly
typed binding to round a wide integer before passing it to a floating
parameter. Draft 16 rejects constant nonfinite results and implicit calls
that can lose precision, even when the current integer fits.

The [default parity checks](draft16-implementation-plan.md#default-readiness)
exercise both input forms on four numeric executors. The [GPS/IMU graph measurements](measurements/gps-imu-graph.md)
exercise decoded bytecode. Earlier [callback and row measurements](measurements/draft16.md)
and [GPS/IMU reference measurements](measurements/gps-imu.md) exercise the
reference evaluator.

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

To check the same modules separately, pass dependencies first. Checking
alone writes module summaries to stderr. `check --run` grants only string
writes to the `line` path on `cli/stdout` and uses the reference evaluator.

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
matrix. It does not preserve the unit in public output metadata yet.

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

`--no-opt` turns off optional type-driven graph rewrites, packed filtering,
lane batching and numeric specialization. Mandatory checks remain active.
Configured compute hosts keep their own backend selectors and require the
default source and optimization settings. For Cranelift AOT on eligible
graphs, build a CLI with `cranelift_build` and select
`build --backend cranelift`. AOT has a separate operation support matrix.

The following pair uses the reference evaluator to inspect its planner.
The JSON emitted by `--runtime-info` exposes the selected backend, planner
calls, reused lanes, dispatches and queue counters. Both executions must add
three lanes. Expect three binary plans with optimization disabled and one
with optimization enabled.

```sh
row='~a<[m_f64]:1,3> := [1 2 3]
~b<[m_f64]:1,3> := [4 5 6]
sum := a + b'
target/debug/mech run --draft16-reference --quiet --backend resident --runtime-info --no-opt "$row"
target/debug/mech run --draft16-reference --quiet --backend resident --runtime-info "$row"
```

The [sensor example](../../examples/draft16/sensors.mec) installs a replaceable
callback under a one-write contract. Its `tick` handler can stage up to eight
writes per turn. The measurement harness triggers the handler repeatedly.
Running it with `--draft16-reference` activates the program. A tick
requires an explicit trigger from the host.

## Running a GPS/IMU host

The [benchmark](../../hosts/gpu/src/bin/draft16_gps_imu.rs) compiles the
[Mech source](../../examples/draft16/gps-imu.mec) and its relay import,
encodes the resident artifact and loads the bytes into a new runtime. The
[driver](../../hosts/gpu/src/bin/draft16_gps_imu/graph_sensor.rs) authorizes
and samples only the paths present in the packet. A GPS packet carries both
the row and elapsed time. An IMU packet carries acceleration. A simultaneous
packet supplies both in one turn. Idle periods submit no packet.

The existing resident scheduler runs the filter, history shifts, length
projections, state updates and deferred send. The four backend choices
select the f64 arithmetic implementation. The compiler specializes the
installed one-write logger for the artifact lifetime and rejects updates to
the callback. Changing its implementation requires a new checked artifact.
The combined handler must concatenate the independent handlers in order.

A variable-width u16 row must declare both axes, as in
`~current<[mm_u16]:1,*> := []`. The event compiler rejects an omitted
shape, an unknown first axis, a non-row or a fixed u16 width. It supports
fixed-width f64 rows separately. The reference host also checks
the rank and first axis of a declared dynamic row.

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
Use the separate `draft16-reference-gps-imu` binary for the historical evaluator.

```sh
cargo run --release --locked -p mech-gpu --features gps-imu --bin draft16-gps-imu -- \
  --backend all --samples 11 > gps-imu.csv
python3 scripts/summarize-gps-imu.py gps-imu.csv
```

## Embedding

Use `RuntimeBuilder::build_compiler()` or `RuntimeBuilder::build()`
with the usual catalog. Full compilers enable Draft 16 automatically.
For older source use `ProgramCompiler::with_legacy_types()` or
`MechRuntime::use_legacy_types()`. The existing `with_draft16()` and
`enable_draft16()` restore the default. Reduced builds without the compiler
keep their compiled subset. `compile_executable` accepts a retained
`SourceDocument` and `compile_root_executable` accepts a resolved root.
A retained document keeps its canonical URI for sibling resolution.
`SourceRequest::new` selects a host root. Use `SourceRequest::import` for
dependencies, including inline code with no referrer. A capability-checked
filesystem resolver requires import permission for the dependency and
every file it includes. Read and resolve permissions alone cannot authorize
an import.

For reference execution select `ProgramCompiler::with_draft16_reference()`
or `MechRuntime::enable_draft16_reference()`. Set the numeric backend with
`configure_platform` and customize individual passes with
`set_platform_optimizations` before loading. Use `trigger_platform` for a
named event. Inspect `platform_stats` and `platform_staging_stats` after
each attempted turn.

For low-level reference tests use `mech_engine::draft16` with `compiler`
and `serde` enabled.

1. Call `Module::compile(name, source, imports)` with previously checked
   interfaces. `Interface::encode` and `Interface::decode` preserve declaration
   origins, constructor selection, size expressions, transfer modes, typed
   access paths, recovery classes and write bounds. Establish interface
   provenance in the embedding host.
2. Use `Program::link` in dependency order. It checks agreement with each
   imported interface and verifies requested generic instances in the module
   that defines them. A failed link leaves the entry module uninstalled.
3. Bind provider schemas with `Host<Value>::bind` and supply live grants with
   `grant`. Use `input` for samples and `set_budget` for queue limits.
   The `check --run` fixture grants only string writes to the `line` path on
   `cli/stdout`. Ordinary `run` uses runtime capability admission and the
   registered providers.
4. Call `Program::run` for activation and `Program::trigger` for a named
   `~>` handler. Retain the same `State` and host across events. An aborted
   turn leaves the previous committed state and queue intact.
5. To change a mutable callback, call `Program::replace` with a linked export,
   or `replace_host` with a trusted contract and a function returning a
   result and deferred send intents. An incompatible replacement leaves
   the installed implementation in place.
6. Call `Host::dispatch` in order after acceptance. A denied or uncertain
   send holds subsequent sends. Confirm delivery status or use a provider
   supporting deduplication by action ID before retrying an uncertain send.
   Keep committed state when delivery fails.

The core `turn` module also exposes `Participant` for isolated preparations,
`Evidence` for versioned facts, and `history` for producer delays and
checked storage estimates. The host owns participant recovery. Decisions,
action identities and pending deliveries are process-local.

## Coverage and boundaries

The canonical document parser retains extended annotations as syntax
nodes. The kind resolver interprets their spelling. Both graph and
reference compilation use the retained tree. On a type error neither
mode retries the program under different semantics.

The [ordinary Draft 16 arithmetic builder](../../src/engine/src/source_semantics/numeric_boundaries.rs)
checks known f32 and f64 results at the operation precision. It inspects
the result schema of calls and operators, including `matrix/dot` and
`math/sqrt`. It retains `core/require-finite` on unproved floating results
including compound updates and selected matrix stores. The [source and decoded tests](../../src/runtime/tests/draft16_graph.rs)
check that failed updates leave the previous publication readable.

The [closed-call lowering](../../src/engine/src/source_semantics/typed_calls.rs)
currently handles straight-line, statically linked callbacks with string
results and terminal text sends. It refuses to erase a required grant
when an implementation is silent. The [scalar lowering](../../src/engine/src/source_semantics/typed_scalar.rs)
keeps open literals exact up to their destination, specializes real scalar
functions with unit parameters, and emits checked `core/rescale-f64`
and `core/quantity-ratio` operations where needed. Live ratios of unit
scales use positive u64 factors. Rational division cross-cancels factors
before validating the reduced signed numerator and positive denominator.
Fixed f64 matrices support same-unit addition and subtraction. The public
numeric snapshot describes physical storage. A complete exported semantic
quantity schema is still pending.

The [packet handler lowering](../../src/engine/src/source_semantics/typed_events.rs)
supports mutable rows with a checked integer unit factor, turn-local filter
widths and history shifts. General mixed-scale matrix arithmetic remains
outside this subset.

A pure scalar [tick handler](../../src/engine/src/source_semantics/typed_tick.rs)
can invoke a mutable scalar callback. The compiler builds one lazy match
arm per admitted target. The selected index lives in a retained slot.
Use `MechRuntime::replace_platform_callback(slot, module, export)` between
turns to select a compatible linked export. An incompatible target leaves
the current choice active. The selector table uses wire graph revision 17.
Changes to the signature or alternative ordering invalidate migration of
that index. The host cannot install arbitrary new code in a compiled slot.

An unbound `tick` is an explicit resident step trigger. A declared trigger
keeps its existing event identity. Bytecode and AOT consume ordinary
graph operations. Backend restrictions on those operations still apply.

General effectful callback replacement and general typed views remain
reference-only.
In reference mode the host evaluates control flow, exact arithmetic,
checks and ordered effects. Selected numeric backends receive eligible
floating-point lanes with representations and rounding sites fixed.
Counters distinguish kernel dispatch from host work. A device failure
aborts the turn.

Reference mode requires an explicit tick handler to step. It does not implement
resident dependency refresh or state migration. An opaque reference value keeps
its output identity but has no detached snapshot.

The parser covers the Platform forms exercised in the fixtures. Nested
named functions need concrete signatures. Imported generics with borrowed
affine parameters require additional evidence and are rejected conservatively.
Guard inference recognizes a direct remainder-equals-zero proof. More
general proofs may need a checked binding. The evaluator bounds call
depth at 32 and limits large exact powers. Isolated destructive reads are
available through the core participant API. The source evaluator supports
observations and deferred writes. Durable recovery and automatic scheduling
and history planning remain integration work.

## Verification

```sh
cargo test --locked -p mech-core --features full --lib
cargo test --locked -p mech-syntax --features compiler,serde --lib
cargo test --locked -p mech-syntax --features compiler,serde \
  --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows \
  --test canonical_multiline_comprehensions --test canonical_document_classification
cargo test --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full \
  --test canonical_source_structures --test draft16_contracts --test draft16_numbers --test draft16_tables --test draft16_turns
cargo test --locked -p mech-runtime --features full_compiler,resident-routing-source,serde,mech-core/full --lib --test draft16_graph
cargo rustc --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu -- --test
MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --test-threads 1 --nocapture
cargo build --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu --features draft16-gpu,draft16-native \
  --lib --test draft16_conformance -- --nocapture
MECH_REQUIRE_GPU=1 cargo test --locked -p mech --no-default-features \
  --features run,build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host
```

Repeat the engine command with `--release`. The cross-backend and turn
suites exercise both reference optimization modes in one process.
The CLI tests check that the flags stay independent, source and bytecode
have matching revisions, denied grants prevent delivery and sends stay
in order. Setting
`MECH_REQUIRE_GPU=1` makes missing hardware a failure. The build profile
and the Mech optimization setting are independent.

## Source and artifact migration

Use `set/proper-subset` and `set/not-equals`. Rebuild artifacts that name
the previous underscore operations. Their canonical operation IDs changed.
Identifiers use hyphens. The underscore in `counts_keys` projects a member,
and the one in `m_f64` separates a unit from its representation. Leave
context paths, digit separators and the empty literal unchanged.
