# Keep normalized factors packed across a private projection

The fixed-row projection holds one normalized factor for each row. Pack two
of these factors in each SIMD register. Use the factors as individual lanes
during the ordered dot and its residual stores. The checked private dot may
evaluate its multiplication with the scalar factor on the right, and the
terminal residual proof still catches every nonfinite update before
publication. The original source handles exceptional results. Keep each
sum in its existing row order and compare the counted register traffic and
the measured complete and prepared-call ratios.
