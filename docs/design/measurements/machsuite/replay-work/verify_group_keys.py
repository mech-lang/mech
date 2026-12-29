"""Compare standalone histograms and two-output scatters on the same checked input grid."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write, digest
from verify_stable_scatter_runs import SOURCE, HARNESS
from verify_range_replay import INJECT


def fixture(kind, shifted):
    source = SOURCE
    code = HARNESS
    if kind != 'scatter':
        source = source.replace('        ~next-output := dest\n', '')
        source = source.replace('        next-output[bins[slot] + 1u64] = items[i]\n', '')
        source = source.replace('items, next-output, next-bins', 'items, dest, next-bins')
        code = code.replace('            if position > seed_len { return None; }\n', '')
        code = code.replace('            seed[position as usize - 1] = value as u64;\n', '')
        code = code.replace('        9 => items[0]', '''        10 => { items.fill(0); bins[1] = u64::MAX - 1; }
        11 => { items.fill(0); bins[2] = u64::MAX - 2; }
        12 => { items.fill(0); bins[3] = u64::MAX - 3; }
        9 => items[0]''')
        code = code.replace('(1, 0, 9),', '(1, 0, 9), (1, 0, 10), (1, 0, 11), (1, 0, 12),')
    if kind == 'signed':
        source = source.replace('  word<u64> := (value < 0i64? | true => value + 64i64 | false => value)', '  word<u64> := value')
        code = code.replace('let word = if value < 0 { value + 64 } else { value };', 'let word = value;')
    if kind == 'unsigned':
        source = source.replace('items<[i64]', 'items<[u64]').replace('value<i64>', 'value<u64>')
        source = source.replace('  word<u64> := (value < 0i64? | true => value + 64i64 | false => value)\n', '')
        source = source.replace('shift-right-wrap(word,', 'shift-right-wrap(value,')
        code = code.replace('            let word = if value < 0 { value + 64 } else { value };\n', '')
        code = code.replace('let word = u64::try_from(word).ok()?;', 'let word = value as u64;')
    if shifted:
        source = source.replace('next-bins[slot] =', 'next-bins[slot + 1u64] =')
    return source, code.replace("OTHER_BUCKET", str(shifted).lower())


def probe(driver, form, kind, shifted, folder, width, limit, variant):
    folder.mkdir(parents=True)
    source, code = fixture(kind, shifted)
    source = source.replace("/ 3u64 + 2u64", f"/ {width}u64 + 2u64").replace("i > 9u64",f"i > {limit}u64")
    code = code.replace("(i - 1) / 3 + 1", f"(i - 1) / {width} + 1").replace("for i in start..=9",f"for i in start..={limit}")
    cases = [(1,4,0),(1,68,0),(1,5,0),(1,69,0),(1,63,0),(1,64,0),(1,65,0),(1,4,9),(1,5,9),(1,0,13),(4,63,13),(5,7,0),(3,5,0)]
    extra = ["13 => { items.fill(0); },"]
    for lane in range(width):
        pos = '12' if kind=='scatter' else 'u64::MAX'
        extra += [f"{14+lane} => {{ items.fill(0); bins[1] = {pos} - {lane}; }},",
                  f"{20+lane} => {{ items.fill(0); items[{lane}] = (-65i64) as u64; }},"]
        cases += [(1,0,14+lane),(1,0,20+lane)]
        if lane:
            extra += [f"{30+lane} => {{ items.fill(0); bins[1] = {pos} - {lane-1}; items[{lane}] = (-65i64) as u64; }},"]
            cases += [(1,0,30+lane)]
    code=code.replace('        9 => items[0]', '        '+' '.join(extra)+' 9 => items[0]').replace('(1, 0, 9),', '(1, 0, 9),'+','.join(str(case) for case in cases)+',')
    if variant!='carrier':
        fixed = int(variant)
        source=source.replace("shift-right-wrap(word, shift)", f"shift-right-wrap(word, {fixed}u64)")
        code=code.replace("wrapping_shr(shift as u32)",f"wrapping_shr({fixed}u64 as u32)")
    (folder / 'main.mec').write_text(source)
    inputs = dict(start=dict(u64=1), mode=dict(u64=0), shift=dict(u64=0))
    for label, length, element in (('items',9,'u64' if kind == 'unsigned' else 'i64'),
                                   ('seed',12,'i64'),('bins',14,'u64')):
        inputs[label] = dict(shape=[1, length],element=element,values=[0]*length)
    write(folder/'inputs.json', inputs)
    mode = 'emit-compact' if form == 'original' else 'emit-compact-decoded'
    result = json.loads(run([str(driver), 'main.mec', 'inputs.json', '0', mode + '=entry.o'], folder, 'compile'))
    assert result['status'] == 'ok', result
    metadata = read(folder / 'entry.metadata.json')
    assert metadata['output_words'] == 12
    scatter = metadata.get('stable_scatter_runs', [])
    histogram = metadata.get('indexed_histogram_runs', [])
    tested = scatter if kind == 'scatter' else histogram
    assert not (histogram if kind == 'scatter' else scatter)
    if not shifted:
        assert len(tested) == 1 and tested[0]['last_bucket'] == 11+(limit-1)//width and tested[0]['rows_per_group'] == width, (kind, tested)
    else:
        assert not tested, (kind, tested)
    code = code.replace('SYMBOL', metadata['symbol']).replace('INPUT_WORDS', str(metadata['input_words']))
    for port in metadata['inputs']:
        label = bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode().upper()
        code = code.replace(label, str(port['input_offset']))
    (folder/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    runtime = folder/'compact_runtime/mod.rs'
    implementation = runtime.read_text()
    site = implementation.index('        if stride == 0 || alignment == 0',implementation.index('fn allocate_numeric_scratch<'))
    runtime.write_text(implementation[:site] + INJECT + implementation[site:])
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    outcomes = run(['./probe'], folder, 'execute').splitlines()
    assert len(outcomes)==(1080 if kind=='scatter' else 1260) + 60*len(cases)
    write(folder/'outcomes.json',outcomes)
    return outcomes, digest(folder/'entry.o')


def examine(args, job):
    kind,shifted,form,width,limit,variant = job
    label = f'{variant}-{width}-{limit}/' + kind + ('-mismatched' if shifted else '') + '/' + form
    a, old = probe(args.before.resolve(),form,kind,shifted,args.out/label/'before',width,limit,variant)
    b, new = probe(args.candidate.resolve(),form,kind,shifted,args.out/label/'after',width,limit,variant)
    if a != b:
        raise AssertionError((label, next((n,x,y) for n,(x,y) in enumerate(zip(a,b)) if x!=y)))
    if shifted: assert old==new
    if not shifted and kind!='unsigned' and variant in ('carrier','4','68') and limit%width==0: assert old!=new,(label,old)
    if kind=='unsigned' or variant=='5' or limit%width!=0: assert old==new,(label,old,new)
    print(label, len(a), 'identical outcomes, same object:', old == new, flush=True)
    return label, dict(comparisons=len(a),before=old,after=new)


if __name__ == '__main__':
    cli = ArgumentParser(description=__doc__)
    for arg in ('before','candidate','out'):
        cli.add_argument(arg, type=Path)
    args = cli.parse_args()
    jobs = [(kind, shifted, form, width, limit, variant) for variant in ['carrier','4','5','68'] for width,limit in [(4,8),(3,9),(2,8),(4,9)] for kind in ('histogram','unsigned','scatter')
            for shifted in (False, True) for form in ('original','decoded') if (not shifted or width==4 and limit==8) and (variant=='carrier' or width==4 and limit==8 and kind!='unsigned' and not shifted)]
    jobs += [('signed',False,form,width,limit,'carrier') for width,limit in ((4,8),(3,9),(2,8)) for form in ('original','decoded')]
    with ThreadPoolExecutor(max_workers=3) as pool:
        outcomes = dict(pool.map(lambda job: examine(args,job),jobs))
    write(args.out/'results.json',outcomes)
