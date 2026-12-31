//! Descriptive artifact counts available even when canonical visit validation refuses the plan.
use mech_engine::{
    ComprehensionDeclaration, ComprehensionStep, ControlBlock, ControlOperationBody as Body,
    ExecutableNodeBody as Node, MatchDeclaration, ProgramArtifact,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
struct Lexical {
    operations: BTreeMap<String, (u64, Value)>,
    blocks: usize,
    recurs: Vec<Value>,
}

impl Lexical {
    fn counted(&mut self, family: &str, origin: &Value) {
        self.operations
            .entry(family.to_owned())
            .or_insert_with(|| (0, origin.clone()))
            .0 += 1;
    }
    fn block(&mut self, root: u32, block: &ControlBlock) {
        self.blocks += 1;
        for operation in &block.operations {
            let origin = json!({"root_node":root, "block":block.id.0, "local_node":operation.node});
            self.operation(root, &operation.body, &origin);
        }
    }
    fn arms(&mut self, root: u32, control: &MatchDeclaration) {
        for arm in &control.arms {
            if let Some(guard) = &arm.guard {
                self.block(root, guard);
            }
            self.block(root, &arm.body);
        }
    }
    fn comprehension(&mut self, root: u32, control: &ComprehensionDeclaration) {
        self.blocks += 1;
        for step in &control.steps {
            if let ComprehensionStep::Operation(operation) = step {
                let origin =
                    json!({"root_node":root, "block":control.id.0, "local_node":operation.local});
                self.operation(root, &operation.body, &origin);
            }
        }
    }
    fn operation(&mut self, root: u32, op: &Body, origin: &Value) {
        match op {
            Body::Operation { operation, .. } => self.counted(&operation.canonical_name(), origin),
            Body::Match(control) => self.arms(root, control),
            Body::Comprehension(control) => self.comprehension(root, control),
            Body::Iteration(control) => self.block(root, &control.body),
            Body::Recur(target) => self
                .recurs
                .push(json!({"origin":origin, "lexical_target":target})),
            Body::RequireCurrent(_) => self.counted("require-current", origin),
            Body::Assert | Body::Suspend | Body::Publish => {}
        }
    }
}

pub(super) fn inspect(artifact: &ProgramArtifact) -> Value {
    let mut facts = Lexical::default();
    for node in artifact.nodes() {
        let root = node.node.get();
        match &node.body {
            Node::Operation(op) => {
                facts.counted(&op.operation.canonical_name(), &json!({"root_node":root}))
            }
            Node::Match(control) | Node::Activation(control) => facts.arms(root, control),
            Node::Comprehension(control) => facts.comprehension(root, control),
            Node::Iteration(control) => facts.block(root, &control.body),
            Node::Trigger(_) => facts.counted("trigger", &json!({"root_node":root})),
            Node::Fsm(_) => {}
        }
    }
    json!({
        "scope":"declared artifact operations before canonical reachability analysis",
        "lexical_blocks":facts.blocks, "operation_families":facts.operations,
        "declared_recur_sites":facts.recurs
    })
}
