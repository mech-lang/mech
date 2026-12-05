# Exact dense epilogues and fixed reflected packets

An ordinary dense row-product entry now uses short exact-shape checks at scalar and exact-matrix epilogues. The compiler reuses the element count from an admitted operand. The reflected phase keeps validated capacity, owner and shape words in its caller. Durbin passes 7 packet words in place of 15 and reserves 4 output words in place of 11. The phase keeps its source-order arithmetic and checked cold exports.

Retain the exact epilogue admission and fixed reflected packet on their complete-call evidence. 2mm complete call moved from 0.980× to 0.916× C (+6.95%, 95% interval +3.67% to +11.48%). Compiled entry moved from 1.161× to 1.123× C (+3.38%, 95% interval -0.26% to +7.81%). durbin complete call moved from 0.997× to 0.961× C (+3.75%, 95% interval +0.63% to +7.35%). Compiled entry moved from 1.087× to 1.095× C (-0.75%, 95% interval -3.38% to +3.02%).

All thirty programs pass both original and decoded output qualification. The 2mm and Durbin actors match their respective qualifying candidates. All 28 other Objects and both ordinary workers are byte-identical to the published compiler.

The paired confirmations use four independent 24-block schedules and fresh strict C. Entry attribution uses separately linked diagnostic actors and records its own clock perturbation.
