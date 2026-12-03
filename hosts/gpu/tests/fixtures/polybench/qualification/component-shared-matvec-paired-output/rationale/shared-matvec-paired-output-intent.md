# Use one backing for two privately computed matrix-vector results

A compact shared matrix-vector product returns two independent F64 vectors. The previous Object logically requested 640 bytes for BiCG and MVT. Each invocation physically requested a 21,504-byte scratch slab for the second vector as well as a registry and the first vector. Warm-entry sampling attributed roughly 11–13% of samples to work outside the generated entry, predominantly allocation.

The compact compiler already proves that the two outputs are separate visible final fields with no intermediate publication. Allocate one exact backing with two disjoint payloads and independently registered owner descriptors. Keep the original source allocation path for bounded calls or a failed admission. Use the same linked runtime in each primary arm and keep the prior-runtime actor as a diagnostic comparator. Measure complete and prepared calls against the unchanged strict C controls.
