use super::{
    EnumVariantSchema, FloatWidth, IntegerInterval, IntegerWidth, Schema, SchemaBody, SchemaField,
};
use crate::dimension::{encode_dimension_parameters, encode_normalized_dimension_into};
use crate::{DimensionParameter, ExtentEvolution, SchemaKey, extent_evolution};
use sha2::{Digest, Sha256};

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, vec::Vec};

struct CanonicalWriter {
    bytes: Vec<u8>,
}

impl CanonicalWriter {
    fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    fn write_u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    fn write_u16_le(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn write_u32_le(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn write_u64_le(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn write_bytes(&mut self, value: &[u8]) {
        self.bytes.extend_from_slice(value);
    }

    fn write_utf8(&mut self, value: &str) {
        self.write_u64_le(value.len() as u64);
        self.write_bytes(value.as_bytes());
    }

    fn write_node(&mut self, encode: impl FnOnce(&mut Self)) {
        let length_at = self.bytes.len();
        self.write_u64_le(0);
        let start = self.bytes.len();
        encode(self);
        let length = (self.bytes.len() - start) as u64;
        self.bytes[length_at..length_at + 8].copy_from_slice(&length.to_le_bytes());
    }

    fn finish(self) -> Box<[u8]> {
        self.bytes.into_boxed_slice()
    }
}

impl Schema {
    pub fn canonical_bytes(&self) -> Box<[u8]> {
        let mut writer = CanonicalWriter::new();
        writer.write_u8(0x01);
        writer.write_u32_le(self.dimension_parameters.len() as u32);
        encode_dimension_parameters(&self.dimension_parameters, &mut writer.bytes);
        writer.write_node(|writer| encode_schema_body(&self.body, writer));
        writer.finish()
    }

    /// Durable identity derived from this immutable schema after validation.
    #[inline]
    pub const fn key(&self) -> SchemaKey {
        self.canonical_key
    }

    pub(crate) fn key_for_canonical_bytes(bytes: &[u8]) -> SchemaKey {
        let mut hash = Sha256::new();
        hash.update(b"mech-schema-v1\0");
        hash.update(bytes);
        SchemaKey::from_bytes(hash.finalize().into())
    }

    pub fn is_keyable(&self) -> bool {
        super::validation::is_body_keyable(&self.body)
    }

    pub fn extent_evolution(&self) -> ExtentEvolution {
        extent_evolution(&self.dimension_parameters)
    }

    pub fn dimension_parameters(&self) -> &[DimensionParameter] {
        &self.dimension_parameters
    }

    pub const fn body(&self) -> &SchemaBody {
        &self.body
    }
}

fn encode_schema_body(body: &SchemaBody, writer: &mut CanonicalWriter) {
    match body {
        SchemaBody::Dynamic => writer.write_u8(0x14),
        SchemaBody::Bool => writer.write_u8(0x01),
        SchemaBody::UnsignedInteger(width) => {
            writer.write_u8(0x02);
            writer.write_u16_le(integer_width(*width));
        }
        SchemaBody::SignedInteger(width) => {
            writer.write_u8(0x03);
            writer.write_u16_le(integer_width(*width));
        }
        SchemaBody::IntegerInterval(interval) => {
            writer.write_u8(0x15);
            match interval {
                IntegerInterval::Unsigned {
                    width,
                    lower,
                    upper,
                    upper_inclusive,
                } => {
                    writer.write_u8(0);
                    writer.write_u16_le(integer_width(*width));
                    writer.write_bytes(&lower.to_le_bytes());
                    writer.write_bytes(&upper.to_le_bytes());
                    writer.write_u8(u8::from(*upper_inclusive));
                }
                IntegerInterval::Signed {
                    width,
                    lower,
                    upper,
                    upper_inclusive,
                } => {
                    writer.write_u8(1);
                    writer.write_u16_le(integer_width(*width));
                    writer.write_bytes(&lower.to_le_bytes());
                    writer.write_bytes(&upper.to_le_bytes());
                    writer.write_u8(u8::from(*upper_inclusive));
                }
            }
        }
        SchemaBody::FloatingPoint(width) => {
            writer.write_u8(0x04);
            writer.write_u16_le(float_width(*width));
        }
        SchemaBody::Complex(width) => {
            writer.write_u8(0x05);
            writer.write_u16_le(float_width(*width));
        }
        SchemaBody::Rational64 => {
            writer.write_u8(0x06);
            writer.write_u16_le(64);
            writer.write_u16_le(64);
        }
        SchemaBody::String => writer.write_u8(0x07),
        SchemaBody::Id => writer.write_u8(0x08),
        SchemaBody::Index => writer.write_u8(0x09),
        SchemaBody::Atom(key) => {
            writer.write_u8(0x0a);
            writer.write_bytes(key.as_bytes());
        }
        SchemaBody::Enum { key, variants } => {
            writer.write_u8(0x0b);
            writer.write_bytes(key.as_bytes());
            encode_variants(writer, variants);
        }
        SchemaBody::Option(element) => {
            writer.write_u8(0x0c);
            writer.write_node(|writer| encode_schema_body(element, writer));
        }
        SchemaBody::Tuple(elements) => {
            writer.write_u8(0x0d);
            writer.write_u32_le(elements.len() as u32);
            for element in elements {
                writer.write_node(|writer| encode_schema_body(element, writer));
            }
        }
        SchemaBody::Record(fields) => {
            writer.write_u8(0x0e);
            encode_fields(writer, fields);
        }
        SchemaBody::Matrix {
            element,
            dimensions,
        } => {
            writer.write_u8(0x0f);
            writer.write_node(|writer| encode_schema_body(element, writer));
            writer.write_u32_le(dimensions.len() as u32);
            for dimension in dimensions {
                writer.write_node(|writer| {
                    encode_normalized_dimension_into(dimension, &mut writer.bytes)
                });
            }
        }
        SchemaBody::Table { columns, rows } => {
            writer.write_u8(0x10);
            encode_fields(writer, columns);
            writer.write_node(|writer| encode_extent(rows, writer));
        }
        SchemaBody::Set {
            element,
            cardinality,
        } => {
            writer.write_u8(0x11);
            writer.write_node(|writer| encode_schema_body(element, writer));
            writer.write_node(|writer| encode_extent(cardinality, writer));
        }
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => {
            writer.write_u8(0x12);
            writer.write_node(|writer| encode_schema_body(key, writer));
            writer.write_node(|writer| encode_schema_body(value, writer));
            writer.write_node(|writer| encode_extent(cardinality, writer));
        }
        SchemaBody::ReifiedType => writer.write_u8(0x13),
    }
}

fn encode_extent(extent: &crate::ExtentSpec, writer: &mut CanonicalWriter) {
    match extent {
        crate::ExtentSpec::Exact(value) => {
            encode_normalized_dimension_into(value, &mut writer.bytes)
        }
        crate::CardinalitySpec::Dynamic { upper_bound: None } => writer.write_u8(0x80),
        crate::CardinalitySpec::Dynamic {
            upper_bound: Some(value),
        } => {
            writer.write_u8(0x81);
            writer.write_node(|writer| encode_normalized_dimension_into(value, &mut writer.bytes));
        }
    }
}

fn encode_variants(writer: &mut CanonicalWriter, variants: &[EnumVariantSchema]) {
    writer.write_u32_le(variants.len() as u32);
    for variant in variants {
        writer.write_utf8(&variant.name);
        match &variant.payload {
            None => writer.write_u8(0),
            Some(payload) => {
                writer.write_u8(1);
                writer.write_node(|writer| encode_schema_body(payload, writer));
            }
        }
    }
}

fn encode_fields(writer: &mut CanonicalWriter, fields: &[SchemaField]) {
    writer.write_u32_le(fields.len() as u32);
    for field in fields {
        writer.write_utf8(&field.name);
        writer.write_node(|writer| encode_schema_body(&field.schema, writer));
    }
}

const fn integer_width(width: IntegerWidth) -> u16 {
    width as u16
}

const fn float_width(width: FloatWidth) -> u16 {
    width as u16
}

#[cfg(test)]
#[path = "encoding_reference_tests.rs"]
mod reference_tests;
