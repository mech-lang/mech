#[cfg(feature = "no_std")]
use alloc::{boxed::Box, string::String};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, string::String};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OperationContractDeclaration {
    pub inputs: InputPortLayout,
    pub outputs: Box<[OutputPortPolicy]>,
    pub interaction: ExternalInteraction,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum InputPortLayout {
    Fixed(Box<[InputPortPolicy]>),
    Variadic {
        prefix: Box<[InputPortPolicy]>,
        repeated: InputPortPolicy,
        min_repetitions: u32,
    },
}

impl OperationContractDeclaration {
    /// The sole input is a graph-local Boolean gate. A successful prepare
    /// supplies the reply. There is no user-provided write payload.
    pub fn consuming_resource() -> Self {
        Self {
            inputs: InputPortLayout::Fixed(Box::new([InputPortPolicy {
                access: AccessMode::Read,
                delivery: DeliveryMode::Signal,
            }])),
            outputs: Box::new([OutputPortPolicy {
                access: AccessMode::Write,
                delivery: DeliveryMode::Signal,
                construction: OutputConstruction::FullWrite {
                    shape: ShapeRule::Declared,
                },
                alias: AliasPolicy::NoAlias,
                change_detection: ChangeDetectionPolicy::AlwaysChanged,
            }]),
            interaction: ExternalInteraction::TransactionalExternal(
                TransactionalExternalContract {
                    protocol: TransactionalEffectProtocol::PrepareCommit,
                },
            ),
        }
    }
}

impl InputPortLayout {
    pub fn accepts_arity(&self, input_count: usize) -> bool {
        self.validate_arity(input_count).is_ok()
    }

    fn validate_arity(&self, input_count: usize) -> Result<(), OperationContractError> {
        match self {
            Self::Fixed(inputs) if inputs.len() != input_count => {
                Err(OperationContractError::PortCountMismatch {
                    direction: PortDirection::Input,
                    expected: inputs.len() as u64,
                    actual: input_count as u64,
                })
            }
            Self::Variadic {
                prefix,
                min_repetitions,
                ..
            } if input_count
                .checked_sub(prefix.len())
                .is_none_or(|repetitions| repetitions < *min_repetitions as usize) =>
            {
                Err(OperationContractError::VariadicInputCount {
                    prefix: prefix.len() as u64,
                    minimum_repetitions: *min_repetitions,
                    actual: input_count as u64,
                })
            }
            _ => Ok(()),
        }
    }

    pub fn resolve(
        &self,
        input_count: usize,
    ) -> Result<Box<[InputPortPolicy]>, OperationContractError> {
        self.validate_arity(input_count)?;
        match self {
            Self::Fixed(inputs) => Ok(inputs.clone()),
            Self::Variadic {
                prefix, repeated, ..
            } => {
                let mut resolved = prefix.to_vec();
                resolved.resize(input_count, *repeated);
                Ok(resolved.into_boxed_slice())
            }
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InputPortPolicy {
    pub access: AccessMode,
    pub delivery: DeliveryMode,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OutputPortPolicy {
    pub access: AccessMode,
    pub delivery: DeliveryMode,
    pub construction: OutputConstruction,
    pub alias: AliasPolicy,
    pub change_detection: ChangeDetectionPolicy,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AccessMode {
    Read,
    Write,
    ReadWrite,
    Consume,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeliveryMode {
    Signal,
    Stream,
    Future,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OutputConstruction {
    FullWrite {
        shape: ShapeRule,
    },
    ReadModifyWrite {
        base_input: u16,
        regions: RegionPolicy,
    },
    Replace {
        shape: ShapeRule,
    },
    Build {
        postcondition: ShapeContractReference,
    },
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ShapeRule {
    Declared,
    SameAsInput { input: u16 },
    TransposeOf { input: u16 },
    MatrixProduct { lhs: u16, rhs: u16 },
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ShapeContractReference {
    pub module_path: Box<[String]>,
    pub contract_name: String,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RegionPolicy {
    WholeValue,
    IndexedAxis { axis: u16 },
    SingleElement,
    ContiguousRange,
    RectangularRegion,
    CollectionEntry,
    Arbitrary,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AliasPolicy {
    NoAlias,
    MayAlias { input: u16 },
    InPlaceRequired { input: u16 },
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ChangeDetectionPolicy {
    KernelReported,
    ExactScalar,
    SemanticHash,
    AlwaysChanged,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ExternalInteraction {
    Pure,
    Observation(ObservationContract),
    Effect(EffectContract),
    TransactionalExternal(TransactionalExternalContract),
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObservationContract {
    pub replay: ObservationReplayPolicy,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ObservationReplayPolicy {
    CaptureAsInputFact,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectContract {
    pub delivery: EffectDeliveryPolicy,
    pub idempotency: IdempotencyRequirement,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EffectDeliveryPolicy {
    ProviderDefined,
    AtMostOnce,
    AtLeastOnce,
    IdempotentRetry,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum IdempotencyRequirement {
    NotRequired,
    Optional,
    Required,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TransactionalExternalContract {
    pub protocol: TransactionalEffectProtocol,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TransactionalEffectProtocol {
    PrepareCommit,
    PrepareCommitCompensate,
}

use super::{OperationContractError, PortDirection};
