//! Revision 25 shares the closed enum definitions used by nested choices.
//! This is a representation of the ordinary schema table. Expansion still
//! passes through the common finalizer, canonical ID and graph checks.
use super::*;
use mech_core::{EnumVariantSchema, NominalKey, SchemaBody};

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Shared {
    parts: Vec<Part>,
    roots: Vec<(Box<[DimensionParameterDeclaration]>, usize)>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
enum Part {
    Value(SchemaBody),
    Tuple(Vec<usize>),
    Enum(NominalKey, Vec<(String, Option<usize>)>),
}

fn invalid() -> ArtifactBytecodeError {
    ArtifactBytecodeError::InvalidWireTag {
        section: "shared schema reference",
        tag: 0,
    }
}

impl Shared {
    fn from_drafts(drafts: &[SchemaDraft]) -> Self {
        fn intern<'a>(
            body: &'a SchemaBody,
            seen: &mut BTreeMap<NominalKey, (&'a SchemaBody, usize)>,
            parts: &mut Vec<Part>,
        ) -> usize {
            let part = match body {
                SchemaBody::Enum { key, variants } => {
                    if let Some(&(prior, id)) = seen.get(key)
                        && prior == body
                    {
                        return id;
                    }
                    let fields = variants
                        .iter()
                        .map(|v| {
                            (
                                v.name.clone(),
                                v.payload.as_ref().map(|p| intern(p, seen, parts)),
                            )
                        })
                        .collect();
                    seen.insert(*key, (body, parts.len()));
                    Part::Enum(*key, fields)
                }
                SchemaBody::Tuple(fields) => {
                    Part::Tuple(fields.iter().map(|p| intern(p, seen, parts)).collect())
                }
                _ => Part::Value(body.clone()),
            };
            let id = parts.len();
            parts.push(part);
            id
        }
        let mut parts = Vec::new();
        let mut seen = BTreeMap::new();
        let roots = drafts
            .iter()
            .map(|draft| {
                (
                    draft.dimension_parameters.clone(),
                    intern(&draft.body, &mut seen, &mut parts),
                )
            })
            .collect();
        Self { parts, roots }
    }

    // Check every edge, depth and the total expanded cost before following
    // references or cloning a single payload. Even a small section can
    // describe a huge product. All links must be strictly backwards.
    fn validate(&self, limits: ArtifactDecodeLimits) -> Result<(), ArtifactBytecodeError> {
        if self.roots.len() > limits.max_schemas || self.parts.len() > limits.max_nodes {
            return Err(invalid());
        }
        let mut weights = Vec::<(usize, usize, usize)>::with_capacity(self.parts.len());
        for part in &self.parts {
            let mut depth = 1;
            let mut nodes = 1usize;
            let mut bytes = encode(part)?.len();
            let mut child = |&id: &usize| {
                let &(d, n, b) = weights.get(id).ok_or_else(invalid)?;
                depth = depth.max(d + 1);
                nodes = nodes.saturating_add(n);
                bytes = bytes.saturating_add(b);
                Ok::<(), ArtifactBytecodeError>(())
            };
            match part {
                Part::Tuple(fields) => fields.iter().try_for_each(child)?,
                Part::Enum(_, variants) => {
                    for (_, payload) in variants {
                        if let Some(id) = payload {
                            child(id)?;
                        }
                    }
                }
                Part::Value(SchemaBody::Tuple(_) | SchemaBody::Enum { .. }) => {
                    return Err(invalid());
                }
                Part::Value(_) => (),
            }
            if depth > 64 || nodes > limits.max_nodes || bytes > limits.max_total_bytes {
                return Err(invalid());
            }
            weights.push((depth, nodes, bytes));
        }
        let mut nodes = 0usize;
        let mut bytes = 0usize;
        for (_, id) in &self.roots {
            let &(_, n, b) = weights.get(*id).ok_or_else(invalid)?;
            nodes = nodes.saturating_add(n);
            bytes = bytes.saturating_add(b);
        }
        if nodes > limits.max_nodes || bytes > limits.max_total_bytes {
            return Err(invalid());
        }
        Ok(())
    }

    fn expand(&self, id: usize, cache: &mut BTreeMap<usize, SchemaBody>) -> SchemaBody {
        if let Some(cached) = cache.get(&id) {
            return cached.clone();
        }
        match &self.parts[id] {
            Part::Value(value) => value.clone(),
            Part::Tuple(fields) => {
                SchemaBody::Tuple(fields.iter().map(|&i| self.expand(i, cache)).collect())
            }
            Part::Enum(key, variants) => {
                let body = SchemaBody::Enum {
                    key: *key,
                    variants: variants
                        .iter()
                        .map(|(name, payload)| EnumVariantSchema {
                            name: name.clone(),
                            payload: payload.map(|id| self.expand(id, cache)),
                        })
                        .collect(),
                };
                cache.insert(id, body.clone());
                body
            }
        }
    }
}

pub(super) fn write(drafts: &[SchemaDraft]) -> Result<Vec<u8>, ArtifactBytecodeError> {
    let shared = Shared::from_drafts(drafts);
    shared.validate(ArtifactDecodeLimits::default())?;
    encode(&shared)
}

pub(super) fn read(
    bytes: &[u8],
    limits: ArtifactDecodeLimits,
) -> Result<Vec<SchemaDraft>, ArtifactBytecodeError> {
    let shared: Shared = serde_json::from_slice(bytes)?;
    shared.validate(limits)?;
    let mut cache = BTreeMap::new();
    let drafts = shared
        .roots
        .iter()
        .map(|(parameters, id)| SchemaDraft {
            dimension_parameters: parameters.clone(),
            body: shared.expand(*id, &mut cache),
        })
        .collect::<Vec<_>>();
    if Shared::from_drafts(&drafts) != shared {
        return Err(invalid());
    }
    Ok(drafts)
}
