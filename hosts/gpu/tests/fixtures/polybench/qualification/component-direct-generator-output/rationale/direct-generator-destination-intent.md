# Initialize a closed generator’s final result bank

The compact compiler proves that the generator writes every cell before publishing its canonical result. The selected Deriche path still generates both images in stack staging, allocates each final bank, and copies 65,536 bytes across the two passes. The shared generator already accepts an output pointer and checks that it is disjoint from its scratch and initialized inputs.

The next candidate sends the generator a fresh private result bank. It publishes ownership only on complete success. A miss releases the unpublished bank, then restarts the ordinary source from its untouched cursor. Allocation denial follows the original replay path, and bounded storage remains on the source allocation schedule. The stack retains the generator frame, scalar captures and recurrence banks.

The pre-timing check will count two output reservations and compare physical copies and stack bytes against the selected compiler. The linked witness will exercise success, late failure, aliasing, retry, and the bounded source allocation order on original and decoded Objects.
