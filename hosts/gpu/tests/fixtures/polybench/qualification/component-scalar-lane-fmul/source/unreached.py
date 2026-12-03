"""Compare the actual timed linked ARM64 instructions around unexecuted changes."""
import re
from common import *

plan=read('studies/scalar-lane-fmul/plan.json')

def instructions(path):
    output=subprocess.check_output(['xcrun','llvm-objdump','-d',path],text=True)
    functions=list(re.finditer(r'(?m)^([0-9a-f]+) <([^<>]+)>:$',output))
    result={}
    for at, function in enumerate(functions):
        final=functions[at+1].start() if at+1 < len(functions) else len(output)
        body=output[function.end():final]
        words=re.findall(r'(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+',body)
        if words:
            result[function[2]]={'address':function[1],'instructions':len(words),
                                 'text_sha256':hashlib.sha256(bytes.fromhex(''.join(words))).hexdigest()}
    return result

result={}
for name in ('2mm','gemm'):
    result[name]={}
    for lane in ('whole','entry'):
        variants={}
        for arm in 'AB':
            actor=plan['actors'][lane][name][arm]
            path=actor['argv'][0]
            assert sha(path)==actor['sha256']
            variants[arm]=instructions(path)
        delta={symbol:{arm:variants[arm].get(symbol) for arm in 'AB'}
               for symbol in sorted(set(variants['A']) | set(variants['B']))
               if variants['A'].get(symbol)!=variants['B'].get(symbol)}
        assert variants['A']['_mech_compact_closed_v2']==variants['B']['_mech_compact_closed_v2']
        assert variants['A']['_mech_compact_f64_products']==variants['B']['_mech_compact_f64_products']
        assert all(symbol.startswith('_mech_compact_') for symbol in delta),list(delta)
        result[name][lane]={'public_entry':variants['A']['_mech_compact_closed_v2'],
            'product_kernel':variants['A']['_mech_compact_f64_products'],'different_functions':delta}
        print(name,lane,list(delta))
write(HERE/'unreached.json',result)
