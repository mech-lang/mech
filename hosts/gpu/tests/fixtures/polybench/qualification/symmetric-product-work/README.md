# Ordered dot addresses in symmetric products

The compact compiler recognizes a product of a matrix’s transpose and the same source matrix. The proven symmetric kernel carries the common row stride in its ordered dot loops. Each term still rounds its multiplication and adds to the same accumulator in source order.

Correlation and Covariance use this path. The comparison includes executed probe opcodes, counts of integer address multiplications inside the dot loop, and complete output words from both original and decoded Objects. The optimization-side executable census also confirms that every rectangular-product program retains its previous executable bytes.

Run `python3 verify.py` to reconstruct the physical counts and validate the output and actor identities from the archive. Fresh complete-call and compiled-entry timings are recorded in the separate component comparison.
