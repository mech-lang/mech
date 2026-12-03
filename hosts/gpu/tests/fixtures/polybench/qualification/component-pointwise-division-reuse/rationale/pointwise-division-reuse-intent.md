# Reuse private storage at the last matrix division

A locally produced F64 matrix can supply its own destination when the last payload use is an exact-shape division, each original cell is read before its store, and the divisor storage is disjoint. Bounded callers use the source allocations and preserve denial origins. The result transfers the existing owner when reused. The Correlation case has 896 normalized cells, so the proof can remove one 7,168-byte allocation and one deallocation while leaving the original ordered square reduction and division arithmetic in place.
