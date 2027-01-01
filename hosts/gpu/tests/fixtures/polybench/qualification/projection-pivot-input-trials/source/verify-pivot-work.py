from common import BASE, FIXTURE, HERE, read, sha, write

evidence=read(HERE/'full-phase-census/summary.json')
inputs=next(row['inputs'] for row in read(FIXTURE/'cases.json')['cases'] if row['name']=='gramschmidt')
height=inputs['A']['shape'][0]
pivots=inputs['n']['u64']
arith=('fmul','fmul.2d','fadd','fadd.2d','fsub','fsub.2d','fsqrt','fdiv','fdiv.2d')
result={}
for form in ('original','decoded'):
    a,b=(evidence[role+'/'+form] for role in 'AB')
    assert a['metadata']['forwarded_pivot_column'] is None
    assert b['metadata']['forwarded_pivot_column']['rows']==height
    assert all(a['reached'].get(op)==b['reached'].get(op) for op in arith)
    assert a['reached']['data store words']==b['reached']['data store words']
    assert a['reached']['data load words']-b['reached']['data load words']==height*pivots
    result[form]={'scored_counts':{'A':a,'B':b}, 'removed_data_load_words':height*pivots,
                  'extra_stack_access_words':sum(b['reached'].get('stack '+direction+' words',0)-
                  a['reached'].get('stack '+direction+' words',0) for direction in ('load','store'))}
base=read(BASE)
candidate=read(HERE/'qualified/arm/arm.json')
for name in ('cholesky','doitgen','durbin'):
    for form in ('original','decoded'):
        a,b=(arm['inventory']['cases'][name][form] for arm in (base,candidate))
        assert all(a[key]['sha256']==b[key]['sha256'] for key in ('object','worker'))
        a,b=(arm['boundary_workers']['cases'][name][form] for arm in (base,candidate))
        assert a['whole']['sha256']==b['whole']['sha256']
write(HERE/'carried-pivot-column-physical.json',{'eligible_for_timing':True, 'removed_pivot_column_reads':height*pivots,
     'pivots':pivots,'forms':result})
print(result['original']['removed_data_load_words'],result['original']['extra_stack_access_words'])
