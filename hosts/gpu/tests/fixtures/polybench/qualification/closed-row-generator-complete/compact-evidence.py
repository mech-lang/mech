#!/usr/bin/env python3
"""Pack the raw timing evidence payloads once. Restore verifies the original runner archives."""
import argparse
import gzip
import hashlib
import io
import json
import struct
import tarfile
import zlib
from pathlib import Path

STAGES = [f"{lane}-{phase}" for lane in ("whole", "prepared") for phase in ("screen", "confirm")]


def hash_bytes(body):
    return hashlib.sha256(body).hexdigest()


def gzip_prefix_size(blob):
    assert blob[:3] == bytes([31, 139, 8])
    flags=blob[3]
    assert flags & ~8 == 0, f"unexpected gzip flags {flags}"
    return blob.index(b'\0', 10)+1 if flags&8 else 10


def compose(tar_bytes, header):
    compressor=zlib.compressobj(6, zlib.DEFLATED, -15)
    body=compressor.compress(tar_bytes)+compressor.flush()
    tail=struct.pack("<II", zlib.crc32(tar_bytes), len(tar_bytes) & 0xffffffff)
    return header+body+tail


def add_bytes(bundle, name, data):
    info=tarfile.TarInfo(name)
    info.size=len(data)
    bundle.addfile(info,io.BytesIO(data))


def pack(args):
    root=args.root
    with tarfile.open(args.bundle,"x:xz",preset=3) as bundle:
        index={"zlib":zlib.ZLIB_RUNTIME_VERSION,"stages":{}}
        for stage in STAGES:
            lane, phase=stage.split('-')
            src=root/lane/phase
            metadata=json.loads((src/'result.json').read_text())
            original=(src/'evidence.tar.gz').read_bytes()
            wanted=metadata["evidence"]["sha256"]
            assert hash_bytes(original)==wanted
            tar_bytes=gzip.decompress(original)
            header=original[:gzip_prefix_size(original)]
            assert compose(tar_bytes,header)==original, f"Compression differs for {stage}"
            add_bytes(bundle,stage+'.tar',tar_bytes)
            index["stages"][stage]={"runner_sha256":wanted,"tar_sha256":hash_bytes(tar_bytes),
                                    "gzip_header":header.hex(),"native_archive_bytes":len(original)}
        add_bytes(bundle,'index.json',(json.dumps(index,indent=2)+'\n').encode())


def restore(args):
    with tarfile.open(args.bundle,"r:xz") as bundle:
        index=json.load(bundle.extractfile("index.json"))
        assert set(index["stages"])==set(STAGES)
        for stage in STAGES:
            row=index["stages"][stage]
            contents=bundle.extractfile(stage+'.tar').read()
            assert hash_bytes(contents)==row["tar_sha256"]
            original=compose(contents,bytes.fromhex(row["gzip_header"]))
            assert hash_bytes(original)==row["runner_sha256"], f"{stage} needs zlib {index['zlib']}"
            if args.out:
                lane,phase=stage.split('-')
                dest=args.out/lane/phase/'evidence.tar.gz'
                dest.parent.mkdir(parents=True,exist_ok=True)
                with dest.open('xb') as out: out.write(original)
            print(stage,hash_bytes(original))

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    cmd=parser.add_subparsers(dest='action',required=True)
    create=cmd.add_parser('pack')
    create.add_argument('--root',required=True,type=Path)
    create.add_argument('--bundle',required=True,type=Path)
    unpack=cmd.add_parser('restore')
    unpack.add_argument('--bundle',required=True,type=Path)
    unpack.add_argument('--out',type=Path,help="Optional output directory. Omit to verify without writing.")
    args=parser.parse_args()
    (pack if args.action=='pack' else restore)(args)
