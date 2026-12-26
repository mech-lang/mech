# Draft 16 checker and turn evaluator

The `mech check` command checks Platform modules in dependency order. The file
stem supplies the module name. Each client sees the decoded public interface
of its dependencies. Only the final module runs, and only with `--run`.

## Try a bounded callback

From the repository root, build the CLI and run the
[relay](../../examples/draft16/relay.mec) and its
[client](../../examples/draft16/client.mec).

```sh
cargo build --locked --bin mech --no-default-features --features cli_core,compiler,serde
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

Use `check --run --no-fold` to evaluate closed initializers again. The same
checker runs in both modes. Constant reuse is limited to materialized,
immutable, copyable values. A live input, a context or an affine owner
cannot enter a function through a capture.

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
   The CLI grants only string writes to the `line` path on `cli/stdout`.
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

This is an opt-in reference implementation of the proposed language. The
existing document interpreter, resident execution and native and GPU
lowering retain their own frontends. The new evaluator uses exact
intermediates for numeric evidence and rounding. No backend performance
or identical storage layout is implied by these tests.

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
cargo test --locked -p mech-engine --features compiler,serde \
  --test draft16_contracts --test draft16_numbers --test draft16_tables --test draft16_turns
cargo test --locked -p mech --no-default-features --features cli_core,compiler,serde \
  --lib cli::commands::draft16
```

Repeat the engine command with `--release`. The turn suite exercises the
two initializer modes in one process and compares raw floating bits and
ordered payloads.

## Source and artifact migration

Use `set/proper-subset` and `set/not-equals`. Rebuild artifacts that name
the previous underscore operations. Their canonical operation IDs changed.
Identifiers use hyphens. The underscore in `counts_keys` projects a member,
and the one in `m_f64` separates a unit from its representation. Leave
context paths, digit separators and the empty literal unchanged.
