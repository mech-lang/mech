# Bias fusion with one forward cursor

Apply each bias at the final result store while retaining the current ordered tile geometry. Both forward result and bias advance one F64 per row. Derive the bias address from the result cursor and a fixed byte displacement to remove the extra loop-carried cursor. The first candidate removed 80 result loads and 80 stores in MVT but introduced 40 stack reloads and 40 spills of its bias cursor. Confirm the change against the existing register-seeded compiler with fresh paired measurements.
