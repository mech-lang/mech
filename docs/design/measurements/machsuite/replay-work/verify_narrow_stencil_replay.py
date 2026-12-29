"""Repeat the exact native recovery comparison, including both sum guard extrema."""
from pathlib import Path
import sys

import verify_widening_replay as probe
from verify_paired_widened_window_stores import verify

anchor = "-32769,-32768,-30000,-15447,-15446,-1,0,15446,15447,30000,32767,"
assert probe.PROBE.count(anchor) == 1
probe.PROBE = probe.PROBE.replace(
    anchor,
    "-32769,-32768,-30000,-15447,-15446,-5462,-5461,-1,0,5461,5462,15446,15447,30000,32767,",
)
verify(*(Path(arg).resolve() for arg in sys.argv[1:]))
