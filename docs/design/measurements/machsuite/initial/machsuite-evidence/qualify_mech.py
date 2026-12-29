"""Compile and qualify the seven Mech ports using the frozen native Object ABI."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
from struct import pack, unpack
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
ARCHIVED = Path("./scratch/polybench-pr1000-target/release/examples/polybench_qualification-d132ef3d729b0858")
ARCHIVED_SHA = "0a7fedf07b8dcff419938dae70aa8781852cb5cbf7ffb396e377e521449f7c89"
FROZEN = ROOT / "frozen-source"
ENV = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}

def load(path):
    return json.loads(path.read_text())

def save(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False)+"\n")

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def record(command, cwd, label, timeout=120):
    try:
        proc = subprocess.run(command,cwd=cwd,env=ENV,text=True,capture_output=True,timeout=timeout)
    except subprocess.TimeoutExpired as exc:
        def decoded(value):
            return value.decode("utf-8",errors="replace") if isinstance(value,bytes) else value or ""
        (cwd/(label+".stdout")).write_text(decoded(exc.stdout))
        (cwd/(label+".stderr")).write_text(decoded(exc.stderr)+f"\nTimed out after {timeout}s\n")
        return 124, "", f"Timed out after {timeout}s"
    (cwd/(label+".stdout")).write_text(proc.stdout)
    (cwd/(label+".stderr")).write_text(proc.stderr)
    return proc.returncode,proc.stdout,proc.stderr

def explain(returncode, out, err):
    try:
        return json.loads(out.splitlines()[-1])["error"]
    except (IndexError, KeyError, json.JSONDecodeError):
        return err[-1800:].strip() or f"process exited with status {returncode}"

def compact_module():
    path=FROZEN/"scripts/qualify-polybench-compact-call.py"
    spec = importlib.util.spec_from_file_location("polybench_compact",path)
    mod=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod

# The caller packs each array at its native element width inside aligned backing.
KINDS = {
    "f64": ("d", "F64", 8, False, True),
    "u8": ("B", "U8", 1, False, False),
    "i8": ("b", "I8", 1, True, False),
    "i32": ("i", "I32", 4, True, False),
    "u64": ("Q", "U64", 8, False, False),
    "i64": ("q", "I64", 8, True, False),
}

def words(raw):
    return unpack("<"+"Q"*((len(raw)+7)//8), raw.ljust((len(raw)+7)&~7,b"\0"))

def literal(sequence):
    return "&[" + ", ".join(f"{word:#018x}" for word in sequence) + "]"

def data_kind(kind, dtype):
    pattern, rust, width, signed, float_type = KINDS[dtype]
    assert kind["scalar_bytes"]==width and kind["float"]==float_type
    assert float_type or kind["signed"]==signed
    return pattern, rust

def scalar_dtype(kind):
    for _, rust, width, signed, float_type in KINDS.values():
        if width==kind["scalar_bytes"] and float_type==kind["float"] and (float_type or signed==kind["signed"]):
            return rust
    raise ValueError(kind)

def packet_source(fixture, metadata):
    matrices=[]
    scalars=[]
    for port in metadata["inputs"]:
        name=bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode()
        value=fixture["inputs"][name]
        offset=port["input_offset"]
        descriptor=port["type"]["kind"]
        if "shape" in value:
            rows, columns=value["shape"]
            assert rows*columns == len(value["values"]) and port["type"]["words"]==6
            dtype=value.get("element","f64")
            fmt,_=data_kind(descriptor["array_element"]["kind"],dtype)
            raw=pack("<"+fmt*len(value["values"]),*value["values"])
            matrices.append(f"({offset},{rows},{columns},{literal(words(raw))})")
        else:
            data_kind(descriptor,"u64")
            scalars.append(f"({offset},{value['u64']})")
    if "borrowed_f64_inputs" in metadata or "borrowed_f64_packet" in metadata:
        assert not scalars and all(v.get("element","f64")=="f64" for v in fixture["inputs"].values())
    expected=fixture["expected"]
    shapes=iter(fixture["shapes"])
    output_offset=sum(ty["words"] for ty in metadata["output_types"][:-1])
    outputs=[]
    def visit(ty, at):
        kind=ty["kind"]
        if "product" in kind:
            for field in kind["product"]:
                visit(field["type"], at+field["offset"])
        elif "array_element" in kind:
            rows,columns=next(shapes)
            assert ty["words"]==6
            element=scalar_dtype(kind["array_element"]["kind"])
            outputs.append(f"Output::Matrix({at},{rows},{columns},Element::{element})")
        else:
            assert ty["words"]==1
            outputs.append(f"Output::{scalar_dtype(kind)}({at})")
    visit(metadata["output_types"][-1],output_offset)
    assert next(shapes,None) is None
    return "\n".join([
        f"const INPUT_WORDS: usize = {metadata['input_words']};",
        f"const OUTPUT_WORDS: usize = {metadata['output_words']};",
        "const SCALARS: &[(usize,u64)] = &["+",".join(scalars)+"];",
        "const MATRICES: &[(usize,u64,u64,&[u64])] = &["+",".join(matrices)+"];",
        "const OUTPUTS: &[Output] = &["+",".join(outputs)+"];",
        f"const EXPECTED: &[u64] = {literal(words(pack('<'+'d'*len(expected),*expected)))};",
        "",
    ])

def worker_source():
    c=FROZEN/"scripts/polybench_compact/worker.rs"
    raw=c.read_text()
    raw=raw.replace("enum Output {","""#[derive(Clone, Copy)]
