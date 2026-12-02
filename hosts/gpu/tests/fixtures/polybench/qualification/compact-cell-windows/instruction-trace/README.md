# Seidel-2D interior cell

The rectangular window check removes 35 AArch64 instructions from the successful steady path for one interior cell. Both traces include dispatch to the cell and the backedge after storing its result.

| Work per cell | Previous | Candidate | Pinned strict C |
| --- | ---: | ---: | ---: |
| Instructions executed on the selected path | 108 | 73 | 19 |
| Conditional branches checking coordinates, loads or the store | 12 | 2 | 0 |
| Integer multiply-adds for matrix addressing | 9 | 2 | 0 |
| Matrix loads | 9 | 9 | 3 |
| Matrix stores | 1 | 1 | 1 |
| Ordered floating-point additions | 8 | 8 | 8 |
| Floating-point divisions | 1 | 1 | 1 |

These are counts derived from disassembling the successful path. The candidate executes a combined input-window test and a destination check per cell. It still reloads the nine input values. Strict C carries overlapping neighbors between columns. Scores for elapsed time have separate controls and receipts.

The two emitted Mech Objects match their respective original and decoded forms, and the isolated and joined compilers emitted byte-identical Objects for Seidel. All measured complete-call and compiled-entry executables also match exactly across isolated and joined plans for each arm. The fresh joined comparison includes the same current runtime source for both arms. The enclosed equivalence record includes both C executable hashes.

To reproduce, extract `inputs.tar.gz` into a fresh directory. Run `python3 workload.py` there and compare the output byte-for-byte with `workload.json`. The verifier checks each instruction in both traces against the Mach-O text bytes, validates fall-through and branch targets, identifies both backedges and verifies the per-form Object hashes from the executable comparison. See the preceding Seidel attribution dossier for the pinned C donor, path and samples.
