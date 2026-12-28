# Durbin reflected-update evidence

The source-derived compact lowering reused one private vector through all 39 Durbin pivots. It loaded both old cells of each reflected pair before evaluating and storing their updates. The original and decoded artifacts produced identical output bits, error codes and source origins on the fresh previous and candidate drivers.

| MINI full run | Previous | Candidate |
| --- | ---: | ---: |
| Payload requests | 40 | 1 |
| Payload bytes requested | 20,288 | 320 |
| Peak live payload bytes | 1,024 | 320 |
| Final live payload bytes before cleanup | 512 | 320 |
| Bytes copied into the initial private vector | 320 | 320 |
| Bytes zeroed | 0 | 0 |

The unchanged seed copy was attributed to source site 15. The previous implementation’s recurring allocation was attributed to site 86. The candidate executed phase header 4 once and recorded 819 completed cell stores at map site 53. Those writes comprise 380 two-cell pairs, 20 unpaired centers and 39 endpoints. Source-level full iteration would visit 1,560 cells. The previous scalar append path did not count physical stores, so its observed store total is unavailable.

The previous aggregate allocation and live-out evidence was generated for this round. The source-by-site breakdown for its 39 replacement allocations comes from an earlier diagnostic whose corresponding ordinary Object is byte-identical to this round’s previous Object in both artifact forms. The archive retains both Objects and diagnostics. The candidate’s work Object has the same output bits and heap totals as its ordinary Object. Its ordinary Object also matches the uninstrumented prototype byte for byte.

## Correctness and transfer

| Witness | Observed behavior |
| --- | --- |
| Unchanged 40-cell program | One 320-byte seed request, 819 completed stores, one phase entry. The failing 41st extent returns status 0x19401 at source 49, preserves the output canary and permits a successful retry. |
| Renamed seven-cell program and signed data | Requests fell from seven to one, cumulative bytes from 440 to 56, and peak bytes from 128 to 56. The update completed 27 stores. |
| Subtraction and negated endpoint | The changed arithmetic remained eligible, completed 27 stores and matched every previous result word. |
| Third old-cell dependency | The proof declined. The complete call retained its seven requests and 440 bytes and reproduced the previous output. |
| Cutoff shifted to k − 1 | The first update refused the fast path before a store. The ordinary update reserved a 64-byte replacement, subsequent updates re-entered the phase, and 20 completed stores were observed across the full call. Two requests consumed 120 bytes. |

Each original/decoded geometry or arithmetic witness runs original inputs, prefix extents 0 through 4, altered data, aliased borrowed input vectors, a late failure and a retry. The Rust worker checks every borrowed vector for mutation, the full public-output canary on failure, and zero live payload after cleanup. The independent arithmetic oracle checks the mathematical result and the cross-driver comparison checks all emitted F64 bits.

An additional linked worker exercised every extent from 0 through 41, an aliased extent-3 call, and a final extent-40 retry. All 44 cases in each artifact form matched the store count. Thirteen Rust regression tests passed, including the linked checked-in test and twelve transactional tests. The twelve-test transcript was recorded on the initial transformation before the final diagnostic-only change. The checked-in linked test transcript was recorded on the final compiler.

## Reproduction

The compiler source commit is `cedade075f3ea8f839733e3e4d594aa2c98352f3`. The archive contains the build command, compiler SHA-256s, checked source snapshots, Mech programs, normal and diagnostic Objects, linked Apple Silicon workers, their Rust sources, packet layouts and inputs, raw transcripts and independent reference implementations. The native worker replay compares its newly produced stdout and stderr byte for byte with each archived stream. It takes no timings.

```sh
shasum -a 256 -c SHA256SUMS
python3 verify.py
python3 verify.py --replay
```

To repeat source compilation, extract the archive, set REPO to a checkout of the recorded source commit, and set PREVIOUS and CANDIDATE to the corresponding compiler executables. The following commands write new directories.

```sh
tar -xzf raw.tar.gz
python3 bank-qualification/check.py --repo "$REPO" --driver "$PREVIOUS" --out fresh-previous --case durbin
python3 bank-qualification/check.py --repo "$REPO" --driver "$CANDIDATE" --out fresh-score --case durbin --baseline fresh-previous/evidence.json
python3 bank-qualification/check.py --repo "$REPO" --driver "$CANDIDATE" --out fresh-work --case durbin --diagnostic --baseline fresh-previous/evidence.json
python3 phase-diagnostics/run-work.py "$REPO" "$CANDIDATE" fresh-attribution durbin
for variant in minus foreign cold-first; do
  python3 reflected-phase/review/shape-witness/check.py --repo "$REPO" --driver "$PREVIOUS" --out "previous-$variant" --case durbin --variant "$variant"
  python3 reflected-phase/review/shape-witness/check.py --repo "$REPO" --driver "$CANDIDATE" --out "candidate-$variant" --case durbin --variant "$variant" --diagnostic --baseline "previous-$variant/evidence.json"
done
```

The portable verifier can check the receipts on any platform with Python 3. The captured native executables require a compatible arm64 Darwin host. This package contains physical-work and correctness evidence. Timings are published separately.
