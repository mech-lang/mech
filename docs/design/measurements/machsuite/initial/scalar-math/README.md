# MachSuite FFT transpose and backprop on the compact Mech host

Compiler `f7283193cdae81db373b823850248a18553a6c6c` on origin PR #1001 base `224ab591f98f7c61d9df018f7961802f5f6b97b1`.
The compiler emits standalone Cranelift Objects. The compact Rust caller links
each Object directly. Source and decoded ProgramArtifacts qualify individually.

| Benchmark | Compiled entry Mech/Clang (95% CI) | Complete call Mech/Clang (95% CI) | Maximum absolute output error |
|---|---:|---:|---:|
| fft-transpose | 9.739× (9.436–9.921) | 9.842× (9.678–10.093) | 8.88e-16 |
| backprop | 3.515× (3.508–3.519) | 3.521× (3.516–3.524) | 0 |

The result divides the Mech median by the corresponding C median, with 48
matched blocks per benchmark and boundary. Each execution order occurs equally
often. Intervals use 10,000 matched-block bootstrap resamples. Warm-up calls and
timed calls both check every live-out. Hardware is Apple M3.

Compiled entry starts with input bindings, the storage context and the result
slots ready. Complete call includes binding, call-owned storage, all numerical
work and reclamation. Inputs are ready in the caller and validation runs outside
both clocks. The published C interfaces update caller-owned arrays. Mech
returns owned matrices on these ports.

The baseline is untouched MachSuite C at
`6236e593012cb86b0d2f08d9fb9ba0411ff989b4`, built with
`Homebrew clang version 23.1.4` and `-std=gnu11 -isysroot /Library/Developer/CommandLineTools/SDKs/MacOSX.sdk -mmacosx-version-min=14.0 -O3 -mcpu=native -fno-fast-math -ffp-contract=off`. Address and undefined-behavior
sanitizer runs pass at both call boundaries.

Backprop's shipped answer file differs from the published program by as much
as 1.834696. The pinned C program built
at strict O0 and O3 and an independent ordered Python implementation agree
exactly on 5,251 values. That agreement supplies the
backprop reference. The Mech port uses explicit row and column coordinates
for C's row-major weight reinterpretation and normalization order.

Both encodings of all 30 PolyBench Objects match their pre-change bytes.

[Ratios](ratios.csv) · [Results with intervals](results.json) · [Inputs, receipts and code](evidence.tar.gz)
