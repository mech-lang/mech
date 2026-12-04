"""Compare the code, data, entry point and fixups of qualified linked workers."""
from pathlib import Path
import hashlib
import struct

LINKEDIT_PAYLOAD = {
    0x80000033: 'exports_trie', 0x80000034: 'chained_fixups',
    0x26: 'function_starts', 0x29: 'data_in_code',
}
LINK_COMMAND = {
    0xc: 'load_dylib', 0x80000018: 'load_weak_dylib', 0xe: 'load_dylinker',
    0x8000001c: 'rpath', 0x8000001f: 'reexport_dylib', 0x80000023: 'load_upward_dylib',
    0x80000028: 'main', 0x32: 'build_version',
}

def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()


def image(path):
    data = Path(path).read_bytes()
    magic, cpu, subtype, kind, count, commands_size, flags, reserved = struct.unpack_from('<8I', data)
    assert (magic, cpu, kind) == (0xfeedfacf, 0x0100000c, 2)
    segments = {}
    sections = {}
    metadata = {}
    offset = 32
    for _ in range(count):
        command, command_size = struct.unpack_from('<2I', data, offset)
        if command == 0x19:
            segment, address, mapped, start, files, maximum, initial, num_sections, _ = struct.unpack_from('<16s4Q4I', data, offset+8)
            segment = segment.rstrip(b'\0').decode()
            if segment not in ('__LINKEDIT', '__DWARF'):
                segments[segment] = [address, mapped, start, files, maximum, initial]
                for index in range(num_sections):
                    section = offset + 72 + 80 * index
                    name, owner, va, size, file, alignment, _, _, attributes, _, _, _ = struct.unpack_from('<16s16s2Q8I', data, section)
                    assert owner.rstrip(b'\0').decode() == segment
                    name = name.rstrip(b'\0').decode()
                    if attributes & 0xff in (0x01, 0x0c, 0x12):
                        value = None
                    else:
                        assert file + size <= len(data)
                        value = hash_bytes(data[file:file+size])
                    sections[segment+'/'+name] = [va, size, file, alignment, attributes, value]
        elif command in LINKEDIT_PAYLOAD:
            start, size = struct.unpack_from('<2I', data, offset+8)
            metadata[LINKEDIT_PAYLOAD[command]] = hash_bytes(data[start:start+size])
        elif command in LINK_COMMAND:
            # Keep multiple load commands in the declared order.
            metadata.setdefault(LINK_COMMAND[command], []).append(hash_bytes(data[offset:offset+command_size]))
        elif command in (0x22, 0x80000022):
            ranges = struct.unpack_from('<10I', data, offset+8)
            for field, start, size in zip(('rebase', 'bind', 'weak_bind', 'lazy_bind', 'export'), ranges[::2], ranges[1::2]):
                metadata[field] = hash_bytes(data[start:start+size])
        offset += command_size
    assert offset == 32 + commands_size and '__TEXT/__text' in sections and 'main' in metadata
    return {'file':hash_bytes(data), 'header':[cpu, subtype, kind, flags, reserved],
            'mapped_segments':segments, 'loaded_sections':sections, 'load_and_fixup_records':metadata}


def compare(before, after):
    old, new = image(before), image(after)
    different = {}
    for category in ('header', 'mapped_segments', 'loaded_sections', 'load_and_fixup_records'):
        if old[category] == new[category]:
            continue
        if isinstance(old[category],dict):
            different[category] = {key:{'previous':old[category].get(key), 'current':new[category].get(key)}
                                   for key in sorted(old[category].keys() | new[category].keys())
                                   if old[category].get(key) != new[category].get(key)}
        else:
            different[category] = {'previous':old[category], 'current':new[category]}
    return {'previous':old, 'current':new, 'changed':different}


if __name__ == '__main__':
    from common import BASE, HERE, read, write
    published, rebuilt = map(read, (BASE, HERE/'baseline/arm/arm.json'))
    records = {}
    for form in ('original','decoded'):
        a,b = [x['inventory']['cases']['atax'][form]['worker']['path'] for x in (published,rebuilt)]
        c,d = [x['boundary_workers']['cases']['atax'][form]['whole']['argv'][0] for x in (published,rebuilt)]
        records[form] = {k:compare(*paths) for k,paths in [('entry',(a,b)),('whole',(c,d))]}
    for form, lanes in records.items():
        for lane, receipt in lanes.items():
            print(form,lane,receipt['changed'])
    write(HERE/'atax-relink.json',records)
