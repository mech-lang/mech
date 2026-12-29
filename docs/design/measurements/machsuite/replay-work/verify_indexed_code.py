from pathlib import Path
import sys
previous,current,old_profiles=sys.argv[1:]
prelude=Path('attribute_md_knn.py').read_text().split('previous =')[0]
methods=Path('attribute_md_knn.py').read_text().split('results = {}\n',1)[1].split('\nfor size in (')[0]
exec(prelude)
methods=methods.replace('stem==previous','False').replace("folder=Path(current+'-census',size)","folder=Path(current+'-knn-check',size)").replace("prof=Path(stem+'-knn-profile',size)","prof=Path((old_profiles if stem==previous else stem)+'-knn-profile',size)")
methods=methods.replace("        compare(decode(raw))","""        compare(decode(raw))
        actor=plan['actors'][lane]['md/'+size]['A' if stem==previous else 'B']
        assert digest(Path(actor['path'])/'entry.o')==receipt['object_sha256']
        timed_raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(Path(actor['path'])/actor['binary'])],text=True)
        (folder/(stem+'-'+lane+'.asm')).write_text(timed_raw)
        linked=decode(timed_raw)
        compare(linked)
        info[lane+'_address']=hex(loop(linked)[0])""")
exec(methods)
plan=read(Path(current+'-matched/plan.json'))
results={}
for size in ('small','stock','large'):
    a=object_loop(previous,size)
    b=object_loop(current,size)
    c=census(decode(Path(old_profiles+'-knn-profile',size,'frozen-c.asm').read_text()))
    assert all(a['ops'][op]==b['ops'][op] for op in ('fadd','fsub','fmul','fdiv'))
    n=len(read(Path('cases/md',size,'typed-inputs.json'))['neighbors']['values'])
    rows=len(read(Path('cases/md',size,'typed-inputs.json'))['xs']['values'])
    results[size]=dict(before=a,after=b,clang=c,terms=n,rows=rows,
        saved_inner_stack_loads=n*(a['stack_references']-b['stack_references']),
        saved_continuing_instructions=n*(a['continuing_instructions']-b['continuing_instructions']))
    print(size,n,rows,[(d['continuing_instructions'],d['stack_references'],d['floating_loads']) for d in (a,b,c)],a['entry_address'],b['entry_address'])
write(Path(current+'-knn-check/results.json'),results)
