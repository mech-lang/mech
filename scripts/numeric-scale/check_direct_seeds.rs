// Replace main in a diagnostic copy of the public compact host.
// The test links the exact emitted object and uses its generated input layout.
fn main() {
    let text = std::fs::read_to_string(std::env::var_os("COMPACT_INPUT").unwrap()).unwrap();
    let arrays = read_inputs(&text).unwrap();
    let saved = arrays.clone();
    let packet = bind_words(&arrays);
    let mut owners = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut owners);
    let mut results = [u64::MAX; OUTPUT_WORDS];
    let status = unsafe {
        active_entry((&mut heap as *mut Heap<'_>).cast(), packet.as_ptr(), results.as_mut_ptr())
    };
    assert_eq!(status.status, 0);
    let mut expected = Vec::new();
    for (&(_, at), &(rows, cols)) in OUTPUTS.iter().zip(RESULT_SHAPES) {
        let n = rows * cols;
        assert_eq!(results[at + 1], n as u64);
        assert!(results[at + 2] >= n as u64);
        assert_eq!(results[at + 3..at + 5], [rows as u64, cols as u64]);
        // The successful ordinary entry owns these result views through heap.
        let values = unsafe { std::slice::from_raw_parts(results[at] as *const u64, n) };
        expected.extend_from_slice(values);
    }
    assert_eq!(expected.len(), RESULT_CELLS);
    let canary = 0xcafe_babe_f00d_dead;
    let count = RESULT_CELLS as u64;
    let mut result = vec![canary; RESULT_CELLS + 2];
    let dst = result[1..].as_mut_ptr();
    let status = unsafe { mech_compact_f64_group_into_v1(packet.as_ptr(), dst, count) };
    assert_eq!((status.status, status.origin), (0, 0));
    assert_eq!(&result[1..=RESULT_CELLS], expected.as_slice());
    assert_eq!((result[0], result[RESULT_CELLS + 1]), (canary, canary));
    result.fill(canary);
    let refuse = |input: *const u64, data: *mut u64, n| {
        let status = unsafe { mech_compact_f64_group_into_v1(input, data, n) };
        assert_eq!((status.status, status.origin), (compact_runtime::INVALID, 0));
    };
    refuse(packet.as_ptr(), dst, count - 1);
    refuse(packet.as_ptr(), dst, count + 1);
    refuse(packet.as_ptr(), std::ptr::null_mut(), count);
    refuse(packet.as_ptr(), dst.cast::<u8>().wrapping_add(1).cast(), count);
    let mut shared = vec![canary; INPUT_WORDS + RESULT_CELLS];
    shared[..INPUT_WORDS].copy_from_slice(&packet);
    let base = shared.as_mut_ptr();
    refuse(base, base.wrapping_add(INPUT_WORDS - 1), count);
    assert_eq!(&shared[..INPUT_WORDS], &packet);
    assert!(shared[INPUT_WORDS..].iter().all(|&x| x == canary));
    let mut loans = 0;
    for &(_, kind, at, _, _) in INPUTS {
        if !matches!(kind, Kind::Matrix) { continue; }
        loans += 1;
        for (field, invalid) in [(2, 0), (2, u64::MAX), (3, 0), (5, 1)] {
            let mut changed = packet;
            changed[at + field] = invalid;
            refuse(changed.as_ptr(), dst, count);
        }
        // Test the last input cell aliasing the first output cell. Use
        // a fully backed span for the destination even on a rejected call.
        let n = packet[at + 1] as usize;
        let mut loan = vec![canary; n + RESULT_CELLS];
        let mut changed = packet;
        let ptr = loan.as_mut_ptr();
        changed[at] = ptr as u64;
        refuse(changed.as_ptr(), ptr.wrapping_add(n - 1), count);
        assert!(loan.iter().all(|&x| x == canary));
    }
    assert!(result.iter().all(|&x| x == canary));
    assert_eq!(arrays, saved);
    println!("verified {count} result cells and {} refusals", 5 + loans * 5);
}
