from pathlib import Path
import subprocess

vendor = Path('vendor/cranelift-codegen/src/isa/aarch64')
for file, anchors in (
    ('inst/emit.rs', ('let vector = match size {',)),
    ('inst/mod.rs', ('&Inst::FpuMulElem',)),
):
    path = vendor / file
    old = subprocess.check_output(['git','show','HEAD:'+str(path)],text=True)
    text = path.read_text()
    if file.endswith('emit.rs'):
        for inst in ('&Inst::FpuMulElem', '&Inst::VecFmulElem'):
            old_start = old.index('            '+inst, old.index('            &Inst::VecFmlaElem'))
            new_start = text.index('            '+inst, text.index('            &Inst::VecFmlaElem'))
            length = len(old.split('\n            &Inst::',1)[0])
            old_end = old.index('\n            &Inst::', old_start)
            new_end = text.index('\n            &Inst::', new_start)
            text = text[:new_start]+old[old_start:old_end]+text[new_end:]
    else:
        old_start = old.index('            &Inst::FpuMulElem', old.index('            &Inst::VecFmlaElem'))
        new_start = text.index('            &Inst::FpuMulElem', text.index('            &Inst::VecFmlaElem'))
        old_end = old.index('\n            &Inst::', old_start)
        new_end = text.index('\n            &Inst::', new_start)
        text = text[:new_start]+old[old_start:old_end]+text[new_end:]
    path.write_text(text)

f = vendor / 'inst/emit_tests.rs'
s = f.read_text()
loc = s.index('    insns.push((\n        Inst::VecRRRLongMod')
cases = [
    ('VecSmullElem', 0, 1, 2, 3, False, '20A0720F', 'smull v0.4s, v1.4h, v2.h[3]'),
    ('VecSmullElem', 7, 31, 15, 7, True, 'E7AB7F4F', 'smull2 v7.4s, v31.8h, v15.h[7]'),
    ('VecSmlalElem', 9, 2, 4, 0, False, '4920440F', 'smlal v9.4s, v9.4s, v2.4h, v4.h[0]'),
    ('VecSmlalElem', 23, 17, 11, 5, True, '372A5B4F', 'smlal2 v23.4s, v23.4s, v17.8h, v11.h[5]'),
]
new = []
for name,rd,rn,rm,lane,high,word,asm in cases:
    new += ['    insns.push((', f'        Inst::{name} {{', f'            rd: writable_vreg({rd}),']
    if name == 'VecSmlalElem':
        new += [f'            ri: vreg({rd}),']
    new += [f'            rn: vreg({rn}),', f'            rm: vreg({rm}),', f'            idx: {lane},',
            f'            high_half: {str(high).lower()},', '        },', f'        "{word}",', f'        "{asm}",',
            '    ));', '', '']
f.write_text(s[:loc]+'\n'.join(new)+s[loc:])

f = vendor / 'integer_mla_tests.rs'
s = f.read_text()
s=s.replace('use crate::settings;', 'use crate::settings::{self, Configurable};')
s=s.replace('''fn encodings(function: Function) -> Vec<u32> {
    let isa''','''fn encodings(function: Function) -> Vec<u32> {
    words(function, settings::builder())
        .into_iter()
        .map(|word| word & 0xffe0_fc00)
        .collect()
}

fn words(function: Function, settings: settings::Builder) -> Vec<u32> {
    let isa''')
s=s.replace('.finish(settings::Flags::new(settings::builder()))', '.finish(settings::Flags::new(settings))')
s=s.replace('''        .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
        .map(|word| word & 0xffe0_fc00)''','''        .map(|word| u32::from_le_bytes(word.try_into().unwrap()))''')
s+=r'''
#[test]
fn indexed_signed_widening_uses_the_proved_lane_and_supported_allocator() {
    for high in [false, true] {
        for lane in 0..8 {
            for (swap, shared) in [(false, false), (true, false), (false, true)] {
                let mut signature = Signature::new(CallConv::AppleAarch64);
                signature.params.push(AbiParam::new(types::I64));
                let mut function =
                    Function::with_name_signature(UserFuncName::user(0, 0), signature);
                let entry = function.dfg.make_block();
                function.layout.append_block(entry);
                let ptr = function.dfg.append_block_param(entry, types::I64);
                let mut builder = FuncCursor::new(&mut function).at_bottom(entry);
                let flags = MemFlags::new();
                let data = builder.ins().load(types::I16X8, flags, ptr, 0);
                let coefficients = builder.ins().load(types::I16X8, flags, ptr, 16);
                let seed = builder.ins().load(types::I32X4, flags, ptr, 32);
                let scalar = builder.ins().extractlane(coefficients, lane);
                let repeated = builder.ins().splat(types::I16X8, scalar);
                let [data, repeated] = [data, repeated].map(|value| {
                    if high { builder.ins().swiden_high(value) }
                    else { builder.ins().swiden_low(value) }
                });
                let product = if swap { builder.ins().imul(repeated, data) }
                    else { builder.ins().imul(data, repeated) };
                let sum = builder.ins().iadd(seed, product);
                builder.ins().store(flags, sum, ptr, 48);
                if shared {
                    builder.ins().store(flags, product, ptr, 64);
                }
                builder.ins().return_(&[]);
                let mask = !(0x4000_0000 | 0x003f_0000 | 0x0000_0bff);
                let indexed = |word: &u32| {
                    matches!(word & mask, 0x0f40_2000 | 0x0f40_a000)
                };
                let native = words(function.clone(), settings::builder());
                let [operation] = native.into_iter().filter(indexed).collect::<Vec<_>>()[..] else {
                    panic!("expected one indexed instruction for lane {lane} high {high} shared {shared}");
                };
                let op = if shared { 0x0f40_a000 } else { 0x0f40_2000 };
                assert_eq!(operation & mask, op);
                assert_eq!((operation >> 30) & 1, u32::from(high));
                assert_eq!(((operation >> 20) & 3) | ((operation >> 9) & 4), u32::from(lane));

                let mut single_pass = settings::builder();
                single_pass.set("regalloc_algorithm", "single_pass").unwrap();
                assert!(!words(function, single_pass).iter().any(indexed));
            }
        }
    }
}
'''
f.write_text(s)