enum Element { F64, U64, U8, I8, I32, I64 }
enum Output {""")
    raw=raw.replace("Matrix(usize, usize, usize),","Matrix(usize, usize, usize, Element),")
    raw=raw.replace("let count = original.len() as u64;", "let count = rows * columns;")
    raw=raw.replace("Output::Matrix(offset, expected_rows, expected_columns) => {",
                    "Output::Matrix(offset, expected_rows, expected_columns, element) => {")
    old="""                    let cells = unsafe { slice::from_raw_parts(data as *const u64, length as usize) };
                    for &word in cells {
                        check_value(expected_values, &mut at, f64::from_bits(word), &mut max_error);
                        println!("word {word:016x}");
                    }"""
    new="""                    for index in 0..length as usize {
                        let value = unsafe {
                            match element {
                                Element::F64 => (data as *const f64).add(index).read_unaligned(),
                                Element::U64 => (data as *const u64).add(index).read_unaligned() as f64,
                                Element::U8 => (data as *const u8).add(index).read() as f64,
                                Element::I8 => (data as *const i8).add(index).read() as f64,
                                Element::I32 => (data as *const i32).add(index).read_unaligned() as f64,
                                Element::I64 => (data as *const i64).add(index).read_unaligned() as f64,
                            }
                        };
                        if !matches!(element, Element::F64) {
                            assert_eq!(value, f64::from_bits(expected_values[at]), "integer live-out {at}");
                        }
                        check_value(expected_values, &mut at, value, &mut max_error);
                        println!("word {:016x}", value.to_bits());
                    }"""
    assert raw.count(old)==1
    return raw.replace(old,new)

def build_and_check(case, tool, compact):
    fixture=load(case/"typed-fixture.json")
    code, out, err = record([str(tool),"main.mec","typed-inputs.json","0","emit-compact=entry.o"],
                           case,"emit-original")
    try:
        emit_status = json.loads(out.splitlines()[-1]).get("status")
    except (IndexError, json.JSONDecodeError):
        emit_status = None
    if code or emit_status != "ok":
        return dict(status="Mech compile failed",detail=explain(code,out,err))
    obj=case/"entry.o"
    metadata=load(case/"entry.metadata.json")
    assert metadata["object_sha256"]==digest(obj)
    try:
        (case/"packets.rs").write_text(packet_source(fixture,metadata))
    except (AssertionError,ValueError,KeyError,StopIteration) as e:
        return dict(status="Host ABI qualification failed",detail=repr(e))
    (case/"main.rs").write_text(worker_source())
    shutil.copytree(FROZEN/"hosts/gpu/src/native_artifact/compact_runtime",case/"compact_runtime",
                    dirs_exist_ok=True)
    command=compact.compact_runtime_link(
        ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C",
         "link-arg=entry.o","main.rs","-o","mech-entry"],
        obj)
    save(case/"mech-link.json",command)
    code,out,err=record(command,case,"mech-link")
    if code:
        return dict(status="Mech Object link failed",detail=explain(code,out,err))
    code,out,err=record(["./mech-entry","check"],case,"mech-check")
    if code:
        return dict(status="Mech execution or output check failed",detail=explain(code,out,err))
    calls=compact.validation(out,len(fixture["expected"]),False)
    assert calls["actual"]["shapes"]==fixture["shapes"]
    assert calls["actual"]["liveout_sha256"]==calls["warm"]["liveout_sha256"]
    return dict(status="qualified",object_sha256=digest(obj),binary_sha256=digest(case/"mech-entry"),
                output_sha256=calls["actual"]["liveout_sha256"],
                max_absolute_error=calls["actual"]["max_absolute_error"])

def compile_all(args):
    compiler = ROOT/"frozen-target/release/examples/machsuite_input_adapter"
    archived_available = ARCHIVED.is_file()
    if archived_available:
        assert digest(ARCHIVED)==ARCHIVED_SHA
    assert compiler.is_file() or (archived_available and args==["--archived-fft-only"])
    if args:
        names=["fft"]
    else:
        names=list(load(ROOT/"c-qualification.json"))
    compact=compact_module()
    def go(name):
        test=ROOT/"cases"/name
        driver=ARCHIVED if name=="fft" and archived_available else compiler
        result=build_and_check(test,driver,compact)
        print(name,result["status"],result.get("detail","")[:290],flush=True)
        return name,dict(mech_driver_sha256=digest(driver),**result)
    with ThreadPoolExecutor(max_workers=3) as executor:
        saved=dict(executor.map(go,names))
    save(ROOT/("fft-qualification.json" if args else "mech-qualification.json"),saved)

if __name__=="__main__":
    compile_all(sys.argv[1:])
