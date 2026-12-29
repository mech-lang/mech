from pathlib import Path
s=Path('diagnose_paired_stencil_leaves.py').read_text()
s=s.replace('from audit_deinterleaved_halfword_packs import disassemble, live_words',"""from audit_deinterleaved_halfword_packs import live_words
from verify_window_masks import disassemble,literals,machine_words
from storage_crossover_trace import Local""")
# Only classes and imports. No replay or timing at import.
trace=Path('audit_shared_window_storage.py').read_text().split('def inspect(')[0]
Path('storage_crossover_trace.py').write_text(trace)
s=s.replace('assert flags in ([], ["--word-fallback"])','assert not flags').replace('"-same-buffers"','"-storage-crossover"').replace('sizes = ("small", "stock", "large")','sizes = ("stock", "large")')
s=s.replace('        assert tuple(words)', '''        w,h,z=GEOMETRY[size]
        scratch_offset=8*len(grid)-2*(len(grid)-2*w)
        assert scratch_offset in (98368,230496)
        # A has a fourth argument for the private packed base. Prove on the
        # exact literal bytes and input that it can use B's result tail.
        trace=Local(asm,grid,coefficients)
        if role=='A':trace.registers['x3']=trace.regions['output'][0]+scratch_offset
        dynamic=trace.run()
        assert dynamic['packed_read_bytes']==fact['counts'][role]['packed_read_bytes']
        assert min(trace.read_packed_locations)==scratch_offset
        assert trace.regions['output'][1]==oracle and len(trace.result_writes)==len(grid)
        assert literals(asm)==fact['mask_words'][role]
        stop=max(int(k)+16 for k in literals(asm))
        words={p:v for p,v in machine_words(asm)[1].items() if p<stop}
        assert tuple(words)''')
s=s.replace('ty = "ResultBank" if size == "small"','ty = "ResultBank" if role == "B"')
s=s.replace('for size in range(3) for layout in range(2) for variant in range(2)','for size in range(2) for layout in range(2) for variant in range(3)')
s=s.replace('[[[Leaf; 2]; 2]; 3]', '[[[Leaf; 2]; 2]; 2]').replace('&[u8]); 3]', '&[u8]); 2]')
s=s.replace('cold: bool) -> u128','cold: bool, offset: Option<usize>) -> u128')
s=s.replace('    let start = Instant::now();','''    let dest_ptr = dest.as_mut_ptr();
    let scratch_ptr = if let Some(bytes)=offset {
        assert!(bytes%8==0 && bytes<dest.len()*8);
        unsafe { dest_ptr.add(bytes/8) }
    } else { scratch.as_mut_ptr() };
    let start = Instant::now();''')
s=s.replace('run(dest.as_mut_ptr(), grid.as_ptr(), coeff.as_ptr(), scratch.as_mut_ptr())','run(dest_ptr, grid.as_ptr(), coeff.as_ptr(), scratch_ptr)')
s=s.replace('let roles = [0, variant];','let roles = [0, usize::from(variant == 1)];')
s=s.replace('mode == 1);','mode == 1, (arm==1 && variant==2).then_some([98368,230496][size]));')
s=s.replace('pc, words = live_words(asm)','pc, words = machine_words(asm)').replace('assert list(words.values()) == images[fact["image"]]["words"]','assert list(words.values())[:len(images[fact["image"]]["words"])] == images[fact["image"]]["words"]')
s=s.replace("{'AB' if variant else 'AA'}","{['AA','AB','same-code-new-base'][variant]}")
s=s.replace('    assert (pc % 16384)', '    assert (pc % 16384)')
compile(s,'storage_crossover','exec')
Path('storage_crossover.py').write_text(s)
