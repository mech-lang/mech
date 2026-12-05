from pathlib import Path
import subprocess

here=Path(__file__).resolve().parent
repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo).decode().strip()=='c5ccf4b65f73236c15609f18391fdbacc5a412f1'
assert subprocess.check_output(['git','diff','--binary'],cwd=repo)==(here.parent/'terminal-pair-finalization/measured.patch').read_bytes()
root=repo/'hosts/gpu/src/native_artifact'


def change(path, old, new):
    s=path.read_text()
    assert s.count(old)==1,(path,old)
    path.write_text(s.replace(old,new))


change(root/'program/compact/arrays.rs','module, "mech_compact_allocate_terminal_f64_output_pair", 3, 1,',
       'module, "mech_compact_allocate_owned_inline_f64_output_pair", 3, 1,')
change(root/'program/compact/object.rs','\n                | "mech_compact_allocate_terminal_f64_output_pair"','')
path=root/'compact_runtime/f64_output_pair.rs'
s=path.read_text()
a=s.index('/// Reserve the two terminal product results for an invocation-aware consumer.')
b=s.index('/// Closing a complete invocation can retire its two inline owners together.',a)
s=s[:a]+s[b:]
s=s.replace('mech_compact_allocate_terminal_f64_output_pair(', 'mech_compact_allocate_owned_inline_f64_output_pair(')
path.write_text(s)
path=root/'program/compact/shared_products.rs'
change(path,'pub(in crate::native_artifact::program::compact) const REPLAY: &str =\n    "mech_compact_shared_product_replay";', '''pub(in crate::native_artifact::program::compact) const REPLAY: &str =
    "mech_compact_shared_product_replay";
const TERMINAL_PAIR: &str = "mech_compact_terminal_f64_pair_lifetime_v1";

pub(in crate::native_artifact::program::compact) fn define_terminal_pair_lifetime<M: Module>(
    module: &mut M,
) -> Result<(), NativeCompileError> {
    let capability = module.declare_data(TERMINAL_PAIR, Linkage::Export, false, false).map_err(backend)?;
    let mut version = cranelift_module::DataDescription::new();
    version.define(vec![1].into_boxed_slice());
    module.define_data(capability, &version).map_err(backend)
}''')
change(path,'"output_backing":"one aligned backing with independent output owners and automatic inline placement when eligible"})',
    '"output_backing":"one aligned backing with independent output owners and automatic inline placement when eligible",\n            "terminal_pair_lifetime":TERMINAL_PAIR})')
path=root/'program/compact/emit.rs'
change(path,'''        let shared_product_report = shared_product_entry.map(|plan| plan.define(
''','''        if shared_products.is_some() {
            super::numeric_matrices::shared_products::define_terminal_pair_lifetime(module)?;
        }
        let shared_product_report = shared_product_entry.map(|plan| plan.define(
''')
path=repo/'scripts/qualify-polybench-compact-call.py'
change(path,'    terminal_pair = "mech_compact_allocate_terminal_f64_output_pair" in symbols\n','')
change(path,'    inline = inline_group or single or terminal_pair or bool(', '    inline = inline_group or single or bool(')
change(path,'''    if terminal_pair:
        pair.extend(["--cfg", 'feature="compact-native-terminal-pair"'])
    return pair


def compact_runtime_link(command, obj):
    return [command[0], *compact_runtime_flags(obj), *command[1:]]''','''    return pair


def compact_runtime_link(command, obj):
    flags = compact_runtime_flags(obj)
    if ("--cfg", "automatic_storage") in zip(command, command[1:]):
        exports = subprocess.check_output(["nm", "-g", obj], text=True).splitlines()
        if any(len(line.split()) == 3 and line.split()[-1].lstrip("_")
               == "mech_compact_terminal_f64_pair_lifetime_v1" for line in exports):
            flags.extend(["--cfg", 'feature="compact-native-terminal-pair"'])
    return [command[0], *flags, *command[1:]]''')
