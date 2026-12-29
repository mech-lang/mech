"""Prove the lower bound on the first-parent PolyBench history without timing."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent
REPO = "./mech"
git = lambda *args: subprocess.check_output(["git","-C",REPO,*args],text=True)
START = git("rev-parse","58c085a5e5").strip()
TRANSPOSE = git("rev-parse","ac6341fd69").strip()
PARENT = git("rev-parse",TRANSPOSE+"^").strip()
NEXT = git("rev-parse","5dbbe82d34").strip()
END = git("rev-parse","38373ecb6e").strip()
assert git("rev-parse",NEXT+"^").strip()==TRANSPOSE
paths = {
    "compact_recipes":"hosts/gpu/src/native_artifact/program/compact/recipes.rs",
    "compact_emitter":"hosts/gpu/src/native_artifact/program/compact/emit.rs",
    "compact_matrix_lowering":"hosts/gpu/src/native_artifact/program/compact/numeric_matrices.rs",
}
revisions = [
    START,
    *git("rev-list","--reverse","--first-parent",f"{START}..{PARENT}").splitlines(),
    TRANSPOSE,NEXT,
]
queries = "".join(f"{ref}:{path}\n" for ref in revisions for path in paths.values())
lines = subprocess.check_output(["git","-C",REPO,"cat-file","--batch-check"],input=queries,text=True).splitlines()
assert len(lines)==len(revisions)*len(paths)
rec = {}
for i,ref in enumerate(revisions):
    subset = lines[i*len(paths):(i+1)*len(paths)]
    rec[ref] = {key: (None if row.endswith(" missing") else row.split()[0])
                for key,row in zip(paths,subset,strict=True)}
pre = [rec[x] for x in revisions[:-2]]
assert all(row["compact_matrix_lowering"] is None for row in pre)
seen = {row["compact_recipes"] for row in pre}
recipes = [git("show",oid).replace("pub(super)","pub(in crate::native_artifact)") for oid in seen]
assert len(set(recipes))==1 and "MatrixTranspose" not in recipes[0]
assert "primitive => Recipe::Pending(primitive)" in recipes[0]
for blob in {row["compact_emitter"] for row in pre}:
    assert "compact source operation has no executable implementation" in git("show",blob)
assert not git("log","--first-parent","--format=%H","-G","MatrixTranspose|Operation::Transpose|fn .*transpose",
               f"{START}..{PARENT}","--","hosts/gpu/src/native_artifact/program/compact").strip()
intro=git("show",f"{TRANSPOSE}:{paths['compact_matrix_lowering']}")
assert "f64_matrix_transpose()" in intro
before=Path("./scratch/holdout/transfer/profiling-baseline")
diagnostics=json.loads((before/"compile.json").read_text())
assert "MatrixTranspose" in diagnostics["fft"]["detail"]
qualification=json.loads((ROOT/"qualification"/TRANSPOSE/"qualification.json").read_text())
assert qualification["correct_native"]==5 and "MatrixCellAccess" in qualification["cases"]["viterbi"]["detail"]
assert "floating indexed equality" in qualification["cases"]["md"]["detail"]

report = {
    "search_scope":"First-parent PolyBench history from its recorded starting compiler to the published final compiler",
    "start":START,"excluded_through":PARENT,"first_compact_transpose":TRANSPOSE,
    "next_candidate":NEXT,"frozen_final":END,
    "number_of_pre_transpose_revisions":len(pre),
    "evidence":[
        "All pre-transpose compiler revisions use the same compact operation recipes up to visibility.",
        "Those recipes leave transpose pending and the compact emitter rejects pending operations.",
        "The unchanged FFT port was rejected for MatrixTranspose by the initial compiler.",
        "The first revision with a compact transpose lowering qualified five cases.",
        "The immediately following compiler revision was selected for qualification before any timing.",
    ],
    "pre_transpose_recipe_blobs":dict(Counter(row["compact_recipes"] for row in pre)),
    "port_sha256":hashlib.sha256(Path("./scratch/holdout/cases/fft/main.mec").read_bytes()).hexdigest(),
    "revisions":rec,
}
(ROOT/"history-audit.json").write_text(json.dumps(report,indent=2)+"\n")
print(len(pre),"revisions ruled out by missing compact transpose; next candidate",NEXT,flush=True)
