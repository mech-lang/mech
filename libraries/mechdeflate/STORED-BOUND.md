# Proving a stored block wins

The certificate applies to one byte-aligned, terminal DEFLATE block fitting a 16-bit stored length. The block choice already prefers stored on a tie. The goal is to prove that paying 8n + 40 bits dominates all parses available from the encoder's match cache. On success the planner uses the existing terminal literal path. It still builds genuine literal codewords and prices both representations, then the normal writer chooses stored. Only the match optimization passes are skipped. When the certificate fails the original solver prices all the alternatives.

## Match evidence

Each position contributes one cache header. Each sampled best match of length three accounts for at least one extra record at that position. If the number of extra records equals the number of these observations, every observed match is the only record at its position, and there is no record elsewhere. The planner can therefore use at most m matches, each of length three. A skipped sample with an additional record fails this test. Restrict this reasoning to the entire input so the cache starts empty and no carried counts or previously coded blocks are involved.

## Lower bound

Choose q approximately √2 times the mean byte count. The rational 7/5 is for efficiency. Correctness holds for any q meeting the checks. Require q ≥ 8, q ≥ 8m and 3q/16 ≤ f ≤ 2q for every original byte count f.

Use the Kraft inequality for the literal and length prefix code. Define p(f) as the minimum of fd + q·2^(8−d) over widths d from 1 through 15, with p(0) = 0. The total literal and length cost is at least the sum of p over their frequencies minus 256q. For a byte in the specified range the minimum is at widths 7 to 10. Relative to 8f + q the savings are max(f−q,0) + max(q/2−f,0) + max(q/4−f,0). Call the sum of savings L. The code uses quarter bits.

Removing k copies costs at most k·p(f)/f because p(f)/f is nonincreasing. Using width 10 gives p(f)/f ≤ 10 + q/(4f) ≤ 34/3. Each of the t matches removes three copies, so the loss is at most 34t. The end marker contributes at least 12 to the sum and the length-three symbol at least 12t since q ≥ 8 and q ≥ 8t. Each distance consumes at least one additional bit.

No more than two byte symbols can vanish, since 3t ≤ 3q/8. With the end marker and, for t positive, the length symbol, at least 256 nonzero lengths remain. The dynamic header costs at least 32 bits for the block fields and five or more precode entries. The first four entries alone can describe only zeros and repeats. To describe the nonzero lengths takes at least another 128 bits, since symbol 16 costs at least three bits to repeat at most six lengths. Thus the dynamic price is at least 8n + 160 + 12 − L − 21t. Testing 4L + 84m ≤ 528 proves it cannot beat 8n + 40.

Fixed prices start at 8n + 10 plus one bit on each occurrence of 112 expensive byte values. Even ignoring the cost of all t matches, 10 + 112·3q/16 − 27t ≥ 40. This proves the fixed bound for every available parse as well.

Run `python3 -B tests/check_stored_bound.py` from the library directory to test all frequencies, counts and DEFLATE widths admitted by these bounds with integer arithmetic.


## Rebuilding the existing profile

The added loop moves the following outlined phase numbers by 135. The configuration references the same phases under their new names. The two materializations of the diagnostic source index 3255 become 3390. The block weights and layout order are unchanged. The validator still compares the complete lowered instruction stream with the saved profile.
