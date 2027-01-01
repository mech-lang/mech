"""Check that the fixed full-column emitter declines a partial or large sweep."""
from common import *

root=HERE/"boundary-geometries"
root.mkdir()
reports={}
for label, rows, columns, norm_rows in (("large",33,8,33),("partial",7,8,6)):
    folder=root/label
    folder.mkdir()
    source=(FIXTURE/"gramschmidt.mec").read_text()
    for old,new in ((":20,30",f":{rows},{columns}"),(":30,30",f":{columns},{columns}"),
                    ("=20u64",f"={rows}u64"),("=30u64",f"={columns}u64")):
        source=source.replace(old,new)
    if norm_rows!=rows:
        old=f"[a[i,k] * a[i,k] | i <- 1u64..={rows}u64]"
        assert source.count(old)==1
        source=source.replace(old,f"[a[i,k] * a[i,k] | i <- 1u64..={norm_rows}u64]")
    src=folder/"gram.mec"
    src.write_text(source)
    args={"m":{"u64":rows},"n":{"u64":6},
          "A":{"shape":[rows,columns],"values":[2.0 if r==c else (1+r+c)/512 for r in range(rows) for c in range(columns)]},
          "R":{"shape":[columns,columns],"values":[0.0]*(columns*columns)},
          "Q":{"shape":[rows,columns],"values":[0.0]*(rows*columns)}}
    packet=folder/"inputs.json"
    write(packet,args)
    arms={}
    for role,compiler in (("A",BASE_DRIVER),("B",HERE/"compiler")):
        arms[role]={}
        for form in ("original","decoded"):
            obj=folder/f"{role}-{form}.o"
            mode="emit-compact" if form=="original" else "emit-compact-decoded"
            with (folder/f"{role}-{form}.log").open("wb") as log:
                subprocess.run([compiler,src,packet,"0",mode+"="+str(obj)],stdout=log,stderr=subprocess.STDOUT,check=True)
            meta=read(obj.with_suffix(".metadata.json"))
            phase,=meta["numeric_phases"]
            assert phase["private_map_phase"]["register_projection"],(label,role,form)
            assert phase["ordered_folds"][0]["maximum_terms"]==norm_rows
            arms[role][form]=sha(obj)
    assert arms["A"]==arms["B"],(label,arms)
    reports[label]=arms
write(root/"receipt.json",reports)
print("Both compilers emit byte-identical Objects for the 33-row and partial-column folds.")
