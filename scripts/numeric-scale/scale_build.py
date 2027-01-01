"""Build public compact applications and strict C controls without embedding data arrays."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import math
from pathlib import Path
import re
import subprocess

from validation import check, digest, h, mini, read, root, sizes, write

DATASETS = ('medium', 'large', 'extralarge')
raw, suite_gen, roles = (sizes[k] for k in ('raw', 'suite_gen', 'roles'))
HERE = Path(__file__).resolve().parent


def canonical(key):
    return key.strip('_').replace('_', '-')


def ports(metadata):
    return [bytes.fromhex(x['name'].removeprefix('mech-source-input-')).decode()
            for x in metadata['inputs']]


def layout(suite, size, case, meta):
    """Take compile-time geometry from the selected upstream header, never the answers."""
    path = (suite / case['upstream_c_path']).with_suffix('.h')
    header = path.read_text().split('ifdef ' + size.upper() + '_DATASET', 1)[1].split('endif', 1)[0]
    extents = {k.lower(): int(v) for k, v in re.findall(r'define\s+(\w+)\s+(\d+)', header)}
    inputs = {k: {'u64': v} for k, v in extents.items()}
    for k, dims in meta['arrays'].items():
        ds = [extents[d] for d in dims]
        inputs[canonical(k)] = {'shape': [math.prod(ds[:-1]), ds[-1]] if len(ds)>1 else [ds[0], 1]}
    inputs.update({k: None for k, v in case['inputs'].items() if not isinstance(v, dict)})
    check(inputs.keys() == case['inputs'].keys(), (path, extents))
    count = sum(math.prod(inputs[canonical(k)]['shape']) for k in meta['outputs'])
    # The layout helper only requires the number of live-out cells.
    return {**case, 'inputs': inputs, 'expected': range(count)}


def export_inputs(case, meta, names):
    lines = ['if (argc == 2 && !strcmp(argv[1], "inputs")) {']
    for k, v in case['inputs'].items():
        if v and 'u64' in v:
            lines.append(f'if ({k} != {v["u64"]}) return 4;')
    for key in names:
        spec = case['inputs'][key]
        if spec and 'shape' in spec:
            array, = (n for n in meta['arrays'] if canonical(n)==key)
            loops, cell = raw.loops((array, meta['arrays'][array]))
            r, c = spec['shape']
            lines.extend([f'printf("{key} {r} {c}");',
                          f'{loops} printf(" %.17g", (double){cell});', r'puts("");'])
        else:
            ident = key.replace('-', '_')
            lines.append(f'printf("{key} %.17g\\n", (double){ident});')
    return '\n'.join(lines + ['return fflush(stdout) || ferror(stdout);', '}'])


def stream_results(meta):
    lines = []
    for name in meta['outputs']:
        dims = meta['arrays'][name]
        count = ' * '.join(dims)
        _, cell = raw.loops((name, dims))
        first = re.sub(r'\[p\d+\]', '[0]', cell)
        lines.append(f'_Static_assert(sizeof({first}) == sizeof(double), "F64 output");')
        lines.append(f'if (fwrite({name}, sizeof(double), {count}, stdout) != (size_t)({count})) return 5;')
    return '\n'.join(lines)


def controls(folder, suite, case, role, template, meta, names, flags):
    """Reuse both frozen timer bodies. Only the untimed I/O changes to stream F64."""
    path = suite / case['upstream_c_path']
    parts = suite_gen.layout(raw.clean(path.read_text()), role, case)
    outputs = stream_results(meta)
    entry = (template[:template.index('if(argc>1')] + export_inputs(case, meta, names) +
             '\n' + template[template.index('size_t bytes_'):template.index('printf("{\\"values')] +
             outputs + '\n' + r'fprintf(stderr, "sample %.17g\n",times[0]); return fflush(stdout) || ferror(stdout); }')
    whole = suite_gen.generated_source(case, role, parts)
    # Both warm and measured C results are streamed and checked outside the timer.
    whole = (whole[:whole.index('    size_t index = 0;')] + '\n' + outputs +
             '\n' + whole[whole.index('    uint64_t cleanup' if '    uint64_t cleanup' in whole
                                      else '    if (timed) printf("sample'):])
    whole = whole.replace('    if (failed) return 1;', '    if (ferror(stdout)) return 5;')
    header = (root / 'scripts/polybench_compact/complete-control.h').read_text()
    header = header[:header.index('static int check_cell')] + header[header.index('static void report_sample'):]
    header = header.replace('#include "expected.inc"', '')
    for filename, text in [('entry.c', entry), ('whole.c', whole), ('complete-control.h', header)]:
        (folder / filename).write_text(text.replace('printf("sample ', 'fprintf(stderr,"sample '))
    for lane in ('entry', 'whole'):
        h['run'](['clang', *flags, '-I', suite/'utilities', '-I', path.parent, lane+'.c', '-lm', '-o', lane], folder)
    return parts[4]


def build(args, size, name, names):
    folder = args.out / size / name
    folder.mkdir(parents=True, exist_ok=False)
    spec = mini[name]
    role = roles[name]
    src = args.suite / spec['upstream_c_path']
    rec = dict(size=size, name=name, upstream=digest(src), header=digest(src.with_suffix('.h')),
               template=spec['mech_sha256'], ports=names)
    try:
        check(rec['upstream']==spec['upstream_c_sha256'] and rec['header']==role['header_sha256'], name)
        text, meta = raw.wrapper(src)
        case = layout(args.suite, size, spec, meta)
        rec['flags'] = [f'-D{size.upper()}_DATASET' if f=='-DSMALL_DATASET' else f for f in sizes['flags']]
        rec['shapes'] = controls(folder, args.suite, case, role, text, meta, names, rec['flags'])
        rec['cells'] = len(case['expected'])
        rec['entry'], rec['whole'] = [digest(folder / lane) for lane in ('entry', 'whole')]
        source = folder / 'input.mec'
        source.write_text(sizes['sized_source'](spec, case['inputs']))
        config = folder / 'input.mcfg'
        shapes = []
        for key in names:
            value = case['inputs'][key]
            if value and 'shape' in value:
                r, c = value['shape']
                shapes.append(f'{key}: [{r} {c}]')
        config.write_text('config := {build: {matrix-shapes: {\n' + '\n'.join(shapes) + '\n}}}\n')
        rec.update(source=digest(source), config=digest(config))
        cmd = [args.cli, '--config', config, 'build', '--backend', 'compact', '--keep-project',
               '--name', 'test-numeric', '--profile', 'release', '--out', folder/'app', source]
        cp = subprocess.run(['/usr/bin/time', '-l', *cmd], cwd=folder, env=h['ENV'],
                            capture_output=True, text=True, timeout=300)
        check(cp.returncode==0, (cp.stdout + cp.stderr.split(' real')[0])[-900:])
        project = folder/'app.project'
        info = read(project/'entry.metadata.json')
        check(ports(info)==names and not info['phase_observer'], 'changed binding/observer')
        rec.update(app=digest(folder/'app'), object=digest(project/'entry.o'), code=info['code_bytes'],
                   stack=info['stack_bytes'], direct=(project/'direct-result').is_file(),
                   host=digest(project/'main.rs'), binding=digest(project/'layout.rs'),
                   peak_bytes=int(re.search(r'(\d+)\s+maximum resident set size', cp.stderr)[1]),
                   build_seconds=float(re.search(r'([0-9.]+) real', cp.stderr)[1]))
    except Exception as e:
        rec['failure'] = str(e).replace(str(folder),'OUT').replace(str(args.suite),'SUITE').replace(str(root),'ROOT')[-1150:]
    write(folder/'receipt.json', rec)
    print(size, name, rec.get('failure', 'built'), flush=True)
    return rec


def main():
    ap = argparse.ArgumentParser()
    for k in ('suite','cli','driver','out'):
        ap.add_argument('--'+k, type=Path, required=True)
    ap.add_argument('--jobs', type=int, default=2)
    ap.add_argument('--size', choices=(*DATASETS, 'mini', 'small'), action='append')
    ap.add_argument('names', nargs='*')
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    raw.SUITE = args.suite
    for rel, sha in h['module'](root/'scripts/prepare-polybench-complete-control.py').SUPPORT.items():
        check(digest(args.suite/rel)==sha, rel)
    # Get input names from the known-good original compilation, then check the new layout.
    bindings = {}
    for n in args.names or list(mini):
        info = h['emit'](root, args.driver, args.out/'bindings'/n, root/h['FIXTURE']/(n+'.mec'),
                         mini[n], 'original')
        bindings[n] = ports(info)
    work = [(s, n, p) for s in args.size or DATASETS for n, p in bindings.items()]
    with ThreadPoolExecutor(args.jobs) as pool:
        receipts = list(pool.map(lambda job: build(args, *job), work))
    write(args.out/'index.json', dict(cli=digest(args.cli), driver=digest(args.driver),
          clang=subprocess.check_output(['clang', '--version'], text=True).splitlines()[0],
          rustc=subprocess.check_output(['rustc','--version'], text=True).strip(), cases=receipts))


if __name__ == '__main__':
    main()
