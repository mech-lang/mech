"""Retarget one existing product relocation and let the normal linker sign both workers."""
from itertools import permutations
from random import Random
from statistics import median
import os
import shutil
import struct

from common import *
from crossover import invoke, rooted_actor, text_segments

out = HERE / "linker-crossover-rooted-v2"
out.mkdir()
arm = read(HERE/"qualified/arm/arm.json")

def retarget(original):
    image = bytearray(original)
    assert struct.unpack_from("<I",image)[0] == 0xfeedfacf
    position = 32
    text = None
    symbols = None
    for _ in range(struct.unpack_from("<I",image,16)[0]):
        command, length = struct.unpack_from("<II", image, position)
        if command == 2:
            symbols = struct.unpack_from("<IIII",image,position+8)
        if command == 0x19:
            nsects, = struct.unpack_from("<I", image, position+64)
            for n in range(nsects):
                section = position+72+80*n
                if image[section:section+6] == b"__text":
                    text = struct.unpack_from("<II",image,section+56)
        position+=length
    sym, num, strings, _ = symbols
    nlist={}
    exact={}
    for index in range(num):
        name_index, _, _, _, value = struct.unpack_from("<IBBHQ", image, sym+16*index)
        name_at = strings+name_index
        name = bytes(image[name_at:image.index(0,name_at)])
        nlist[index] = (name,value)
        exact[name] = (index,value)
    name=b"_mech_compact_closed_v2"
    start=exact[name][1]
    end=start+read(HERE/"qualified/entry/2mm/original/entry.metadata.json")["automatic_matrix_storage"]["ordinary_entry"]["code_bytes"]
    packed=b"_mech_compact_f64_products_packed"
    ordinary=b"_mech_compact_f64_products"
    n_desc = symbols[0] + 16 * exact[packed][0] + 6
    flags, = struct.unpack_from("<H", image, n_desc)
    struct.pack_into("<H", image, n_desc, flags | 0x20)  # N_NO_DEAD_STRIP
    retained = bytes(image)
    off,count=text
    patches=[]
    for idx in range(count):
        location=off+8*idx
        address, flag = struct.unpack_from("<iI",image,location)
        if start<=address<end and flag>>28==2 and flag&(1<<27) and nlist[flag&0xffffff][0]==packed:
            struct.pack_into("<I",image,location+4,flag&0xff000000|exact[ordinary][0])
            patches.append({"site":address,"relocation_file_offset":location+4,"new_target":ordinary.decode()})
    assert len(patches)==1,patches
    return retained,image,patches

def actor_paths(lane):
    measured, args=rooted_actor(lane,"B")
    folder=out/lane
    folder.mkdir()
    ctl=folder/"control"
    template=measured.parent
    shutil.copytree(template,ctl,ignore=shutil.ignore_patterns("worker","*.log","*.stdout","*.stderr"))
    if lane=="whole":
        command=read(template/"qualification.json")["link"]
    else:
        command=arm["inventory"]["cases"]["2mm"]["original"]["link"]
    # First reproduce the normal linked text. Relink from the same source
    # directory for the control and the single-relocation replacement.
    original=(ctl/"entry.o").read_bytes()
    retained, changed, patch=retarget(original)
    for role, object_bytes in (("B",retained),("G",changed)):
        (ctl/"entry.o").write_bytes(object_bytes)
        subprocess.run(command,cwd=ctl,check=True,capture_output=True)
        (ctl/"worker").replace(folder/role)
    worker_text={}
    for role, path in (("B",folder/"B"),("G",folder/"G"),("measured",measured)):
        subprocess.run(["codesign","--verify",path],check=True)
        image=path.read_bytes()
        address,size,offset=text_segments(image)
        worker_text[role]=(address,image[offset:offset+size])
    assert worker_text["B"] == worker_text["measured"]
    assert worker_text["B"][0]==worker_text["G"][0]
    left=worker_text["B"][1]
    right=worker_text["G"][1]
    changed_words=[j for j in range(0,len(left),4) if left[j:j+4]!=right[j:j+4]]
    assert len(changed_words)==1 and len(left)==len(right)
    return folder, args, patch, changed_words[0]+worker_text["B"][0]

def test(lane):
    folder, args, patch, linked_address=actor_paths(lane)
    signed={}
    for role in ("B","G"):
        info=subprocess.run(["codesign","-dv","--verbose=4",folder/role],capture_output=True,check=True).stderr.decode()
        for line in info.splitlines():
            if line.startswith(("CodeDirectory","Page size")):
                signed.setdefault(role,[]).append(line)
        assert "linker-signed" in " ".join(signed[role])
    file_a, args_a=rooted_actor(lane,"A")
    reference, args_c=rooted_actor(lane,"C")
    assert args==args_a
    paths={"A":file_a,"B":folder/"B","G":folder/"G","C":reference}
    launch=folder/"worker"
    blocks=[]
    permutations_all=list(permutations("ABGC"))
    rng=Random("linker signed packed product " + lane)
    for _ in range(2):
        rng.shuffle(permutations_all)
        for order in permutations_all:
            blocks.append(order)
    write(folder/"plan.json",{"orders":blocks,"linked_address":linked_address,"signatures":signed,
                              "patch":patch,"actors":{r:sha(p) for r,p in paths.items()}})
    accepted_output=None
    observations=[]
    for order in blocks:
        block={}
        for role in order:
            launch.unlink(missing_ok=True)
            os.link(paths[role],launch)
            sample, liveout=invoke(launch,args_c if role=="C" else args)
            if role!="C":
                if accepted_output is None:
                    accepted_output=liveout
                assert liveout==accepted_output
            block[role]=sample
        observations.append(block)
    def effect(records,p,q):
        return median(b[p] for b in records)/median(b[q] for b in records)
    report={}
    for a,b in (("A","B"),("G","B"),("A","G")):
        rng=Random(lane+a+b)
        draws=sorted(100*(effect([observations[rng.randrange(len(observations))] for _ in observations],a,b)-1)
                     for _ in range(12000))
        report[a+"-"+b]={"previous_ratio":effect(observations,a,"C"),"new_ratio":effect(observations,b,"C"),
                          "speedup_percent":100*(effect(observations,a,b)-1),
                          "interval95_percent":[draws[299],draws[11699]]}
    write(folder/"results.json",{"comparisons":report,"samples":observations})
    print(lane,report,flush=True)

for lane in ("whole","entry"):
    test(lane)
