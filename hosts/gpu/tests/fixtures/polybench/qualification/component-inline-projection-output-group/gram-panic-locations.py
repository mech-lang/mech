"""Prove that a baseline relink only moved cold Rust panic source locations."""
import struct
from runpy import run_path
from common import *

compare = run_path(str(HERE/'verify-baseline-relink.py'))['compare']
source_path = 'hosts/gpu/src/native_artifact/compact_runtime/f64_output_group.rs'
location_file = b'compact_runtime/f64_output_group.rs'
published_lines = {99, 156, 158, 282}
verified_lines = {line: line + 18 for line in published_lines}


def qualified_relink(case, before, after):
    record = compare(before, after)
    if not record['changed']:
        return record
    assert case == 'gramschmidt', case
    deltas = record['changed']
    sections = record['previous']['loaded_sections']
    name = '__DATA_CONST/__const'
    assert set(deltas) == {'loaded_sections'} and set(deltas['loaded_sections']) == {name}, deltas
    section = deltas['loaded_sections'][name]
    assert section['previous'][:-1] == section['current'][:-1], section
    address, size, offset, *_ = section['previous']
    first, second = (Path(path).read_bytes() for path in (before, after))
    original_source = subprocess.check_output(['git','show',f'{BASE_SOURCE}:{source_path}'],cwd=REPO).splitlines()
    current_source = (REPO/source_path).read_bytes().splitlines()
    source_locations = []
    expected_changes = set()
    for byte in range(0, size - 23, 8):
        start = offset + byte
        pointer, length, line, column = struct.unpack_from('<QQII',first,start)
        if line not in verified_lines or length != len(location_file) or column == 0:
            continue
        owner = next((part for part in sections.values() if part[0] <= pointer and pointer + length <= part[0] + part[1]),None)
        if owner is None:
            continue
        string = owner[2] + pointer - owner[0]
        if first[string:string+length] != location_file:
            continue
        if first[start+16:start+20] == second[start+16:start+20]:
            continue
        next_line = verified_lines[line]
        assert struct.unpack_from('<QQII',second,start) == (pointer,length,next_line,column)
        assert original_source[line-1] == current_source[next_line-1]
        assert column <= len(original_source[line-1])
        expected_changes.update(i for i in range(start+16,start+20) if first[i] != second[i])
        source_locations.append({'virtual_address':hex(address+byte+16),'file':location_file.decode(),
                                 'previous_line':line,'current_line':next_line,'column':column})
    assert {item['previous_line'] for item in source_locations} == published_lines, source_locations
    assert len(source_locations) == len(published_lines), source_locations
    assert {i for i in range(offset,offset+size) if first[i]!=second[i]} == expected_changes
    record['only_rust_panic_source_locations'] = source_locations
    return record
