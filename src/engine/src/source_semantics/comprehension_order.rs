use super::*;
use mech_syntax::document::{ComprehensionQualifierSyntax, MatchArmSyntax};

struct QualifierNames {
    reads: BTreeSet<String>,
    guard: bool,
}

struct VariableReads<'a> {
    outer: &'a dyn Fn(&str) -> bool,
    locals: BTreeSet<String>,
    names: BTreeSet<String>,
}

impl<'a> VariableReads<'a> {
    fn new(outer: &'a dyn Fn(&str) -> bool) -> Self {
        Self {
            outer,
            locals: BTreeSet::new(),
            names: BTreeSet::new(),
        }
    }

    fn read(&mut self, node: &SyntaxNode) -> Result<(), SourceSemanticError> {
        match node.kind() {
            SyntaxKind::Pattern => {
                if let Some(pattern) = PatternSyntax::cast(node.clone())
                    && let Some(PatternValueSyntax::Expression(expression)) = pattern.value()
                    && standalone_pattern_variable(&expression).is_some()
                {
                    return Ok(());
                }
            }
            SyntaxKind::MatchArm => {
                if let Some(arm) = MatchArmSyntax::cast(node.clone()) {
                    let saved = self.locals.clone();
                    if let Some(pattern) = arm.pattern() {
                        self.read(pattern.syntax())?;
                        self.locals.extend(pattern_names(&pattern)?);
                    }
                    for expression in [arm.guard(), arm.value()].into_iter().flatten() {
                        self.read(expression.syntax())?;
                    }
                    self.locals = saved;
                    return Ok(());
                }
            }
            SyntaxKind::MatrixComprehension => {
                if let Some(nested) = MatrixComprehensionSyntax::cast(node.clone()) {
                    return self.nested(nested.qualifiers(), nested.value());
                }
            }
            SyntaxKind::SetComprehension => {
                if let Some(nested) = SetComprehensionSyntax::cast(node.clone()) {
                    return self.nested(nested.qualifiers(), nested.value());
                }
            }
            SyntaxKind::Variable => {
                if let Some(variable) = VariableSyntax::cast(node.clone())
                    && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
                {
                    let name = node_text(identifier.syntax())?;
                    if !self.locals.contains(&name) {
                        self.names.insert(name);
                    }
                }
            }
            _ => {}
        }
        for child in node.children() {
            self.read(&child)?;
        }
        Ok(())
    }

    fn nested(
        &mut self,
        qualifiers: Vec<ComprehensionQualifierSyntax>,
        value: Option<ExpressionSyntax>,
    ) -> Result<(), SourceSemanticError> {
        let visible = |name: &str| self.locals.contains(name) || (self.outer)(name);
        let mut inner = VariableReads::new(&visible);
        let mut first_binding = BTreeMap::new();
        let mut last_read = BTreeMap::new();
        let count = qualifiers.len();
        for (index, qualifier) in qualifiers.iter().enumerate() {
            let (binds, _) = inner.qualifier(qualifier, |name| first_binding.contains_key(name))?;
            for name in core::mem::take(&mut inner.names) {
                last_read.insert(name, index);
            }
            for name in binds {
                first_binding.entry(name.clone()).or_insert(index);
                inner.locals.insert(name);
            }
        }
        if let Some(value) = value {
            inner.read(value.syntax())?;
            for name in inner.names {
                last_read.insert(name, count);
            }
        }
        // A read before a nested binding can be satisfied by that scope's
        // later qualifier. Only a visible outer name or a read without a
        // local producer becomes a dependency of the containing qualifier.
        for (name, index) in last_read {
            let forward = first_binding
                .get(&name)
                .is_some_and(|&binding| binding > index);
            if !self.locals.contains(&name) && (!forward || (self.outer)(&name)) {
                self.names.insert(name);
            }
        }
        Ok(())
    }

    fn qualifier(
        &mut self,
        qualifier: &ComprehensionQualifierSyntax,
        previously_bound: impl Fn(&str) -> bool,
    ) -> Result<(Vec<String>, bool), SourceSemanticError> {
        let mut binds = Vec::new();
        let mut guard = false;
        match qualifier.value() {
            Some(ComprehensionQualifierValueSyntax::Generator(generator)) => {
                if let Some(source) = generator.source() {
                    self.read(source.syntax())?;
                }
                if let Some(pattern) = generator.pattern() {
                    self.read(pattern.syntax())?;
                    for name in pattern_names(&pattern)? {
                        if !previously_bound(&name) && !binds.contains(&name) {
                            binds.push(name);
                        } else if !binds.contains(&name) && !self.locals.contains(&name) {
                            // Reusing an existing generator name matches its
                            // current value rather than creating a new name.
                            self.names.insert(name);
                        }
                    }
                }
            }
            Some(ComprehensionQualifierValueSyntax::Definition(definition)) => {
                let variable = definition.variable();
                for child in definition.syntax().children() {
                    if !variable.as_ref().is_some_and(|variable| {
                        child.kind() == SyntaxKind::Variable
                            && child.range() == variable.syntax().range()
                    }) {
                        self.read(&child)?;
                    }
                }
                if let Some(variable) = variable
                    && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
                {
                    let name = node_text(identifier.syntax())?;
                    binds.push(name);
                }
            }
            Some(ComprehensionQualifierValueSyntax::Filter(filter)) => {
                self.read(filter.syntax())?;
                guard = true;
            }
            None => {}
        }
        Ok((binds, guard))
    }
}

