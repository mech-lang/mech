"""Measure actual allocation requests for the same qualified A and B Objects."""
import shutil
from common import *

profile = SCRATCH/"shared-matvec-output-cost"
report = {}
for role, root in (("A","baseline-rebound"),("B","qualified")):
    checked = read(HERE/root/"arm/arm.json")
    for case in ("bicg","mvt"):
        forms = checked["inventory"]["cases"][case]
        folders = (HERE/root/"entry"/case/"original", HERE/"allocation-census"/role/case)
        source, output = folders
        output.mkdir(parents=True)
        for file in ("entry.o","entry.metadata.json","packets.rs"):
            shutil.copy2(source/file,output/file)
        shutil.copytree(source/"compact_runtime",output/"compact_runtime")
        shutil.copy2(profile/"profile-worker.rs",output/"main.rs")
        subprocess.run(["clang","-O2","-c",profile/"sampler.c","-o","sampler.o"],cwd=output,check=True)
        subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
                        "-C","link-arg=sampler.o","-C","link-arg=entry.o","--cfg","allocation_census",
                        "main.rs","-o","census"],cwd=output,check=True)
        assert sha(output/"entry.o")==forms["original"]["object"]["sha256"]
        result=subprocess.check_output([output/"census","0","0","1"],text=True,cwd=output)
        (output/"census.stdout").write_text(result)
        records=[line.split() for line in result.splitlines()]
        assert [int(v) for v in records[0][1:]]==[2,640,640]
        spans={tag:[int(words[1]) for words in records if words[0]==tag] for tag in ("allocation","release")}
        assert sorted(spans["allocation"])==sorted(spans["release"])
        if role=="A":
            assert 21504 in spans["allocation"] and len(spans["allocation"])==3
        else:
            assert 21504 not in spans["allocation"] and len(spans["allocation"])==2
        report.setdefault(case,{})[role]={"object_sha256":sha(output/"entry.o"),
            "system_allocation_bytes":spans["allocation"],"system_release_bytes":spans["release"],
            "sum_of_physical_allocation_requests":sum(spans["allocation"]),
            "logical_requests":2,"logical_payload_bytes":640}
write(HERE/"physical.json",report)
print(json.dumps(report,indent=2))
