# Saved compiler profiles and compact artifact packages

This increment targets the reviewed #1005 branch `codex/native-policy-validation` at commit `66ef018959f7511e28d97b556a4f81f007fa53a7`, tree `5d58463ed49bfa5549521f6dee11cfaf560f9c54`. The separate reviews remain open above the `integration/v0.4` pin `b195551e263a777df5dc8d37855427d0b9000d54`. [#1002](https://github.com/mech-lang/mech/pull/1002) · [#1003](https://github.com/mech-lang/mech/pull/1003) · [#1004](https://github.com/mech-lang/mech/pull/1004) · [#1005](https://github.com/mech-lang/mech/pull/1005)

The compiler and test commit qualified on M1 is `7efb71ff5fcc528c9711df525d422b69bf7dbf6d`, tree `9268d138000bebc20553555b243377ec530f5dfb`. Its child commit adds this handoff. The review branch is `codex/native-compiler-profile-package`.

## Command and replay

```sh
mech --no-config build main.mec --backend cranelift --emit compact-artifact \
  --compiler-config compiler.mcfg --out ./compiled-program

mech --no-config build ./compiled-program/program.mecb \
  --backend cranelift --emit compact-artifact \
  --compiler-config ./compiled-program/compiler.mcfg --out ./replayed-program
```

The compiler input uses Mech `.mcfg` syntax. Worker counts and byte alignment are integers. Named modes use atoms, switches use booleans, and an omitted field or `_` inherits the default. The restricted evaluator returns atoms through its existing string representation. [Schema and examples](native-compiler-inputs.md#saved-compiler-profiles-and-compact-artifact-packages)

A completed package contains the object, descriptor, canonical bytecode, exact saved configuration, v3 report, source provenance, and selected verified profile files. The manifest records the running compiler digest and file integrity. The same compiler build and feature closure, standard catalog, target, and ISA reproduce the object, descriptor, bytecode, configuration, and selected profile bytes after relocation. Reports and manifests can differ because they record paths and timings.

The CLI delegates to the configured compact emitter. Compiler code generation, report v3, the runtime ABI, and execution behavior retain their existing implementations. The shared evaluator extraction lets the new CLI schema and the existing runtime schema lower the same restricted Mech values independently. The existing SHA-256 crate is enabled for the package, and the build-only feature declares its source catalog and resident source routing dependencies explicitly.

## M1 validation

The locked release checks on `nightly-2026-03-03` passed 13 runtime profile unit tests, 89 runtime config integration tests, 22 build command and compact unit tests, six focused CLI and resident build tests, and one Cranelift-disabled CLI test. The retained-source and bytecode products were checked for both scalar and numeric programs. An additional resident native build linked and ran the scalar program and returned 42. The compact and build-only feature checks and the repository native codegen and module layout checks passed. [Commands, checks, and exit statuses](https://github.com/mech-lang/benchmarks/blob/73e8e4ebfa841cd0c2ad288c06c3cf1e8e339a77/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/7efb71ff5fcc528c9711df525d422b69bf7dbf6d/compiler-profile-package-m1/validation.md)

The frozen encoder and relocated replay both returned success. Their nine portable files were byte-identical. Each of the five selected profiles matched its declared, compiler-observed, and packaged SHA-256. The executing encoder compiler SHA-256 was `b2f0ec99c78ec34bdaef572043482deb0cca753e56e06332993c777d8ebc3274`.

| Product | Bytes | SHA-256 |
| --- | ---: | --- |
| `program.o` | 157,264 | `e4325602c6a5a4507ba637eee5d34ada9bda77bbb334fefb8ff53324d720e214` |
| `metadata.json` | 379,847 | `c2448f4197863733301810dca0e8d721d1932afa32b5172e933843b07e2464ef` |
| `program.mecb` | 1,034,027 | `c6529d934f020f07f8e59f13fab40927e066649e202269818ad3f009a942a8c3` |

The evidence commit `73e8e4ebfa841cd0c2ad288c06c3cf1e8e339a77` records the recipe conversion, configuration and profile hashes, both manifests and reports, and the commands and test logs. It extends the corrected policy evidence `d16063be327615ea5d93c2fc2d3602f789e6aed8`. Local validation was focused on the changed paths. The broader generated-project integration tests, ignored encoder suite, and historical timing campaigns were outside this acceptance run. [Evidence directory](https://github.com/mech-lang/benchmarks/tree/73e8e4ebfa841cd0c2ad288c06c3cf1e8e339a77/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/7efb71ff5fcc528c9711df525d422b69bf7dbf6d/compiler-profile-package-m1)

The next increment covers supported compact invocation, resource requirements, and library admission, followed by bounded offline tuning. [Closed-library contract](native-closed-library.md)
