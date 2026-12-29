from pathlib import Path
import sys
s=sys.argv[1];p=Path('report_'+s.replace('-','_')+'.py')
src=p.read_text(); assert "## Verified lookup path" not in src
i=src.index('lines += ["","## Common range transitions')
src=src[:i]+'''if (proof/'active-hits.json').exists():
    path_summary=read(proof/'active-hits.json')
    lines+=["","## Verified lookup path","","Counts cover an active origin through a schedule hit. They exclude misses and later numerical work. The last column shows separate stream pointer traffic in the shorter SIMD loop. All counted instructions match the measured primary binaries at both boundaries.","",
            "| Case | Hits | Instructions per hit | Stack bytes per hit | Pointer reload bytes in the shorter loop |","| --- | ---: | ---: | ---: | ---: |"]
    for case in cases:
        a,b=(path_summary[case][r] for r in 'AB')
        assert a['hits']==b['hits']
        lines.append(f"| {case} | {a['hits']} | {a['instructions']} → {b['instructions']} | {a['stack_bytes']} → {b['stack_bytes']} | {a['reloads']*8:,} → {b['reloads']*8:,} |")
'''+src[i:]
src=src.replace('hashes = {archive_name','''files.append(Path('census_hit_path.py'))
hashes = {archive_name''')
p.write_text(src)
