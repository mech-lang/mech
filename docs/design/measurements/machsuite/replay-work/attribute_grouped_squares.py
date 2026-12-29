"""Audit the ordered single-stream groups in the original and decoded Backprop objects."""
from pathlib import Path
import re
from hashlib import sha256
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, run, write

root = Path("grouped-squares-code")
root.mkdir(exist_ok=True)


def decode(obj, symbol, stem):
    asm = run([OBJDUMP, "-d", "--disassemble-symbols=_" + symbol, str(obj.resolve())], root, stem)
    (root/(stem + ".asm")).write_text(asm)
    words = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)[ \t]*(.*)$",asm)
    assert words
    assert len(words) == len(re.findall(r"(?m)^[ \t]*[0-9a-f]+:",asm))
    body = [(int(pc,16),op,operands) for pc,_,op,operands in words]
    return sha256(bytes.fromhex("".join(word for _,word,_,_ in words))).hexdigest(),body


def scan(asm):
    for pc,op,args in asm:
        if op == "b":
            to = int(args.split()[0],16)
            if to < pc:
                return [(code,fields) for pos,code,fields in asm if to<=pos<=pc]
    raise AssertionError("missing backedge")


def one(size):
    measured = []
    for label in ("fold-coverage","grouped-squares"):
        folder = Path(label+'-qualified','backprop',size)
        original=folder/'original/entry.o'
        assert digest(original)==digest(folder/'decoded/entry.o')
        meta=read(original.with_name('entry.metadata.json'))
        assert meta['object_sha256']==digest(original)
        assert len(meta['ordered_square_folds'])==6 and not meta.get('ordered_float_range_folds')
        code,entry=decode(original,meta['symbol'],label+'-'+size+'-entry')
        kernel,asm=decode(original,'mech_compact_ordered_square_fold',label+'-'+size+'-fold')
        loop=scan(asm)
        ops=[op for op,_ in loop]
        lanes=1 if label=='fold-coverage' else 4
        assert ops.count('ldr')==ops.count('fmul.2d')==lanes and ops.count('fadd')==lanes*2
        assert all('[sp' not in args and op not in ('fmla','fmadd','faddp') for op,args in loop)
        measured.append(dict(object_sha256=digest(original), root_code_sha256=code,root_bytes=meta['code_bytes'],
                             frame_bytes=meta['stack_bytes'],kernel_sha256=kernel,helper_bytes=len(asm)*4,
                             body_instructions=len(loop),packed_multiplies=lanes,ordered_additions=2*lanes))
    src=Path('cases/backprop',size,'main.mec').read_text()
    counts=[int(x) for x in re.findall(r'\| i <= (\d+)u64 ->',src)]
    assert counts==[832,4096,192,64,3]
    expanded=counts[:-1]+counts[-2:]
    assert len(re.findall(r':= #Norm64x1\(',src))==2
    steps=int(re.search(r'\| step > (\d+)u64',src).group(1))
    old=sum(n//2 for n in expanded)
    new=sum(n//8+n%8//2 for n in expanded)
    return dict(worker=measured, same_root=measured[0]['root_code_sha256']==measured[1]['root_code_sha256'],
                examples=steps,ordered_terms=steps*sum(expanded),fold_lengths=expanded,
                iterations_per_example=[old,new],removed_loop_iterations=(old-new)*steps)


results={size:one(size) for size in ('small','stock','large')}
write(Path('grouped-squares-work.json'), results)
for key,row in results.items():
    print(key,row['same_root'],row['iterations_per_example'],row['removed_loop_iterations'],
          [(worker['helper_bytes'],worker['body_instructions']) for worker in row['worker']])
