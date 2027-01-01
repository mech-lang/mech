"""Check the first shared-input hints in the reached qualified native entries."""
import re
from runpy import run_path
from common import *

native = run_path(str(HERE / 'count-native.py'))
base = BASE.parent.parent / 'entry'
trial_root = HERE / 'candidate/entry'
result = {}
for program in ('bicg', 'mvt'):
    for form in ('original', 'decoded'):
        for role, root in (('A', base), ('B', trial_root)):
            case = root / program / form
            obj = case / 'entry.o'
            meta = read(case / 'entry.metadata.json')
            symbol = meta.get('borrowed_f64_inputs', {}).get('symbol', 'mech_compact_closed_v2')
            start = native['MACH']['symbol'](HERE, obj, symbol)
            listing = subprocess.check_output([
                'xcrun', 'llvm-objdump', '-d', '-r', '--disassemble-symbols=_' + symbol, obj,
            ], text=True)
            listing = listing.split(f'<_{symbol}>:', 1)[1]
            insns = native['disassemble'](obj)
            code_bytes = meta.get('borrowed_f64_inputs', {}).get('code_bytes')
            pcs = {int(site, 16) for site in re.findall(r'(?m)^\s*([a-f0-9]+):\s+[a-f0-9]{8}\s+\S+', listing)}
            if code_bytes is not None:
                pcs = {pc for pc in pcs if start <= pc < start + code_bytes}
            hints = {pc: insns[pc]['args'].split(',')[0] for pc in pcs if insns[pc]['op'] == 'prfm'}
            relocation_sites = re.findall(r'(?m)^\s*([a-f0-9]+):\s+ARM64_RELOC_GOT_LOAD_PAGE21\s+_mech_compact_allocate_owned_inline_f64_output_pair$', listing)
            reserves, = (int(site, 16) for site in relocation_sites if int(site, 16) in pcs)
            if role == 'A':
                assert not hints, (program, role, hints)
            else:
                assert len(hints) == 3, (program, form, hints)
                assert all(start < pc < reserves and hint == 'pldl1keep' for pc, hint in hints.items())
                census = HERE / 'shared-census' / program / form
                if (census / 'counts.json').is_file():
                    trace = read(census / 'counts.json')
                    assert trace['object_sha256'] == sha(obj)
                    assert trace['full_output_sha256'] == sha(case / 'call.stdout')
                    assert {site['object_offset'] for site in trace['sites']} == set(hints)
                else:
                    trace = native['run_counts'](case, census, symbol, hints)
                assert all(site['hits_per_call'] == 1 for site in trace['sites'])
            result[f'{program}/{form}/{role}'] = {
                'object_sha256': sha(obj),
                'full_output_sha256': sha(case / 'call.stdout'),
                'entry': symbol,
                'hints_per_call': len(hints),
                'read_hint_sites': [hex(pc) for pc in sorted(hints)],
                'pair_reservation_site': hex(reserves),
            }
            (HERE / f'{program}-{form}-{role}-prefix.asm').write_text(listing)
            print(program, form, role, len(hints), flush=True)
        assert result[f'{program}/{form}/A']['full_output_sha256'] == result[f'{program}/{form}/B']['full_output_sha256']
write(HERE / 'shared-physical-work.json', result)
