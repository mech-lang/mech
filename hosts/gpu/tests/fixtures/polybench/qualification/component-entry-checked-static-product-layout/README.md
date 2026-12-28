# Checked static geometry for ordered two-row products

The compiler proves the exact ordered product geometry before emitting the two-row loop. The compact entry still checks the actual borrowed lengths and dimensions before using that loop. A mismatch jumps to the generic compact computation. The reached compiled entry shrinks from 14,092 to 2,064 code bytes and from 8,384 to 448 stack bytes. The private intermediate uses 288 bytes for two rows.

Retain the checked fixed product geometry and smaller scratch slot. 2mm compiled entry moved from 1.107× to 1.018× C (+8.67%, 95% interval +4.34% to +12.85%). Complete calls moved from 0.880× to 0.811× C (+8.44%, 95% interval +4.57% to +11.70%).

The pooled compiled-entry absolute interval is 0.981× to 1.061× C.

All thirty original and decoded programs pass live-out qualification. The 29 unaffected cases retain byte-identical Objects and timing workers. Two different supplied shape configurations exercise the specialized code and dynamic geometry fallback under system, bounded, and denied allocation. Exceptional F64 words, signed zero, failure origins, and input preservation match the preceding compiler in the edge comparisons.
