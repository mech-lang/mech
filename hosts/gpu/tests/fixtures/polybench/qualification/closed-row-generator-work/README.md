# Deriche closed row generator

The compact compiler borrowed a contiguous image row for the causal and anticausal state machines. Each consumer kept its source-index order. The scalar/exact binary operator that combines the two outputs used the shared two-lane F64 kernel and scalar tail. All 4,096 output cells matched the previous complete call bit for bit, for both the original and decoded program.

| Full MINI call | Previous | Candidate |
| --- | ---: | ---: |
| Payload requests | 666 | 6 |
| Requested bytes | 795,008 | 196,608 |
| Heap growth copy bytes | 176,128 | 0 |
| Heap zero-fill bytes | 131,072 | 0 |
| Explicit copy bytes | 65,536 | 65,536 |
| Peak live payload bytes | 111,040 | 65,536 |
| Final live payload bytes | 32,768 | 32,768 |
| Complete ordinary entry stack frame | 992 | 38,640 |
| Complete ordinary machine-code bytes | 25,168 | 36,904 |
| Complete ordinary Object bytes | 29,376 | 41,400 |

The two previous growing builders each made ten reservations and copied 88,064 bytes. The four child state-machine regions each dispatched 64 times. On the candidate, source headers 35 and 200 each completed once, published 4,096 cells, and copied their 32,768-byte private output into a result owner. Four explicit transposes at 193, 194, 358 and 359 supplied the other four allocations. Both outer passes share the same 37,368-byte private stack area. Each uses 448 F64 scratch cells plus its result staging, descriptor and capture words. The generator still clears private stack scratch and initializes child banks. These operations are outside the heap counters.

## Source transfer and recovery

| Independent source | Previous requests | Candidate requests | Result |
| --- | ---: | ---: | --- |
| 3×5, two row readers | 19 | 2 | Lane pairs and the odd tail matched the forward/reverse oracle. |
| 5×4, subtraction | 30 | 2 | Changes to coefficients and the final binary operator matched every expected bit. |
| 5×5, second reader selects a column | 30 | 30 | The repeated-row proof declined. |

Every fixture exercised signed images, changed coefficients, an impulse, a NaN late in the input, malformed but safely backed input geometry, and a same-heap retry. On finite legal inputs the verifier checked every output against an independent ordered F64 oracle. The candidate and previous workers also matched output bits and native status/origin on all inputs, including successful NaN propagation and shape failures. The Rust workers checked input immutability, full failure canaries and cleanup.

The pre-fix candidate failed at transpose origin 165 when one workspace allocation was available. The previous source failed at child origin 33 under the same grant. A regional proof cannot establish the funding of a later operation, so the bounded storage path preserves source allocation order. The corrected code matched origins 21 at zero capacity and 33 at one allocation. A roomy arena produced the baseline output and allocation transcript.

## Verification

The archive includes the two full attribution runs, the 18 generic actors, exact source and emitted Objects, complete linked executable and Rust runtime sources, raw output words, input packets, build and test transcripts, independent arithmetic oracle, source-reproduction scripts and the pre-fix failure. Compiler and Object identities are in qualified.json. The archive’s SHA-256 manifest covers every member. Verification uses Python 3. Native replay requires compatible arm64 Darwin and checks stdout and stderr byte for byte.

```sh
shasum -a 256 -c SHA256SUMS
python3 verify.py
python3 verify.py --replay
```

To compile and run the untimed evidence on the matching source checkout, extract raw.tar.gz, set REPO, PREVIOUS and CANDIDATE to the checkout and compiler paths, and use new output directories.

```sh
python3 witness/check.py --repo "$REPO" --driver "$PREVIOUS" --out fresh-previous
python3 witness/check.py --repo "$REPO" --driver "$CANDIDATE" --baseline fresh-previous/evidence.json --out fresh-normal
python3 witness/check.py --repo "$REPO" --driver "$CANDIDATE" --baseline fresh-previous/evidence.json --out fresh-observed --diagnostic
python3 phase-diagnostics/run-work.py "$REPO" "$PREVIOUS" attribution-previous deriche
python3 phase-diagnostics/run-work.py "$REPO" "$CANDIDATE" attribution-candidate deriche
```

The previous driver SHA-256 is `0ff93e37a053e54b1d47f8227cae1486510193b1e72c4652d7728a9f8371e636`. The candidate driver SHA-256 is `c38af337c7df7389ac40cfe3f3d68be3b4516612d581da9071336a086850e599`. All numerical evidence in this package is untimed. The paired performance measurements are published separately.
