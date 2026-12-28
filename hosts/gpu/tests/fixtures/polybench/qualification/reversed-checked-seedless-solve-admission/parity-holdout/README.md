# Parity holdout after the solver change

The compiler was frozen at 1a23db998d0afdf63ed5442fc6c99bbf4bf887f7 on PR #1001 before holdout timing.
Three predeclared sweeps retime the December 5 parity compiler, the selected compiler and strict C.
Each program and boundary uses 24 matched triples per sweep. Selection used the optimization set.
[Freeze receipt](freeze.json) · [Pooled measurements](pooled.json)

| Boundary | December 5 compiler / C | Selected compiler / C | Matched speedup | Previous wins | Selected wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.8424× | 0.8411× | +0.15% | 14/15 | 13/15 |
| Compiled entry | 0.8660× | 0.8697× | -0.42% | 14/15 | 13/15 |

| Program | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| doitgen | 1.1188× | 0.7402× |
| seidel-2d | 1.0002× | 0.9876× |
| durbin | 0.9998× | 0.9413× |
| mvt | 0.9942× | 0.7317× |
| gramschmidt | 0.9620× | 0.9918× |
| deriche | 0.9349× | 0.9320× |
| cholesky | 0.9343× | 0.8607× |
| nussinov | 0.8678× | 0.8501× |
| correlation | 0.8611× | 0.9766× |
| 2mm | 0.8339× | 1.0170× |
| 3mm | 0.7561× | 0.9919× |
| atax | 0.6887× | 0.9053× |
| covariance | 0.6815× | 1.0199× |
| gemm | 0.6657× | 0.6345× |
| bicg | 0.5420× | 0.6265× |

Run `python3 verify.py holdout` from the parent directory to recompute the scores.

### Cases above parity

| Boundary | Program | Previous Mech/C | Current Mech/C | Matched speedup | Timing workers |
| --- | --- | ---: | ---: | ---: | --- |
| Complete call | doitgen | 1.0762× | 1.1188× | -3.80% | Byte-identical |
| Complete call | seidel-2d | 0.9963× | 1.0002× | -0.39% | Byte-identical |
| Compiled entry | covariance | 0.9180× | 1.0199× | -9.99% | Different |
| Compiled entry | 2mm | 1.0419× | 1.0170× | +2.45% | Byte-identical |

The verifier recomputes individual holdout ratios from the frozen observations and checks them against the recorded aggregates.
