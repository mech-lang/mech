"""Describe compiler-visible ports and all five size presets using local build receipts."""
import argparse
from pathlib import Path
import re

from scale_build import DATASETS, canonical, check, digest, layout, mini, raw, read, roles


def render(suite, build):
    sizes = ('mini', 'small', *DATASETS)
    raw.SUITE = suite
    lines = ['# PolyBench inputs for the public Mech compiler', '',
        'Each of the 30 algorithms has five input sizes. That gives 150 cases. Each case has two '
        'timing boundaries, compiled entry and complete call. ADI is one algorithm in the stencil family.', '',
        '## Sizes', '',
        'Read values in the parameter order shown. For example, the LARGE ADI row specifies '
        '1,000 rows and columns and 500 time steps. A preset can change the shape as well as '
        'the total work. The EXTRALARGE ATAX matrix has fewer rows and more columns than LARGE.', '']
    port_rows = []
    groups = {}
    for name, spec in mini.items():
        src = suite / spec['upstream_c_path']
        check(digest(src)==spec['upstream_c_sha256'] and digest(src.with_suffix('.h'))==
              roles[name]['header_sha256'], name)
        _, meta = raw.wrapper(src)
        data = {s:layout(suite,s,spec,meta)['inputs'] for s in sizes}
        params = [k for k,v in data['mini'].items() if v and 'u64' in v]
        if 'tsteps' in params:
            params.remove('tsteps')
            params.append('tsteps')
        if 'tmax' in params:
            params.remove('tmax')
            params.append('tmax')
        values = [', '.join(str(data[s][k]['u64']) for k in params) for s in sizes]
        group = Path(spec['upstream_c_path']).parent.parent.name
        groups.setdefault(group, []).append('| '+' | '.join([name, ', '.join(params)]+values)+' |')
        arrays = {canonical(k):v for k,v in meta['arrays'].items()}
        members = []
        for s in DATASETS:
            folder = build/s/name
            rec = read(folder/'receipt.json')
            project = folder/'app.project'
            check(digest(project/'layout.rs')==rec['binding'], (name,s))
            ports = re.findall(r'\("([^"]+)", Kind::(\w+), \d+, (\d+), (\d+)\)',
                               (project/'layout.rs').read_text())
            check([key for key,*_ in ports]==rec['ports'],(name,s))
            types = {'U64':[], 'F64':[], 'Matrix':[]}
            for k, kind, r, c in ports:
                v = data[s][k]
                if kind=='Matrix':
                    check([int(r),int(c)]==v['shape'], (name,s,k))
                    dims = arrays[k]
                    rowcol = ('×'.join(dims[:-1]), dims[-1]) if len(dims)>1 else (dims[0], '1')
                    types[kind].append(f'`{k}[{rowcol[0]},{rowcol[1]}]`')
                else:
                    check(kind==('F64' if v is None else 'U64'), (name,s,k))
                    types[kind].append(f'`{k}`')
            members.append(types)
        check(all(x==members[0] for x in members),name)
        port_rows.append('| '+' | '.join([name]+[', '.join(x) or '—' for x in members[0].values()])+' |')
    for group, title in [('stencils','Stencils'), ('kernels','Matrix and vector kernels'),
                         ('blas','BLAS operations'), ('solvers','Solvers'),
                         ('datamining','Data mining'), ('medley','Other algorithms')]:
        lines.extend([f'### {title}', '',
            '| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |',
            '|---|---|---:|---:|---:|---:|---:|', *groups.pop(group), ''])
    check(not groups,'unlisted groups')
    lines.extend(['## Mech input ports', '',
        'The parameter table describes problem sizes. Some dimensions are known at compile time '
        'and need no scalar port. Each matrix below uses row-major f64 cells with [rows, columns]. '
        'Vectors have one column. Doitgen and Heat 3D flatten the first two tensor axes into rows. '
        'The C initializer supplies Nussinov sequence bytes, represented exactly as f64 in Mech. '
        'Fields include initial state supplied to the program. Internal work buffers are excluded.', '',
        '| Program | u64 | f64 | f64 matrices |', '|---|---|---|---|',*port_rows,''])
    return '\n'.join(lines)


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('suite',type=Path)
    parser.add_argument('build',type=Path)
    parser.add_argument('out',type=Path)
    args = parser.parse_args()
    args.out.write_text(render(args.suite,args.build))
