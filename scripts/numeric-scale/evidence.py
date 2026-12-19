"""Record exact plans, executable receipts, geometry diagnostics and source-level eligibility."""
import argparse,gzip,json,re,subprocess
from pathlib import Path
from paired import archive,read,digest,check,root
from qualify import mini

features=('automatic_matrix_storage','first_visit_rectangles','closed_row_generators',
          'shared_matrix_vector_products','selected_gram_epilogues','dead_gram_diagonals',
          'fused_ordered_sums','pointwise_division_reuse','transpose_product_views','transpose_matrix_reuse',
          'gram_divisions','connected_product_terminal','triangular_products','initial_owner_fallback',
          'projection_transitions','automatic_matrix_storage_plan','shadow_entry','borrowed_f64_inputs')


def lowering(path,record):
    meta=read(path/'entry.metadata.json')
    check(meta['object_sha256']==record['object']==digest(path/'entry.o'),path)
    selected=[k for k in features if meta.get(k)]
    rows=[]
    for phase in meta['numeric_phases']:
        maps=phase.get('direct_private_maps',[])
        rows.extend(m['placement'] for m in maps)
        for attr in ('paired_row_updates','paired_row_solves','ordered_folds','row_runs',
                'ordered_conditional_folds','stencil_seeds','rectangular_finite_budget'):
            if phase.get(attr): rows.append(attr)
    labels=list(dict.fromkeys(rows))
    if not labels and meta['numeric_phases']: labels.append('numeric phase')
    if selected: labels.extend(k for k in selected if k not in ('shadow_entry','automatic_matrix_storage_plan','borrowed_f64_inputs'))
    options=[]
    for group in meta.get('selected_gram_epilogues',[]):
        for estimate in group.get('schedule_costs',[]):
            choice='selected' if estimate['outputs']==group['output_group'] else 'unprofitable'
            options.append(dict(estimate=estimate,class_name=choice))
    # Entry code and phase functions are distinct functions. Keep both and
    # the object extent rather than presenting their sum as a stack peak.
    return dict(labels=labels,features=selected,alternatives=options,file_bytes=(path/'entry.o').stat().st_size,
                entry_bytes=meta['code_bytes'],entry_stack=meta['stack_bytes'],
                phases=[[m['code_bytes'],m['stack_bytes']] for m in meta['numeric_phases']])


def summarize(a):
    work,out=a.work,a.out
    original=read(work/'before-inventory/inventory.json')
    data=dict(eligibility={},qualification={},public={},controls={},drivers={})
    data['inner_loops']=read(work/'arms.json')
    data['external_public']=read(work/'external-public/public.json')
    apps=read(work/'livermore-apps/plan.json')
    for name,receipt in data['external_public'].items():
        item=apps[name]
        check(receipt['source']==item['source'],name)
        if 'failure' in item.get('after',{}) or 'control_failure' in item: continue
        check(receipt['object']==item['after']['object'],name)
        for lane in ('entry','whole'):
            check(receipt[lane]==item['after']['calls'][lane]['liveout_sha256'],name)
    for k in ('qualified','cli-frozen'):
        data['drivers'][k]=digest(work/k)
    for k in ('frozen-driver','cli7'):
        data['drivers'][k]=digest(a.previous/k)
    for label,path in [('old-mini',a.previous/'revised-cli'),('old-small',work/'old-public-small'),
                       ('mini',work/'public-mini'),('small',work/'public-small')]:
        data['public'][label]=read(path/'public.json')
    for suite in ('mini','small','medium','large'):
        folder=work/('rev-'+suite)
        results=read(folder/'qualified.json')
        data['qualification'][suite]=results
        if suite!='mini':
            controls=a.previous/'small2' if suite=='small' else work/('data-'+suite)
            data['controls'][suite]=read(controls/'small.json')
        for n,rec in results.items():
            if 'failure' in rec: continue
            rec['lowering']=lowering(folder/n,rec)
            if suite not in ('mini','small'): continue
            old=original[n][suite]
            earlier=lowering(work/'before-inventory'/suite/n,old)
            data['eligibility'].setdefault(n,{})[suite]=dict(before=earlier,after=rec['lowering'],
                    identical=old['object']==rec['object'],initial_sha256=old['object'],revised_sha256=rec['object'])
    for k in ('geometry','previous-six','groups','generality'):
        data[k]={f.name:read(f) for f in (work/k).glob('*.json')}
    data['tests']={}
    for k in ('contract','cli-tests','native-tests','polybench-tests','geometry','previous-six','groups','generality'):
        lines=(work/(k+'.log')).read_text().splitlines()
        data['tests'][k]=[l for l in lines if l.startswith('test result:') or 'FAIL' in l] or lines[-2:]
    text=json.dumps(data).replace(str(work),'WORK').replace(str(a.previous),'BEFORE').replace(str(root),'ROOT')
    check('/Users/' not in text,'unredacted path')
    archive(out/'receipts.json.gz',json.loads(text))
    tables(json.loads(text),out)


def tables(data,out):
    def desc(v):
        labels=[s.replace('_',' ') for s in v['labels']]
        return ', '.join(labels) or 'checked compact'
    rows=['# Numerical eligibility and storage','',
          'Each cell lists selected lowerings on the ordinary unobserved object. The receipts also contain candidate proofs, guard bindings, measured storage, code size, stack use and fingerprints. A checked compact entry remains a native implementation.','',
          '| Program | MINI before | MINI revised | SMALL before | SMALL revised |','|---|---|---|---|---|']
    for n,sizes in sorted(data['eligibility'].items()):
        cols=[]
        for size in ('mini','small'):
            entry=sizes.get(size)
            if entry is None: cols.extend(['see receipts','failure']); continue
            cols.extend([desc(entry['before']), 'same bytes' if entry['identical'] else desc(entry['after'])])
        rows.append('| '+' | '.join([n,*cols])+' |')
    rows+=['','## Independent geometry cases','',
        'Compilation is one end-to-end driver invocation under macOS time -l, including front end, input parsing, checks and writing diagnostics. It is a single sample during qualification. RSS is process peak. '
        'Entry and numerical phase sizes are reported separately. The frame is the largest reported phase frame. Allocation counters are runtime payload counters from the untimed check.','',
        '| Case | Result | Placement | Compile s | Peak MiB | Entry B | Phase B | Frame B | Allocations | Peak payload B |',
        '|---|---|---|---:|---:|---:|---:|---:|---:|---:|']
    cases=data['geometry']['geometry.json']
    for n,r in cases.items():
        if r.get('error'):
            rows.append(f'| {n} | failed | see receipts | | | | | | | |')
            continue
        phases=r['selected']
        placements=', '.join(sorted({v['placement'] for p in phases for v in p.get('direct_private_maps',[])}))
        storage=r['storage'][-1] if r.get('storage') else ['unreported']*5
        rows.append(f"| {n} | {'admit' if r['admit'] else 'decline'} | {placements} | {r['seconds']:.2f} | {r['peak_bytes']/2**20:.1f} | {r['code']} | {sum(p['code_bytes'] for p in phases)} | {max((p['stack_bytes'] for p in phases),default=0)} | {storage[0]} | {storage[-1]} |")
    (out/'ELIGIBILITY.md').write_text('\n'.join(rows)+'\n')


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for k in ('work','out','previous'): ap.add_argument('--'+k,type=Path)
    a=ap.parse_args()
    if a.work: summarize(a)
    else: tables(json.loads(gzip.decompress((a.out/'receipts.json.gz').read_bytes())),a.out)
