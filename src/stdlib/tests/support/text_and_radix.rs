use mech_core::{
    FunctionValueRepresentation::{AnyValue as V, String as Text},
    RuntimeFunctionSignature as S,
};

// These module operations were added together. The distribution and
// managed-function checks must verify the same factory identities.
pub const FACTORIES: [(&str, S); 5] = [
    ("text/split", S::unary(V, V)),
    ("text/split-once", S::binary(V, V, V)),
    ("text/replace", S::ternary(V, V, V, V)),
    ("text/byte-length", S::unary(V, Text)),
    ("number/format-radix", S::binary(V, V, V)),
];
