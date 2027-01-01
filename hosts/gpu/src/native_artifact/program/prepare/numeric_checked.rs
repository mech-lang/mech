//! A selected finite check preserves the exact two-axis schema. Each caller
//! separately proves the path, ownership and allowed uses of its operand.
use mech_core::SchemaBody;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
    NativeMatchValue as Value, NativeProgramFacts as Facts, NativeScalarKind,
};

pub(super) fn kind(body: &SchemaBody) -> Option<NativeScalarKind> {
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = body
    else {
        return None;
    };
    (dimensions.len() == 2)
        .then(|| NativeScalarKind::from_schema_body(element))
        .flatten()
}

pub(super) fn finite_result(
    facts: &Facts<'_>,
    raw: Value,
    site: u32,
    accepts: impl FnOnce(Value) -> bool,
) -> Option<Value> {
    let plan = facts.plan();
    let schema = plan.values().get(raw.get() as usize)?.definition();
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks().get(site as usize)?.action()
    else {
        return None;
    };
    let [input] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != Primitive::MatrixRequireFinite
        || !accepts(*input)
        || kind(schema.body())? != NativeScalarKind::F64
        || template.inputs() != std::slice::from_ref(schema)
        || template.output() != schema
        || plan.values().get(input.get() as usize)?.definition() != schema
        || plan.values().get(output.get() as usize)?.definition() != schema
        || facts.definition_sites(raw.get()).ok()?.len() != 1
        || !matches!(facts.definition_sites(output.get()).ok()?, [def] if def.site() == Some(site))
        || raw == *output
    {
        return None;
    }
    Some(*output)
}
