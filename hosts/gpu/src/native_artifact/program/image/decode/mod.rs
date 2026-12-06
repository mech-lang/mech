//! Build-produced descriptor metadata. Encoding does not grant code authority.
use crate::native_artifact::program::image::NativeProgramDescriptor;
use mech_core::SchemaTable;
use serde::{Serialize, Serializer};

#[path = "../wire/mod.rs"]
pub(in crate::native_artifact::program::image::decode) mod wire;

#[cfg(test)]
pub(in crate::native_artifact::program::image) fn decode_compiled_for_test(
    verified: &super::binding::VerifiedObjectImage<'static>,
    catalog: &mech_core::FunctionCatalog,
) -> Result<NativeProgramDescriptor, String> {
    wire::decode_compiled_verified(verified, catalog)
}

pub(in crate::native_artifact::program::image) fn serialize_schemas<S: Serializer>(
    schemas: &SchemaTable,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(schemas.entries().map(|entry| entry.schema()))
}

/// The packed kernel does not call any generic operations or visit a CFG.
/// Restore only its shared resource schemas and the linked ABI/type identity.
#[cfg(feature = "canonical-native-program-host-runtime")]
pub(in crate::native_artifact) unsafe fn decode_compiled_grid_metadata(
    image: &'static [u8],
    binding: &'static [u8; super::binding::NATIVE_PROGRAM_IMAGE_BINDING_BYTES],
    identity: &'static [u8; super::identity::NATIVE_PROGRAM_LINK_IDENTITY_BYTES],
) -> Result<(mech_core::ProgramRevision, SchemaTable), String> {
    use mech_engine::native_artifact::{
        BuildOwnedImageReader, BuildOwnedImageRecord, decode_native_schema_record,
    };
    use serde::Deserialize;
    #[derive(Deserialize)]
    struct Image<'a> {
        format: &'a str,
        version: u32,
        #[serde(borrow)]
        descriptor: Descriptor<'a>,
    }
    #[derive(Deserialize)]
    struct Descriptor<'a> {
        plan: Plan,
        #[serde(borrow)]
        schemas: BuildOwnedImageRecord<'a>,
        stack: u64,
        code: u64,
        identity: [u8; 32],
    }
    #[derive(Deserialize)]
    struct Plan {
        revision: mech_core::ProgramRevision,
    }

    // SAFETY: the private compiled-module caller confined all data to exact
    // immutable relocations from the SAME checked Object.
    let verified = unsafe { super::binding::from_compiled_module(image, binding)? };
    let mut reader =
        BuildOwnedImageReader::from_image(verified.bytes()).map_err(|e| e.to_string())?;
    let img = Image::deserialize(&mut reader).map_err(|e| e.to_string())?;
    reader.end().map_err(|e| e.to_string())?;
    let d = img.descriptor;
    let revision = d.plan.revision;
    if img.format != "mech.build-owned-native-descriptor"
        || img.version != 11
        || !super::identity::NativeProgramObjectIdentity::verify_packed_host_header(
            identity,
            revision,
            &d.identity,
            d.stack,
            d.code,
        )
    {
        return Err("compiled grid metadata differs from its linked ABI/type identity".into());
    }
    Ok((revision, decode_native_schema_record(d.schemas)?))
}

impl NativeProgramDescriptor {
    /// # Safety
    /// Both slices must be immutable data reached by genuine same-Object
    /// compiler module relocations. No external image bytes may use this path.
    pub(in crate::native_artifact) unsafe fn decode_compiled_module_image(
        image: &'static [u8],
        catalog: &mech_core::FunctionCatalog,
        binding: &'static [u8; super::binding::NATIVE_PROGRAM_IMAGE_BINDING_BYTES],
    ) -> Result<Self, String> {
        // SAFETY: caller establishes stronger immutable-data provenance.
        let verified = unsafe { super::binding::from_compiled_module(image, binding)? };
        wire::decode_compiled_verified(&verified, catalog)
    }

