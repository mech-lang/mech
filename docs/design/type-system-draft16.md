# Draft 16 checker and turn evaluator

The ordinary `mech run` path checks supported typed Platform source by default
and resolves sibling modules through the runtime resolver. The file stem names
the module. Each client sees the decoded public interfaces of its dependencies.
Use `mech check` to supply the modules in dependency order without executing
them. Add `--run` to that command to execute the last module in a stdout fixture.

The [implementation and verification plan](draft16-implementation-plan.md)
tracks the remaining work and the [measurements](measurements/draft16.md)
compare paired executions of two demonstrations.

## Try a bounded callback

From the repository root, build the CLI and run the
[relay](../../examples/draft16/relay.mec) and its
[client](../../examples/draft16/client.mec).

```sh
cargo build --locked --bin mech --no-default-features --features run,pretty_print,draft16-native,draft16-gpu
target/debug/mech run --quiet examples/draft16/client.mec
target/debug/mech check examples/draft16/relay.mec examples/draft16/client.mec
target/debug/mech check --run examples/draft16/relay.mec examples/draft16/client.mec
```

Checking alone prints diagnostics and module summaries on stderr. Running
stages three sends and prints the following lines on stdout after commit.

```text
hello
audit
x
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

The default numeric backend for `run` is resident. Choose `--backend interpreter`,
`--backend resident`, `--backend native` or `--backend gpu` to require a Platform
session. Native and GPU support require the corresponding build features.
Use `--no-opt` to disable initializer reuse, queue planning, shared lane plans
and backend specialization. The checker runs in both modes. Constant reuse
is limited to materialized, immutable, copyable values.

The following pair shows how to inspect a plan without a benchmark harness.
The JSON emitted by `--runtime-info` exposes the selected backend, planner
calls, reused lanes, dispatches and queue counters. Both executions must add
three lanes. Expect three binary plans with optimization disabled and one
with optimization enabled.

```sh
row='~a<[m_f64]:1,3> := [1 2 3]
~b<[m_f64]:1,3> := [4 5 6]
sum := a + b'
target/debug/mech run --quiet --backend resident --runtime-info --no-opt "$row"
target/debug/mech run --quiet --backend resident --runtime-info "$row"
```

The [sensor example](../../examples/draft16/sensors.mec) installs a replaceable
callback under a one-write contract. Its `tick` handler can stage up to eight
writes per turn. The measurement harness triggers the handler repeatedly.
Running the source alone activates the program without generating a tick.

## Embedding

The Rust entry points are in `mech_engine::draft16` with the `compiler` and
`serde` features enabled.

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

The shared Platform evaluator owns control flow, checks, exact arithmetic
and ordered effects. The interpreter executes primitives on the host. The
resident, Cranelift JIT and wgpu backends receive eligible floating-point
primitives with the representation and rounding sites already chosen.
Unsupported numeric lanes remain on the checked host path. Execution counters
distinguish kernel dispatch from host work. Device failures abort the turn.

Routing is still split. Common scalar expressions pass through the checker
before ordinary artifact lowering. Existing document state migration,
catalog calls, driven observations, literate documents and compiled bytecode
still use the document and artifact paths. A full typed artifact format and
standalone AOT execution of arbitrary Platform callbacks remain open. The
source runtime supports a narrower set of provider schemas than the engine
embedding API. Durable provider recovery requires host support.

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
cargo test --locked -p mech-syntax --features compiler,serde --lib draft16
cargo test --locked -p mech-engine --features compiler,serde,resident-artifact \
  --test draft16_contracts --test draft16_numbers --test draft16_tables --test draft16_turns
cargo test --locked -p mech-runtime --features full_compiler,resident-routing-source,serde,mech-core/full --lib
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu --features draft16-gpu,draft16-native \
  --lib --test draft16_conformance -- --nocapture
MECH_REQUIRE_GPU=1 cargo test --locked -p mech --no-default-features \
  --features run,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host
```

Repeat the engine command with `--release`. The cross-backend and turn
suites exercise both optimization modes in one process. Setting
`MECH_REQUIRE_GPU=1` makes missing hardware a failure. The build profile
and the Mech optimization setting are independent.

## Source and artifact migration

Use `set/proper-subset` and `set/not-equals`. Rebuild artifacts that name
the previous underscore operations. Their canonical operation IDs changed.
Identifiers use hyphens. The underscore in `counts_keys` projects a member,
and the one in `m_f64` separates a unit from its representation. Leave
context paths, digit separators and the empty literal unchanged.
