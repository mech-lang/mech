//! Bind the scoped history provider and each ordinary fill fallback.
use super::{Operand, fixed_replay::{callback, direct_signature}};
use super::super::production_marks::{self, Role};
use cranelift_codegen::ir;
use cranelift_module::{FuncId, FunctionDeclaration, Linkage, ModuleDeclarations};

const FILL: &str = "mech_compact_sliding_history_fill";
const SCOPE: &str = "mech_compact_with_sliding_history";

#[derive(Clone)]
pub(super) struct Launch {
    pub entry: FuncId,
    pub fill: FuncId,
    pub data: Operand,
    pub length: Operand,
}

pub(super) struct Replay {
    pub target: FuncId,
    pub address: ir::Inst,
    pub worker_address: Option<ir::Inst>,
    pub launch: Option<Launch>,
}

pub(super) fn is_provider(decl: &FunctionDeclaration) -> bool {
    decl.linkage == Linkage::Import && matches!(decl.name.as_deref(), Some(FILL | SCOPE))
}

pub(super) fn bind(
    f: &ir::Function,
    declarations: &ModuleDeclarations,
    provider: FuncId,
    call: ir::Inst,
) -> Option<Replay> {
    let decl = declarations.get_function_decl(provider);
    if !is_provider(decl) {
        return None;
    }
    let marker = f.srcloc(call).bits();
    match decl.name.as_deref()? {
        FILL => {
            production_marks::outline_header(marker)?;
            direct_signature(f, decl, call, 4)?;
            let &[_, _, _, target] = f.dfg.inst_args(call) else { return None };
            let (address, target) = callback(f, declarations, target, call)?;
            Some(Replay { target, address, worker_address: None, launch: None })
        }
        SCOPE => {
            if marker != Role::AdapterCall.marker(0) {
                return None;
            }
            direct_signature(f, decl, call, 7)?;
            let &[_, _, _, entry, fill, data, length] = f.dfg.inst_args(call) else {
                return None;
            };
            let (address, entry) = callback(f, declarations, entry, call)?;
            let (worker_address, fill) = callback(f, declarations, fill, call)?;
            Some(Replay {
                target: entry,
                address,
                worker_address: Some(worker_address),
                launch: Some(Launch {
                    entry,
                    fill,
                    data: Operand::selected(f, data)?,
                    length: Operand::selected(f, length)?,
                }),
            })
        }
        _ => None,
    }
}
