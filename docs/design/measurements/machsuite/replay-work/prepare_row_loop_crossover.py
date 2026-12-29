from pathlib import Path
s=Path('diagnose_paired_stencil_leaves.py').read_text()
s=s.replace('from audit_deinterleaved_halfword_packs import disassemble, live_words',"""from audit_deinterleaved_halfword_packs import live_words
from verify_window_masks import disassemble,literals,machine_words""")
s=s.replace('assert flags in ([], ["--word-fallback"])','assert not flags')
s=s.replace('        assert tuple(words)', '''        assert literals(asm)==fact['mask_words'][role]
        stop=max(int(k)+16 for k in literals(asm))
        words={p:v for p,v in machine_words(asm)[1].items() if p<stop}
        assert tuple(words)''')
s=s.replace('pc, words = live_words(asm)','pc, words = machine_words(asm)').replace('assert list(words.values()) == images[fact["image"]]["words"]','assert list(words.values())[:len(images[fact["image"]]["words"])] == images[fact["image"]]["words"]')
compile(s,'row_loop_crossover','exec')
Path('row_loop_crossover.py').write_text(s)