fn pattern_names(pattern: &PatternSyntax) -> Result<Vec<String>, SourceSemanticError> {
    let mut names = Vec::new();
    collect_pattern_bindings(pattern, &mut names)?;
    Ok(names.into_iter().map(|binding| binding.name).collect())
}

pub(super) fn schedule(
    qualifiers: Vec<ComprehensionQualifierSyntax>,
    outer_binding: impl Fn(&str) -> bool,
) -> Result<Vec<ComprehensionQualifierSyntax>, SourceSemanticError> {
    let order = qualifier_order(&qualifiers, outer_binding)?;
    let mut qualifiers: Vec<_> = qualifiers.into_iter().map(Some).collect();
    Ok(order
        .indices
        .into_iter()
        .map(|index| qualifiers[index].take().expect("unique qualifier"))
        .collect())
}

/// Forward references require a dependency graph. Keep only the resolved
/// edges so verification can check the order without looking up names again.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QualifierOrder {
    pub(crate) indices: Vec<usize>,
    after: Vec<BTreeSet<usize>>,
}

impl QualifierOrder {
    fn sequential(count: usize) -> Self {
        Self {
            indices: (0..count).collect(),
            after: Vec::new(),
        }
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn valid(&self, count: usize, guard: impl Fn(usize) -> bool) -> bool {
        if self.after.is_empty() {
            self.indices.iter().copied().eq(0..count)
        } else {
            self.after.len() == count
                && ready_order(&self.after, guard).is_ok_and(|indices| indices == self.indices)
        }
    }
}

/// The checker retains the chosen order alongside each generator's
/// type evidence. Emission never reschedules a checked expression.
pub(crate) fn qualifier_order(
    qualifiers: &[ComprehensionQualifierSyntax],
    outer_binding: impl Fn(&str) -> bool,
) -> Result<QualifierOrder, SourceSemanticError> {
    if qualifiers.len() < 2 {
        return Ok(QualifierOrder::sequential(qualifiers.len()));
    }
    let mut seen = BTreeSet::new();
    let mut bindings = BTreeMap::<String, Vec<usize>>::new();
    let mut names = Vec::with_capacity(qualifiers.len());
    for (index, qualifier) in qualifiers.iter().enumerate() {
        let visible = |name: &str| seen.contains(name) || outer_binding(name);
        let mut reads = VariableReads::new(&visible);
        let (binds, guard) = reads.qualifier(qualifier, |name| seen.contains(name))?;
        let reads = reads.names;
        for name in binds {
            seen.insert(name.clone());
            bindings.entry(name).or_default().push(index);
        }
        names.push(QualifierNames { reads, guard });
    }

    let needs_schedule = names.iter().enumerate().any(|(index, clause)| {
        clause.reads.iter().any(|name| {
            bindings.get(name).is_some_and(|producers| {
                producers[0] >= index
                    && producers[producers.len() - 1] > index
                    && !outer_binding(name)
            })
        })
    });
    if !needs_schedule {
        return Ok(QualifierOrder::sequential(qualifiers.len()));
    }

    let mut after = vec![BTreeSet::new(); names.len()];
    let mut previous_guard: Option<usize> = None;
    for (index, clause) in names.iter().enumerate() {
        if clause.guard
            && let Some(previous) = previous_guard.replace(index)
        {
            after[previous].insert(index);
        }
        for name in &clause.reads {
            let Some(bindings) = bindings.get(name) else {
                continue;
            };
            let before = bindings.partition_point(|&binding| binding < index);
            let binding = before.checked_sub(1).or_else(|| {
                (!outer_binding(name))
                    .then(|| bindings.partition_point(|&binding| binding <= index))
                    .filter(|&next| next < bindings.len())
            });
            let next = if let Some(binding) = binding {
                let producer = bindings[binding];
                after[producer].insert(index);
                binding + 1
            } else {
                before
            };
            // A redefinition cannot move across a use of the previous binding.
            if let Some(&next_producer) = bindings.get(next)
                && next_producer != index
            {
                after[index].insert(next_producer);
            }
        }
    }
    let indices =
        ready_order(&after, |index| names[index].guard).map_err(|blocked| SourceSemanticError {
            code: "source-semantics/cyclic-comprehension-qualifiers",
            message: "comprehension qualifiers form a dependency cycle".to_owned(),
            anchor: SourceSemanticAnchor::for_node(qualifiers[blocked].syntax()),
        })?;
    Ok(QualifierOrder { indices, after })
}

fn ready_order(
    after: &[BTreeSet<usize>],
    guard: impl Fn(usize) -> bool,
) -> Result<Vec<usize>, usize> {
    let mut remaining = vec![0_usize; after.len()];
    for children in after {
        for &child in children {
            remaining[child] += 1;
        }
    }
    // A ready guard can reject a binding before a deferred computation uses it.
    // Guards keep their source order. Among ready generators, choose by position.
    let priority = |index: usize| (!guard(index), index);
    let mut ready: BTreeSet<_> = remaining
        .iter()
        .enumerate()
        .filter_map(|(index, &count)| (count == 0).then(|| priority(index)))
        .collect();
    let mut order = Vec::with_capacity(after.len());
    while let Some((_, index)) = ready.pop_first() {
        order.push(index);
        for &child in &after[index] {
            remaining[child] -= 1;
            if remaining[child] == 0 {
                ready.insert(priority(child));
            }
        }
    }
    if let Some(blocked) = remaining.iter().position(|count| *count != 0) {
        return Err(blocked);
    }
    Ok(order)
}
