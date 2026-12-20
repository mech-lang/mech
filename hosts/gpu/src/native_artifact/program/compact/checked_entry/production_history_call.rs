//! Bind the scoped history provider and each ordinary fill fallback.
use super::{Operand, fixed_replay::{callback, callback_with_params, callback_with_abi, direct_signature}};
use super::super::production_marks::{self, Role};
use cranelift_codegen::ir;
use cranelift_module::{FuncId, FunctionDeclaration, Linkage, ModuleDeclarations};

const FILL: &str = "mech_compact_sliding_history_fill";
const SCOPE: &str = "mech_compact_with_sliding_history_v2";
const PREPARED_SCOPE: &str = "mech_compact_with_prepared_matches_v5";

#[derive(Clone)]
pub(super) struct Launch {
    pub entry: FuncId,
    pub fill: FuncId,
    pub queries: Option<[FuncId; 3]>,
    pub table: Option<u32>,
    pub layout: Operand,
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
            direct_signature(f, decl, call, if prepared { 12 } else { 8 })?;
            let [_, _, _, entry, fill, extra @ .., layout, data, length] = f.dfg.inst_args(call) else { return None };
            let (address, entry) = callback(f, declarations, *entry, call)?;
            let (fill_address, fill) = callback(f, declarations, *fill, call)?;
            let mut worker_addresses = vec![(fill_address, fill)];
            let (queries, table) = match extra {
                [primary, lazy, sample, data] if prepared => {
                    let Operand::StaticAddress(global) = Operand::selected(f, *data)? else { return None };
                    let ir::GlobalValueData::Symbol {
                        name: ir::ExternalName::User(name), offset, tls: false, ..
                    } = f.global_values[global] else { return None };
                    let name = &f.params.user_named_funcs()[name];
                    if name.namespace != 1 || i64::from(offset) != 0 {
                        return None;
                    }
                    let primary = callback_with_params(f, declarations, *primary, call, 2)?;
                    let lazy = callback_with_params(f, declarations, *lazy, call, 2)?;
                    let sample = callback_with_abi(f, declarations, *sample, call, 2, 1)?;
                    worker_addresses.extend([primary, lazy, sample]);
                    (Some([primary.1, lazy.1, sample.1]), Some(name.index))
                }
                [] if !prepared => (None, None),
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
                    table,
                    layout: Operand::selected(f, *layout)?,
                    data: Operand::selected(f, *data)?,
                    length: Operand::selected(f, *length)?,
                }),
            })
        }
        _ => None,
    }
}
