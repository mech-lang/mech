# Strict C kernel attribution for Nussinov and Correlation

The strict C controls are the pinned benchmark executables used as compiled-entry denominators. On Apple Silicon, run `python3 verify.py --native` to rebuild and exercise the probes. On any Python 3.11+ host, `python3 verify.py` verifies the recorded identities, numerical bytes and source-order Nussinov comparison counts. The accompanying diagnostics collect zero timings.

**Nussinov.** The timed recurrence visits 34,220 split terms. The MINI sequence has 2,517 ties and zero strictly better split candidates. A second sequence produces 140 strict improvements and 7,652 ties. Both diagnostic copies agree on every output word with the independent recurrence. The inner nine instructions occur in both the warm-up and the timed copy. The retained bytes come from the timed copy beginning at `0x1000037e4`, with the inner split loop at `0x1000038c0`.

**Correlation.** The timer calls a 3,492-byte function that writes the 28 diagonal cells with 27 counted passes through one store and one pass through the final store. The pristine and counted functions match all 784 reference output words and all mutable numerical arrays. Source and native attribution apply to these MINI input shapes.
