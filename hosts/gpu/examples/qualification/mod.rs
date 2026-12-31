//! The drivers request an arithmetic mode. The public compiler owns
//! source checking, linking, specialization and artifact construction.
use mech_engine::ProgramArtifact;
pub(super) fn arguments(mut args: Vec<String>) -> Result<(Vec<String>, bool), String> {
    let mut ieee = false;
    if args
        .get(1)
        .is_some_and(|flag| flag == "--float-intermediates")
    {
        ieee = match args.get(2).map(String::as_str) {
            Some("ieee") => true,
            Some("checked") => false,
            _ => return Err("expected --float-intermediates checked or ieee".into()),
        };
        args.drain(1..3);
    }
    Ok((args, ieee))
}

pub(super) fn source_artifact(
    ieee: bool,
    source: &str,
    catalog: std::sync::Arc<mech_core::FunctionCatalog>,
) -> Result<ProgramArtifact, String> {
    mech_runtime::RuntimeBuilder::new()
        .function_catalog(catalog)
        .build_compiler()
        .map_err(|error| format!("compiler: {error:?}"))?
        .with_ieee_intermediates(ieee)
        .compile_source_artifact(source)
        .map(|product| product.into_artifact())
        .map_err(|error| format!("source: {error:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_and_ieee_modes_keep_user_requirements() {
        for mode in ["checked", "ieee"] {
            let (args, ieee) = arguments(
                ["qualify", "--float-intermediates", mode, "a.mec"]
                    .map(String::from)
                    .to_vec(),
            )
            .unwrap();
            assert_eq!(args, ["qualify", "a.mec"]);
            assert_eq!(ieee, mode == "ieee");
            let source = "f(x<u64 ~ :fixed>) => <u64> := x.\n~counter<u64> := 1\n~> tick { counter += 1u64 }\nanswer := f(counter)\nanswer";
            let error = source_artifact(ieee, source, mech_stdlib::source_catalog()).unwrap_err();
            assert!(
                error.contains(":fixed") && error.contains(":on(tick)"),
                "{error}"
            );
            source_artifact(
                ieee,
                &source.replace("f(counter)", "f(3u64)"),
                mech_stdlib::source_catalog(),
            )
            .unwrap();
        }
    }

    #[test]
    fn structural_fields_do_not_authorize_implicit_nominal_construction() {
        let source = "<factors> := <{gain<f64>}>\nread(x<factors>) => <f64> := x.gain.\nvalue := read({gain: 2.0})\n";
        let catalog = mech_stdlib::source_catalog();
        source_artifact(false, source, catalog.clone()).unwrap();
        let nominal = source.replacen(":=", "::=", 1);
        let error = source_artifact(false, &nominal, catalog)
            .err()
            .expect("nominal check");
        assert!(error.contains("explicit constructor"), "{error}");
    }

    #[test]
    fn symbolic_extents_are_checked_before_artifact_generation() {
        let catalog = mech_stdlib::source_catalog();
        let valid = "scale(x<[f64]:1,*n>) => <[f64]:1,n> := x * 2.\nrow := scale([1 2 3])\n";
        source_artifact(false, valid, catalog.clone()).unwrap();
        let bad =
            "pair(x<[f64]:1,*n>, y<[f64]:1,n>) => <f64> := 0.\ntotal := pair([1 2 3], [1 2])\n";
        let error = source_artifact(false, bad, catalog)
            .err()
            .expect("shape check");
        assert!(error.contains("shape mismatch"), "{error}");
    }

    #[test]
    fn unit_conversion_uses_the_linked_frontend() {
        let catalog = mech_stdlib::source_catalog();
        let source = "x<ft> := 3\ny<m> := x";
        source_artifact(false, source, catalog).unwrap();
    }

    #[test]
    fn plain_fp32_arrays_keep_their_input() {
        let artifact =
            source_artifact(false, "a := A<[f32]:1,_>\na", mech_stdlib::source_catalog()).unwrap();
        let [port] = artifact.inputs() else {
            panic!("expected one matrix input")
        };
        let ty = artifact.schemas().get(port.schema).unwrap();
        assert!(matches!(
            ty.body(),
            mech_core::SchemaBody::Matrix { element, .. }
                if element.as_ref() == &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W32)
        ));
    }
}
