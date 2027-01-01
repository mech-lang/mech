# Ordered product loop experiments

The accepted compact compiler remains at source commit `c240863ce6a85dbef3d0e170a98875ea28d3ca5c`. Each experiment used two fresh matched campaigns against that compiler and strict C on the affected optimization programs. Holdout observations totaled zero.

| Experiment | Measured outcome |
|---|---|
| [Four-column dense product tile](compact-product-column-tiles/README.md) | 2mm complete call went from 1.292× to 1.664× C. The paired compiled-entry estimate went from 2.060× to 2.120×. |
| [Sixteen-column shared matrix-vector tile](shared-matvec-wide-columns/README.md) | BiCG complete call went from 1.097× to 1.400× C. The wider loop reached vector spills. |
| [Separate row address induction](shared-matvec-row-addresses/README.md) | BiCG complete call went from 1.044× to 1.067× C. The counted loop executed 252 fewer integer additions. |

Each experiment includes the precise source patch, actor hashes, process logs and an independent verifier for both campaigns. The [accepted 30-program timings](../complete-and-inner-private-projection/README.md) remain the latest full run.
