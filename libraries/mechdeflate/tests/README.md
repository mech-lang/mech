# Checked library tests on Apple silicon

Build the release compiler as described in [CONSUMER.md](../CONSUMER.md). From the repository root run the following commands with Python 3.9 or newer and the Apple C toolchain.

```sh
python3 -B libraries/mechdeflate/tests/check_default_config.py target/release/mech
python3 -B libraries/mechdeflate/tests/check_alternate_history.py target/release/mech
```

Both tests build a compact library in a temporary directory and compile a separate C consumer. They keep the production compile limits.

The default test uses the schema alone for both entries. The public consumer checks prefixes, decoding, result ownership and calls on both sides of the resource limits. A numeric phase that appends needs a proof of the number of writes and an entry check for enough capacity. Insufficient capacity leaves the original checked Mech path responsible for growth.

The alternate test generates a separate Mech program. It uses a 130-byte maximum match, a 16 KiB window, an 8 KiB tile and a 286-symbol literal/length alphabet. It packs the token length in eight bits and starts the position at bit 24. It also changes the sample limit, fallback minimum, lazy scoring coefficient and margin. The program has a stored arm and a sliding parser, with independent returns. It requires neither the production dispatch tree nor any generated phase names.

The serial and threaded entries use identical Mech source. The test checks the prepared-match imports in the object files, counts thread starts, compares the streams byte for byte, inflates them with zlib and independently decodes their match lengths and distances. It checks the two input sizes immediately below and at worker startup. Long repeated random motifs exercise multiple epochs, including a repeat beyond the window.

To check function-name independence, build a tuned two-level control library using the same compiler, then pass its directory as the second argument.

```sh
python3 -B libraries/mechdeflate/tests/check_function_names.py target/release/mech "$CONTROL"
```
