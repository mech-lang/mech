# Carry both matrix row bases through the existing paired SIMD loop

The accepted two-row loop emits three extra integer adds to form the second
row's pack addresses. Carry a base pointer for each row and step them by the
same two-row stride. Both rows can use immediate-offset loads. Keep the
eight-column packing, source arithmetic order and zero seed, all tail
operations, output storage and the runtime.

Select on BiCG and MVT with fresh matched whole-call and compiled-entry
measurements. Count reached address instructions and compare exact outputs.
