use crate::*;

#[cfg(feature = "f64")]
macro_rules! exp_op {
    (@managed $arg:expr) => {
        Ok(libm::exp($arg))
    };
}

#[cfg(feature = "f32")]
macro_rules! expf_op {
    (@managed $arg:expr) => {
        Ok(libm::expf($arg))
    };
}

#[cfg(feature = "f32")]
impl_math_unop!(MathExp, f32, expf);
#[cfg(feature = "f64")]
impl_math_unop!(MathExp, f64, exp);

impl_canonical_math_float_unop_specializer!(MathExp, MathExp, "math/exp");
