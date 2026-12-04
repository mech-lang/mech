"""Force the paired allocation to fail once in the same qualified Objects."""
import shutil
from common import *

pair_query = """
pub unsafe fn diagnostic_owner_is_paired(owner: u64) -> bool {
    unsafe {
        matches!((*(owner as *const Owner)).alignment_and_mapping,
                 17 | 18)
    }
}
"""
runtime = '''\nuse std::sync::atomic::{AtomicBool, Ordering as DiagnosticOrder};\n
static DIAGNOSTIC_PAIR_DENIAL: AtomicBool = AtomicBool::new(false);

pub fn diagnostic_deny_pair() {
    DIAGNOSTIC_PAIR_DENIAL.store(true, DiagnosticOrder::Relaxed);
}

pub fn diagnostic_pair_denied() -> bool {
    !DIAGNOSTIC_PAIR_DENIAL.load(DiagnosticOrder::Relaxed)
}
'''
checks = {}
for case in ("bicg", "mvt"):
    for form in ("original", "decoded"):
        source = HERE/"edge-candidate"/case/form
        output = HERE/"denial-validated"/case/form
        output.mkdir(parents=True)
        for file in ("entry.o","layout.rs"):
            shutil.copy2(source/file,output/file)
        shutil.copytree(source/"compact_runtime",output/"compact_runtime")
        mod=output/"compact_runtime/mod.rs"
        mod.write_text(mod.read_text()+"\npub use f64_output_pair::{diagnostic_deny_pair, diagnostic_pair_denied};\n"+pair_query)
        pair=output/"compact_runtime/f64_output_pair.rs"
        native=pair.read_text()
        anchor="    match OutputPair::allocate(unsafe { &mut *context }, [first, second]) {"
        assert native.count(anchor)==1
        native=native.replace(anchor,'''    if DIAGNOSTIC_PAIR_DENIAL.swap(false, DiagnosticOrder::Relaxed) {
        return ALLOCATION;
    }
'''+anchor)
        pair.write_text(native+runtime)
        host=(source/"main.rs").read_text().replace("        let status = unsafe {", '''        if label == "denied" { compact_runtime::diagnostic_deny_pair(); }
        let status = unsafe {''')
        host=host.replace("        assert_eq!(before, loans);",'''        if label == "denied" { assert!(compact_runtime::diagnostic_pair_denied()); }
        assert_eq!(before, loans);''')
        host=host.replace('        assert_eq!(before, loans);',
            '        assert_eq!(before, loans);\n'
            '        assert_eq!(status.status, 0);\n'
            '        for owner in [output[5], output[11]] {\n'
            '            assert_ne!(owner, 0);\n'
            '            assert_eq!(unsafe { compact_runtime::diagnostic_owner_is_paired(owner) }, label == "retry");\n'
            '        }\n')
        (output/"main.rs").write_text(host)
        subprocess.run(["rustc","--edition=2024","--cfg",'feature="compact-native-paired-outputs"',"-C","opt-level=3","-C","panic=abort",
                        "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=output,check=True)
        base, = [line.split(" ",1)[1] for line in (source/"system.stdin").read_text().splitlines()
                 if line.startswith("exact-six-column-tail ")]
        packet = "".join(label + " " + base + "\n" for label in ("denied", "retry"))
        (output/"call.stdin").write_text(packet)
        stdout=subprocess.check_output([output/"worker"],cwd=output,input=packet,text=True)
        (output/"call.stdout").write_text(stdout)
        received = {label:[] for label in ("denied","retry")}
        requests = {}
        for line in stdout.splitlines():
            key,label,*words=line.split()
            if key=="storage":
                requests[label]=int(words[0])
            else:
                received[label].append([key,*words])
        assert received["denied"] == received["retry"]
        assert received["denied"][0] == ["status","0","0"]
        assert len(received["denied"]) == 3
        assert requests["denied"] >= requests["retry"] == 2, requests
        checks[f"{case}/{form}"]={"object_sha256":sha(output/"entry.o"),
                    "stdout_sha256":sha(output/"call.stdout"),"payload_requests":requests,"pair_owner_before_retry":False,"pair_owner_after_retry":True}
write(HERE/"denial.json",checks)
print(checks)
