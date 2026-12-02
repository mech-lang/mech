# Warm Gram–Schmidt entry profile for the magnitude-scan experiment

Each worker ran 120,000 warm entries per period, with identical borrowed inputs, fresh owners per call, and 2,100 bit-matched output cells on an untimed preflight. The 127 µs run sampled the preceding compiler first. The 223 µs run sampled the candidate first. Stage 1 counts cover the entire ordinary entry, including any runtime called within it. They exclude setup and reclamation outside the entry. All four captures matched the bytes before and after the measured process loop, the linked binary, and all unrelocated instructions of their frozen score Object.

| Instruction region | 127 µs | 223 µs |
| --- | ---: | ---: |
| Previous SIMD coefficient and residual finite checks, including tile end | 11.46% | 11.70% |
| Candidate factor scan | 1.13% | 1.14% |
| Candidate matrix scan including loop control and reduction | 14.65% | 14.67% |
| Candidate complete range scan | 15.78% | 15.81% |

For each pair of columns the emitted scanner loads 20 matrix vectors, reloads the stack-held matrix base 18 times and executes 20 shifts, 20 ANDs and 20 ORs. The checked previous residual arithmetic and its journal stores occupied a further 16.46% and 16.71% together. Those samples cannot isolate the cost of the old journal stores. The physical witness separately counted 8,960 checked input words and zero backup writes in the new route. The generated routine grew by 3,600 bytes. These captures measure warm entry execution. They cannot establish an instruction-cache or first-call cost, or assign a fraction of the separately observed complete-call slowdown to any one change.

On Darwin arm64 with Xcode tools, extract `capture.tar.gz` and run `python3 reduce.py` in its directory to rederive the counts and compare both process captures, both linked workers and both frozen Objects. `manifest.json` pins every archived file. The same execution harness, linker inputs and capture tool are in the archive.
