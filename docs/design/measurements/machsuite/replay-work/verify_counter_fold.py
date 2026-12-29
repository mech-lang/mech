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
    if kind == 'unsigned':
        source = source.replace('items<[i64]', 'items<[u64]').replace('value<i64>', 'value<u64>')
        source = source.replace('  word<u64> := (value < 0i64? | true => value + 64i64 | false => value)\n', '')
        source = source.replace('shift-right-wrap(word,', 'shift-right-wrap(value,')
        code = code.replace('            let word = if value < 0 { value + 64 } else { value };\n', '')
        code = code.replace('let word = u64::try_from(word).ok()?;', 'let word = value as u64;')
    if shifted:
        source = source.replace('next-bins[slot] =', 'next-bins[slot + 1u64] =')
    return source, code.replace("OTHER_BUCKET", str(shifted).lower())


def probe(driver, form, kind, shifted, folder, candidate):
    folder.mkdir(parents=True)
    source, code = fixture(kind, shifted)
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
    if not shifted and (kind == 'scatter' or candidate):
        assert len(tested) == 1 and tested[0]['last_bucket'] == 13 and tested[0]['rows_per_group'] == 3, (kind, tested)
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
    assert len(outcomes)==(1080 if kind=='scatter' else 1260)
    write(folder/'outcomes.json',outcomes)
    return outcomes, digest(folder/'entry.o')


def examine(args, job):
    kind,shifted,form = job
    label = kind + ('-mismatched' if shifted else '') + '/' + form
    a, old = probe(args.before.resolve(),form,kind,shifted,args.out/label/'before',False)
    b, new = probe(args.candidate.resolve(),form,kind,shifted,args.out/label/'after',True)
    if a != b:
        raise AssertionError((label, next((n,x,y) for n,(x,y) in enumerate(zip(a,b)) if x!=y)))
    print(label, len(a), 'identical outcomes, same object:', old == new, flush=True)
    return label, dict(comparisons=len(a),before=old,after=new)


if __name__ == '__main__':
    cli = ArgumentParser(description=__doc__)
    for arg in ('before','candidate','out'):
        cli.add_argument(arg, type=Path)
    args = cli.parse_args()
    jobs = [(kind, shifted, form) for kind in ('histogram','unsigned','scatter')
            for shifted in (False, True) for form in ('original','decoded')]
    with ThreadPoolExecutor(max_workers=3) as pool:
        outcomes = dict(pool.map(lambda job: examine(args,job),jobs))
    write(args.out/'results.json',outcomes)
