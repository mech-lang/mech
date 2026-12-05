# gramschmidt complete-call comparison

Guard the original four-column private projection tile once at entry. Its repeating edge tests the next position and branches directly to the next tile, removing a branch from continuing iterations without changing the matrix accesses or the order of the floating-point operations.

gramschmidt complete calls moved from 0.986× to 0.980× C (+0.63%, 95% matched interval -1.64% to +3.44%, 95% Mech/C interval 0.963× to 0.997×). Compiled entry moved from 0.938× to 0.943× C (-0.48%, 95% matched interval -2.71% to +1.43%, 95% Mech/C interval 0.930× to 0.958×).
