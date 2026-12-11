//! Bind the scoped history provider and each ordinary fill fallback.
use super::{Operand, fixed_replay::{callback, callback_with_params, direct_signature}};
use super::super::production_marks::{self, Role};
use cranelift_codegen::ir;
use cranelift_module::{FuncId, FunctionDeclaration, Linkage, ModuleDeclarations};

const FILL: &str = "mech_compact_sliding_history_fill";
const SCOPE: &str = "mech_compact_with_sliding_history";
const PREPARED_SCOPE: &str = "mech_compact_with_prepared_matches";

#[derive(Clone)]
pub(super) struct Launch {
    pub entry: FuncId,
    pub fill: FuncId,
    pub queries: Option<[FuncId; 2]>,
    pub data: Operand,
    pub length: Operand,
}

pub(super) struct Replay {
    pub target: FuncId,
    pub address: ir::Inst,
    pub worker_addresses: Vec<(ir::Inst, FuncId)>,
    pub launch: Option<Launch>,
}

pub(super) fn is_provider(decl: &FunctionDeclaration) -> bool {
    decl.linkage == Linkage::Import && matches!(decl.name.as_deref(), Some(FILL | SCOPE | PREPARED_SCOPE))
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
            Some(Replay { target, address, worker_addresses: Vec::new(), launch: None })
        }
        SCOPE | PREPARED_SCOPE => {
            if marker != Role::AdapterCall.marker(0) {
                return None;
            }
            let prepared = decl.name.as_deref() == Some(PREPARED_SCOPE);
            direct_signature(f, decl, call, if prepared { 9 } else { 7 })?;
            let [_, _, _, entry, fill, extra @ .., data, length] = f.dfg.inst_args(call) else { return None };
            let (address, entry) = callback(f, declarations, *entry, call)?;
            let (fill_address, fill) = callback(f, declarations, *fill, call)?;
            let mut worker_addresses = vec![(fill_address, fill)];
            let queries = match extra {
                [primary, lazy] if prepared => {
                    let primary = callback_with_params(f, declarations, *primary, call, 2)?;
                    let lazy = callback_with_params(f, declarations, *lazy, call, 2)?;
                    worker_addresses.extend([primary, lazy]);
                    Some([primary.1, lazy.1])
                }
                [] if !prepared => None,
                _ => return None,
            };
            Some(Replay {
                target: entry,
                address,
                worker_addresses,
                launch: Some(Launch {
                    entry,
                    fill,
                    queries,
                    data: Operand::selected(f, *data)?,
                    length: Operand::selected(f, *length)?,
                }),
            })
        }
        _ => None,
    }
}
