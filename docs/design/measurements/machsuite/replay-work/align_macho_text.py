"""Lower only the Mach-O text alignment metadata for an isolated link diagnostic."""
from pathlib import Path
from shutil import copyfile, copytree
from struct import pack_into, unpack_from

from recover_workers import digest


def rounded_text_alignment(old, new):
    data = bytearray(old.read_bytes())
    magic, cpu, _, filetype, commands, command_size = unpack_from("<6I", data)
    assert (magic, cpu, filetype) == (0xFEEDFACF, 0x0100000C, 1)
    at = 32
    text_sections = []
    for _ in range(commands):
        kind, size = unpack_from("<II", data, at)
        assert 8 <= size <= 32 + command_size - at
        if kind == 0x19:
            count, = unpack_from("<I", data, at + 64)
            assert 72 + count * 80 == size
            for section in range(at + 72, at + size, 80):
                sectname, segname = unpack_from("<16s16s", data, section)
                if (sectname.rstrip(b"\0"), segname.rstrip(b"\0")) == (b"__text", b"__TEXT"):
                    text_sections.append(section)
        at += size
    assert at == 32 + command_size
    [section] = text_sections
    offset, alignment = unpack_from("<II", data, section + 48)
    assert alignment == 7 and offset >= at
    slot = section + 52
    pack_into("<I", data, slot, 2)
    original = old.read_bytes()
    assert data[:slot] == original[:slot] and data[slot + 4:] == original[slot + 4:]
    new.write_bytes(data)


def relink_source(source, destination):
    destination.mkdir(parents=True)
    for name in ("entry.rs", "packets.rs", "entry-link.json", "whole.rs", "whole-link.json"):
        copyfile(source / name, destination / name)
    copytree(source / "compact_runtime", destination / "compact_runtime")
    rounded_text_alignment(source / "entry.o", destination / "entry.o")
    return destination, digest(destination / "entry.o")
