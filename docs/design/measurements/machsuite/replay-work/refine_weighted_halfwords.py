from pathlib import Path
from subprocess import run
p=Path('weighted-halfwords-proof.rs')
s=p.read_text().replace('Cell::Add(a, b) | Cell::Sub(a, b) if taps[a] != 0 && taps[b] != 0','Cell::Add(a, b) if taps[a] != 0 && taps[b] != 0')
p.write_text(s)
p=Path('weighted-halfwords-kernel.rs')
s=p.read_text().replace('let limit = b.ins().iadd(bound, bound);','''let limit = match tighter {
        Some(_) => b.ins().iadd(bound, bound),
        None => b.ins().iconst(types::I64, magnitude * 2),
    };''')
i=s.index('fn signed_scan_checks_both_extrema_and_the_scalar_tail()')
x,s=s[:i],s[i:]
s=s.replace('check_scan(Lane::I32, i32::MAX);','check_scan(Lane::I32, i32::MAX, false);').replace('check_scan(Lane::I16, i16::MAX);','''check_scan(Lane::I16, i16::MAX, false);
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn tighter_input_limits_apply_to_every_packed_group_and_tail() {
    check_scan(Lane::I16, i16::MAX, true);''')
s=s.replace('(lane: Lane, sentinel: T) {','(lane: Lane, sentinel: T, dynamic: bool) {')
s=s.replace('signature.params = vec![AbiParam::new(types::I64); 2];','signature.params = vec![AbiParam::new(types::I64); 3];')
i=s.index('let declined = scan('); j=s.index(');',i)+2
s=s.replace(s[i:j],'''let tighter = dynamic.then(|| b.block_params(entry)[2]);
        let limit = if dynamic { limit.min(max - 1) } else { limit };
        let upper = if dynamic { max - 1 } else { limit };
        let declined = scan(&mut b, data, 1..count as u64 + 1, upper, scratch, lane, tighter);''')
s=s.replace('fn(*const i64, *mut T) -> u8','fn(*const i64, *mut T, i64) -> u8').replace('check(buffer.as_ptr(), packed.as_mut_ptr().add(1))','check(buffer.as_ptr(), packed.as_mut_ptr().add(1), limit)')
assert 'let tighter = dynamic' in s
p.write_text(x+s)
run(['rustfmt','--edition','2024',p,'weighted-halfwords-proof.rs'],check=True)
