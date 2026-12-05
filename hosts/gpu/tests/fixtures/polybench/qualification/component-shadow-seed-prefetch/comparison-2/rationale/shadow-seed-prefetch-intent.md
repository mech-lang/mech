# Start proved private seed transfers earlier

The paired cache diagnostic identified constant-shape result allocation and inherited seed copies as sensitive to the pre-call sweep. Issue bounded AArch64 read hints for distinct row starts of the inherited source regions before the result group reservation. After reservation, issue write hints for the corresponding private rows. The signals can overlap independent cache misses with allocation and early copies inside the existing timed call.

Prefer row spacing large enough to reach distinct 128-byte regions. Cap each prefix at eight hints and cover only fixed F64 banks with proved complete-column seeding. Keep the checked admission, copy schedule, arithmetic, and publication. The exact disassembly and reached counters should show the new hints and identical numerical code. Measure the existing whole and compiled-entry boundaries against the published Mech workers and fresh strict C.