    /// Restore exact metadata sealed by the SAME trusted checked native Object.
    /// The independent loader below remains available for unbound image checks.
    ///
    /// # Safety
    /// Identity and binding must be genuine read-only symbols from that Object,
    /// whose complete checked code/build provenance the caller has established.
    /// A caller-supplied digest is not authentication. Actual catalog factories,
    /// runtime admission and current-owner checks remain mandatory.
    pub(in crate::native_artifact) unsafe fn decode_object_bound_image(
        image: &[u8],
        catalog: &mech_core::FunctionCatalog,
        identity: &[u8; super::identity::NATIVE_PROGRAM_LINK_IDENTITY_BYTES],
        binding: &[u8; super::binding::NATIVE_PROGRAM_IMAGE_BINDING_BYTES],
    ) -> Result<Self, String> {
        let unpacked;
        let image = if image.starts_with(super::packing::MAGIC) {
            unpacked = super::packing::unpack(image)?;
            unpacked.as_slice()
        } else {
            image
        };
        // SAFETY: delegated genuine same-Object symbols and checked build.
        let verified = unsafe { super::binding::verify(image, identity, binding)? };
        wire::decode_verified(&verified, catalog)
    }
    /// Export the already-validated plan, layouts, selected-call metadata and
    /// canonical schemas. No pointers or invocation-local cache identities are
    /// persisted. Only the unsafe build-owned loader may restore its compiler
    /// proofs, and it must retain the exact checked Object's provenance.
    /// V2 includes frozen frame recipes. Only the exact Object-bound path may
    /// reuse them without source analysis; independent loading rederives them.
    pub fn encode_build_owned_image(&self) -> Result<Vec<u8>, serde_json::Error> {
        #[derive(Serialize)]
        struct Image<'a> {
            format: &'static str,
            version: u32,
            descriptor: &'a NativeProgramDescriptor,
        }
        serde_json::to_vec(&Image {
            format: "mech.build-owned-native-descriptor",
            version: 2,
            descriptor: self,
        })
    }

    /// Emit the same checked descriptor with canonical type-reference and
    /// prepared-binding rows and frozen static layouts. Only a genuine bound
    /// Object may reuse the compiler analysis; independent images rederive it.
    #[cfg(feature = "canonical-native-program")]
    pub(in crate::native_artifact) fn encode_build_owned_table_image(
        &self,
    ) -> Result<Vec<u8>, serde_json::Error> {
        #[derive(Serialize)]
        struct Image<'a> {
            format: &'static str,
            version: u32,
            descriptor: super::TableDescriptor<'a>,
        }
        let json = serde_json::to_vec(&Image {
            format: "mech.build-owned-native-descriptor",
            version: 11,
            descriptor: super::TableDescriptor(self),
        })?;
        mech_engine::native_artifact::encode_native_metadata_image(&json)
    }

    /// Restore build-prepared metadata without artifact lowering or resource
    /// acquisition. Private frozen-map use inventories are rederived from the
    /// same plan before acceptance. This is not code authority.
    ///
    /// # Safety
    /// Confine the result until the caller establishes that these exact image
    /// bytes and the linked Object came from the SAME unchanged checked build.
    /// Verify source, bytecode, descriptor and Object pins before linking. The
    /// supplied image/digest must not be treated as authentication of arbitrary
    /// code or semantic proofs. Bind the Object's complete ABI/work/target/IR
    /// identity before execution and preserve normal admission, current-visit
    /// checks, and capability enforcement. Only the actual linked maintained
    /// factories may populate `catalog`.
    pub unsafe fn decode_build_owned_image(
        bytes: &[u8],
        catalog: &mech_core::FunctionCatalog,
    ) -> Result<Self, String> {
        // Private wire assembly never publishes a safe deserializer for a
        // descriptor or engine proof. Its result inherits this confinement.
        if bytes.starts_with(crate::native_artifact::program::image::packing::MAGIC) {
            let unpacked = crate::native_artifact::program::image::packing::unpack(bytes)?;
            wire::decode(&unpacked, catalog)
        } else {
            wire::decode(bytes, catalog)
        }
    }
}
