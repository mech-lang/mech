# Gram–Schmidt timing comparison

| Boundary | Stage | Previous / C | Candidate / C | Speedup | 95% speedup interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Whole | Screen | 5.828× | 4.749× | +22.7% | +13.5% to +45.8% |
| Whole | Confirm | 5.396× | 4.488× | +20.2% | +4.2% to +37.1% |
| Prepared | Screen | 5.064× | 4.929× | +2.7% | -2.7% to +7.1% |
| Prepared | Confirm | 5.295× | 5.160× | +2.6% | -4.8% to +10.8% |

The complete ordinary call measures packet binding, output and temporary allocation, execution, and final cleanup. It restores inputs before matched cache preparation and validates live outputs outside the computation and reclamation timers. The strict C control uses the same input, result and cleanup boundaries. The prepared comparison measures the compact entry with packets ready against the upstream strict C kernel; final reclamation and input restoration are outside the kernel timer.

Each stage contains 24 independently ordered three-actor blocks. Estimates use ratios of medians and 10,000 joint block-bootstrap draws stratified by balanced six-block epochs. Every whole observation retained the exact process output. The prepared runner retained duration and output digests for each timed process, plus full outputs for qualification.

Run `python3 verify.py` to verify the two native actors and strict C control, source and decoded correctness for all 30, all schedules, observations, live output digests where retained, reported point estimates and intervals.
