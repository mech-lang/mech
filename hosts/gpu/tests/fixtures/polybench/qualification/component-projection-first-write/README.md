# Initialize private projection banks through their first writes

The compiled phase reads the first residual from the original matrix and writes the computed cells to its private destination. The first-column copy preserves its original bits. The complete traversal overwrites every column of the orthogonal result before publication, so its initial copy disappears. Partial traversals use complete copies. Failure discards the staged results and resumes the original checked computation.

On the normal full traversal the original and decoded actors copy 7,360 bytes, down from 16,800 bytes. The remaining traffic consists of the full seed of the other result and the preserved first column. Both compiler arms make one grouped reservation holding three result owners and 16,800 bytes of charged payload.

| Boundary | Previous Mech/C | Selected Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 1.421× | 1.251× | +13.53% | +9.19% to +18.38% |
| Compiled entry | 1.317× | 1.242× | +6.08% | +0.54% to +11.57% |

The pooled comparison uses the same executable identities and fresh strict C controls in two independent 24-block confirmations. All 30 source and decoded programs qualified. Only Gram–Schmidt's executables changed. The 320 targeted calls across both compilers cover full and partial traversals, exceptional replay, overlapping borrowed inputs, bad shape rejection, and allocation denial. A renamed 7×6 program selects the proof. A variant that changes the selected column store keeps full initialization.

The earlier cache diagnostic used the production executables and bypassed their pre-clock sweep on both sides. The complete-call ratio moved from 1.534× to 1.168× C and the entry ratio moved from 1.482× to 1.079× C. A separately linked diagnostic used the unchanged projection bytes and recorded its phase boundaries. In that complete-call diagnostic, private allocation and copies accounted for approximately 0.49× strict C, and the projection itself accounted for 0.88×. The relink changed function addresses and the markers changed execution. These slices guided the storage change. The paired compiler results above use the ordinary workers with the sweep and the established timing boundaries.

Compiler commit `a1b758e4c5680d5d1ed3053a81ec5dc5863b4a34`. The replay, physical-work and matched comparison evidence is recorded here.

[First comparison](first/README.md) · [Independent confirmation](recheck/README.md)
