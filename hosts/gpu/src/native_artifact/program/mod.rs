//! Canonical managed-program owners.
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod compiled_module;
#[cfg(feature = "canonical-native-program-runtime")]
mod packed_liveness;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod prepare;
pub(in crate::native_artifact) mod protocol;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod application;
#[cfg(feature = "canonical-native-program")]
mod compilation;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compilation_report;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compiler;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod image;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod limits;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod linked;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod runtime;

#[cfg(feature = "canonical-native")]
pub(in crate::native_artifact) mod codegen;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compact;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod compact_invocation;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod thin;

/// Dropping a row extent is a view only when both output axes are
/// independent and unrestricted. Validate the selected signature against
/// the artifact values before either native lowering reuses storage.
#[cfg(feature = "canonical-native-program")]
fn opens_row(
    template: &mech_engine::native_artifact::NativeProgramLibraryTemplate,
    source: &mech_core::Schema,
    target: &mech_core::Schema,
) -> bool {
    use mech_core::{DimensionExpr as D, DimensionLifetime, SchemaBody as Body};
    use mech_engine::native_artifact::NativeCollectionPrimitive;
    let (
        Body::Matrix {
            element: a,
            dimensions: rows,
        },
        Body::Matrix {
            element: b,
            dimensions: axes,
        },
    ) = (source.body(), target.body())
    else {
        return false;
    };
    template.primitive() == NativeCollectionPrimitive::MatrixConversion
        && template.inputs() == std::slice::from_ref(source)
        && template.output() == target
        && a == b
        && matches!(rows.as_ref(), [D::Constant(1), _])
        && matches!(axes.as_ref(), [D::Parameter(m), D::Parameter(n)] if m != n)
        && target.dimension_parameters().len() == 2
        && target.dimension_parameters().iter().all(|axis| {
            axis.lifetime() == DimensionLifetime::Turn
                && axis.lower_bound() == &D::Constant(0)
                && axis.upper_bound().is_none()
        })
}
