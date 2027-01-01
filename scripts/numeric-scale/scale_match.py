"""Matched public CLI builds, with optional compiler-derived direct output."""
import argparse
from pathlib import Path
import tempfile
import time

import scale_run as run
from scale_run import CACHE, LANES, check, launch, log_event, read, sample, sha, validate

ACTORS = ('before', 'after')
CONTROLS = ('upstream', 'header', 'template', 'config', 'source', 'ports', 'flags',
            'cells', 'shapes', 'entry', 'whole', 'host')


def layout(folder, row, *, exact=False):
    """Compare the entire binding when possible, including its direct ABI."""
    project = folder/'app.project'
    path = project/'layout.rs'
    check(sha(path) == row['binding'] and sha(project/'entry.o') == row['object'], 'stale project')
    text = path.read_text()
    if row['direct'] and not exact:
        shapes = ','.join(f'({r},{c})' for r, c in row['shapes'])
        suffix = (f"const RESULT_CELLS: usize = {row['cells']};\n"
                  f"const RESULT_SHAPES: &[(usize,usize)] = &[{shapes}];\n"
                  'unsafe extern "C" { fn mech_compact_f64_group_into_v1(input: *const u64, '
                  'data: *mut u64, count: u64) -> NativeStatus; }\n')
        check(text.endswith(suffix), 'unrecognized output layout')
        text = text.removesuffix(suffix)
    return text


def compare(args):
    run.TIMEOUT = None
    check(args.repeats > 0 and len(set(args.size)) == len(args.size), 'invalid schedule')
    args.out.mkdir(parents=True, exist_ok=False)
    roots = {key: getattr(args, key) for key in ACTORS}
    builds = {key: read(root/'index.json') for key, root in roots.items()}
    for build in builds.values():
        build['cases'] = [r for r in build['cases'] if r['size'] in args.size and r['name'] == args.name]
        check(sorted(r['size'] for r in build['cases']) == sorted(args.size), 'missing build')
    plan = dict(revisions=dict(before=args.parent, after=args.revision), builds=builds,
                runner=sha(Path(__file__)), verifier=sha(args.verifier), cache=CACHE, repeats=args.repeats,
                sizes=args.size, lanes=LANES, name=args.name)
    run.h['write'](args.out/'plan.json', plan)
    journal = args.out/'events.jsonl'
    for size in args.size:
        rows = {key: next(r for r in b['cases'] if r['size'] == size) for key, b in builds.items()}
        dirs = {k: v/size/args.name for k, v in roots.items()}
        for field in CONTROLS:
            check(rows['before'][field] == rows['after'][field], ('changed control', size, field))
            identical = rows['before']['binding'] == rows['after']['binding']
            check(len({layout(dirs[k], rows[k], exact=identical) for k in ACTORS}) == 1,
                  'changed ordinary binding')
        current = rows['after']
        with tempfile.TemporaryDirectory(dir=args.out) as tmp:
            scratch = Path(tmp)
            check(sha(dirs['after']/'entry') == current['entry'], 'input generator changed')
            launch([dirs['after']/'entry', 'inputs'], dirs['after'], scratch/'input')
            known = None
            for index in range(args.repeats):
                for lane in LANES if index % 2 == 0 else reversed(LANES):
                    order = ['before', 'C', 'after']
                    if (index + LANES.index(lane)) % 2:
                        order.reverse()
                    event = dict(id=f'{size}/{index}/{lane}', size=size, iteration=index, lane=lane,
                                 order=order, input=sha(scratch/'input'), seconds={}, outputs={}, started=time.time())
                    log_event(journal, dict(id=event['id'], status='start', order=order))
                    try:
                        for actor in order:
                            key = 'after' if actor == 'C' else actor
                            kind = 'C' if actor == 'C' else 'Mech'
                            single = dict(id=event['id']+'/'+actor, seconds={}, outputs={})
                            sample(dirs[key], scratch, rows[key], lane, [kind], single)
                            event['seconds'][actor] = single['seconds'][kind]
                            event['outputs'][actor] = single['outputs'][kind]
                        results = event['outputs']
                        check(results['before'] == results['after'], 'changed live-out')
                        pair = dict(input=event['input'], outputs={'C':results['C'], 'Mech':results['after']})
                        event['validation'] = validate(args.verifier, scratch, current, pair, known)
                        known = dict(**pair, validation=event['validation'])
                        event['status'] = 'ok'
                    except Exception as error:
                        event.update(status='failed', error=str(error))
                        raise
                    finally:
                        log_event(journal, dict(**event, finished=time.time()))


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for field in ('before', 'after', 'verifier', 'out'):
        p.add_argument('--'+field, type=Path, required=True)
    for field in ('parent', 'revision', 'name'):
        p.add_argument('--'+field, required=True)
    p.add_argument('--size', action='append', required=True)
    p.add_argument('--repeats', type=int, required=True)
    compare(p.parse_args())
