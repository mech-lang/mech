# Divide a proved fixed column directly

Recognize the complete one-based map of a fixed matrix column divided
by one captured F64 scalar. Both banks have already been admitted by
the whole private phase. Keep each lane's original F64 division,
load two rows only when both exist, and test the combined finite
mask before the next source action. The odd row retains its own
division and exact source replay.
