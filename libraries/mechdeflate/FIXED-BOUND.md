# A lower bound on fixed-code price

For short blocks the encoder previously ran an entire backward dynamic program just to price the fixed-code alternative. A strict lower-bound comparison can prove that the literal-only dynamic code already beats every such path. Exclude the common three-bit block prefix. Equality continues through the original fixed pass.

## Match evidence

Each byte position has one cache header. The rest of the used cache records are candidates. A sample of a match of length 3 or 4 identifies at least one corresponding candidate whose maximum length is exactly that value. The sample and its position are consumed once. The collector samples the last entry of the position before appending its header. Merge moves fresh counts to the total and clears the moved counters. A rewind keeps the previous checkpoint for the block being priced and carries the later records together with their fresh counts. These are the same count and boundary invariants used by the [stored-block proof](STORED-BOUND.md).

A fixed literal costs at least eight bits. The end marker costs seven. A match needs at least seven bits for the length and five for the distance. Therefore, starting with a lower bound of 8n + 7, a match of length at most m can save at most 8m − 12 bits of that bound. Charge 12 per sampled three, 20 per sampled four and 2,052 per remaining record (maximum length 258). This charges for every candidate, including alternatives and overlaps which cannot all be chosen together. Skipped samples only make the bound more conservative. Saturate at zero and decline inconsistent accounting. The maximum cache occupancy times 2,052 is well within u64. On the existing short-block path the all-literal fixed parse also fits the packed cost field.

## Stage transition

Keep the original eligibility condition. A zero bound defers the literal tree as before and forces pricing. Otherwise build the dynamic literal tree and compare its actual price to the lower bound. When it could tie or exceed the bound, run the original pricing pass. When it is strictly cheaper, fixed cannot improve on either the literal tree or a cheaper dynamic path. Initialize the same parse model from the same frequencies and prior costs, retaining the ordinary writer and all output checks.

The checked compiler proves two implications. A deferred tree forces a pricing visit before it can be reused, and both routes into pricing require the original bounded gate. Under the form (g and a) or (g and b), the first whole arm implies the visit and the visit implies g. A missing shared gate or a different deferral condition fails the proof.

Run `python3 -B tests/check_fixed_bound.py` in the library directory. It checks the stored fixed table and compares the inequality with independent shortest paths on small exhaustive, sparse, overlapping and randomized caches. Those checks supplement the actual compiled stream comparisons.
