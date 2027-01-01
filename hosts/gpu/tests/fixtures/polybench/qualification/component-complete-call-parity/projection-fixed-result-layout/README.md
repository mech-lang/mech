# gramschmidt complete-call comparison

The compiler lays out all three final matrices as a fixed, typed payload. The heap-independent entry returns that payload directly using the proved output order and extents. It writes no runtime view descriptors and has no result owner to reserve or release. The complete-call worker acquires the destination after starting the clock. Argument, geometry and overlap checks precede writes, and ordinary compact execution handles refusals.

gramschmidt complete calls moved from 0.996× to 0.939× C (+6.06%, 95% matched interval +3.27% to +7.63%, 95% Mech/C interval 0.921× to 0.956×). Compiled entry moved from 0.940× to 0.941× C (-0.15%, 95% matched interval -2.41% to +2.59%, 95% Mech/C interval 0.927× to 0.961×).
