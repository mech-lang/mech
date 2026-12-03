# Keep the grouped matrix-vector remainder in a separate native function

The first inline trial cut BiCG's executed remainder instructions from 2,016 to 987. It also displaced the full-tile loops and regressed both compiled entries, including MVT, which skips the six-column tail. Use the same ordered remainder arithmetic in a Cranelift leaf that runs only for four to seven remaining columns. The ordinary compact entry retains its full-tile schedule and its existing route for zero to three remaining columns. The leaf uses already validated views and adds no preparation or output ownership boundary.

Compare BiCG and MVT with the exact current compiler and strict C. Check the full-tile loop shape, the reached leaf and any save/restore traffic before interpreting the timing.
