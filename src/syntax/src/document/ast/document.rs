use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use unicode_segmentation::UnicodeSegmentation;

use crate::document::red::{
    AstNode, DocumentSyntax, IdentifierSyntax, ParagraphSyntax, SectionSyntax, SyntaxNode,
    SyntaxToken,
};
use crate::document::{
    ActivationArmSyntax, ActivationScopeSyntax, AtomLiteralSyntax, BodySyntax, CodeBlockSyntax,
    CodeFenceInfo, ContextSendSyntax, EnumDefineSyntax, EnumVariantInlineKindSyntax,
    EnumVariantKindSyntax, EnumVariantSyntax, EvalInlineMechCodeSyntax, ExpressionSyntax,
    FsmArmSyntax, FsmAsyncTransitionSyntax, FsmBlockTransitionSyntax, FsmCommentArmSyntax,
    FsmGuardArmSyntax, FsmGuardSyntax, FsmImplementationSyntax, FsmOutputSyntax,
    FsmSpecificationSyntax, FsmStateDefinitionSyntax, FsmStateDefinitionVariablesSyntax,
    FsmStateTransitionSyntax, FsmStatementTransitionSyntax, FsmTransitionSyntax, FsmValueSyntax,
    KindAnnotationSyntax, KindDefineSyntax, MechCodeAltSyntax, MechCodeSyntax, ModuleImportSyntax,
    OpAssignOperatorSyntax, OpAssignSyntax, OptionMapSyntax, ParagraphElementSyntax, PatternSyntax,
    SectionElementSyntax, SliceRefSyntax, SliceStemSyntax, StatementSyntax, SubscriptListSyntax,
    SyntaxKind, TextRange, TitleFrontMatterSyntax, TitleSyntax, TupleDestructureSyntax,
    UlSubtitleSyntax, VariableAssignSyntax, VariableSyntax,
};

/// Operators retain their own source sites. Only a comma list at this
/// level is flat. A parenthesized list is one child of its enclosing list.
#[derive(Debug, Clone)]
pub enum ActivationTriggerSyntax {
    Name {
        name: String,
        node: SyntaxNode,
    },
    And {
        operator: SyntaxNode,
        left: Box<Self>,
        right: Box<Self>,
    },
    Or {
        operator: SyntaxNode,
        left: Box<Self>,
        right: Box<Self>,
    },
    Rendezvous {
        commas: Vec<SyntaxToken>,
        children: Vec<Self>,
    },
}

impl ActivationTriggerSyntax {
    pub fn single(&self) -> Option<&str> {
        match self {
            Self::Name { name, .. } => Some(name),
            _ => None,
        }
    }

    pub fn leaves(&self) -> Vec<(&str, &SyntaxNode)> {
        fn visit<'a>(
            trigger: &'a ActivationTriggerSyntax,
            out: &mut Vec<(&'a str, &'a SyntaxNode)>,
        ) {
            use ActivationTriggerSyntax::*;
            match trigger {
                Name { name, node } => out.push((name, node)),
                And { left, right, .. } | Or { left, right, .. } => {
                    visit(left, out);
                    visit(right, out);
                }
                Rendezvous { children, .. } => {
                    for child in children {
                        visit(child, out)
                    }
                }
            }
        }
        let mut leaves = Vec::new();
        visit(self, &mut leaves);
        leaves
    }

    fn list(node: &SyntaxNode) -> Result<Self, SyntaxNode> {
        let mut children = node
            .children()
            .filter(|c| c.kind() == SyntaxKind::Expression)
            .map(Self::operand)
            .collect::<Result<Vec<_>, _>>()?;
        if children.len() == 1 {
            return Ok(children.pop().unwrap());
        }
        let commas = node
            .children_with_tokens()
            .into_iter()
            .filter_map(|element| match element {
                crate::document::SyntaxElement::Token(t) if t.kind() == SyntaxKind::Comma => {
                    Some(t)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if children.len() != commas.len() + 1 {
            return Err(node.clone());
        }
        Ok(Self::Rendezvous { commas, children })
    }

    fn operand(mut n: SyntaxNode) -> Result<Self, SyntaxNode> {
        use crate::document::{CanonicalOperator, OperatorSyntax, SyntaxKind as K};
        loop {
            let children = n.children().collect::<Vec<_>>();
            match (n.kind(), children.as_slice()) {
                (K::Expression | K::ParentheticalExpression | K::Structure, [child]) => {
                    n = child.clone()
                }
                (K::Factor, [child])
                    if crate::document::FactorSyntax::cast(n.clone())
                        .is_some_and(|f| f.transpose().is_none()) =>
                {
                    n = child.clone()
                }
                (K::Variable, [id]) if id.kind() == K::Identifier => {
                    return Ok(Self::Name {
                        name: id.text().map_err(|_| id.clone())?,
                        node: id.clone(),
                    });
                }
                (K::Tuple, _) => return Self::list(&n),
                (K::LogicExpression, [first, rest @ ..])
                    if rest.len() <= 256 && rest.len() % 2 == 0 =>
                {
                    let mut value = Self::operand(first.clone())?;
                    for pair in rest.chunks_exact(2) {
                        let operator = pair[0].clone();
                        let left = Box::new(value);
                        let right = Box::new(Self::operand(pair[1].clone())?);
                        value = match OperatorSyntax::cast(operator.clone())
                            .and_then(|op| op.semantic())
                        {
                            Some(CanonicalOperator::And) => Self::And {
                                operator,
                                left,
                                right,
                            },
                            Some(CanonicalOperator::Or) => Self::Or {
                                operator,
                                left,
                                right,
                            },
                            _ => return Err(operator),
                        }
                    }
                    return Ok(value);
                }
                _ => return Err(n),
            }
        }
    }
}

impl ActivationScopeSyntax {
    pub fn trigger(&self) -> Result<ActivationTriggerSyntax, SyntaxNode> {
        ActivationTriggerSyntax::list(self.syntax())
    }

    pub fn body(&self) -> Option<MechCodeSyntax> {
        self.syntax().children().find_map(MechCodeSyntax::cast)
    }

    pub fn arms(&self) -> Vec<ActivationArmSyntax> {
        self.syntax()
            .children()
            .filter_map(ActivationArmSyntax::cast)
            .collect()
    }
}

impl ActivationArmSyntax {
    pub fn pattern(&self) -> Option<PatternSyntax> {
        self.syntax().children().find_map(PatternSyntax::cast)
    }

    pub fn guard(&self) -> Option<ExpressionSyntax> {
        let expressions = self
            .syntax()
            .children()
            .filter_map(ExpressionSyntax::cast)
            .collect::<Vec<_>>();
        if self.body().is_some() {
            expressions.first().cloned()
        } else {
            (expressions.len() == 2).then(|| expressions[0].clone())
        }
    }

    pub fn value(&self) -> Option<ExpressionSyntax> {
        self.body().is_none().then(|| {
            self.syntax()
                .children()
                .filter_map(ExpressionSyntax::cast)
                .last()
        })?
    }

    pub fn body(&self) -> Option<MechCodeSyntax> {
        self.syntax().children().find_map(MechCodeSyntax::cast)
    }
}

#[derive(Clone, Debug)]
pub enum FsmArmBodySyntax {
    Transition(FsmTransitionSyntax),
    Guard(FsmGuardArmSyntax),
    Comment(FsmCommentArmSyntax),
}

#[derive(Clone, Debug)]
pub enum FsmBodyTransitionSyntax {
    State(FsmStateTransitionSyntax),
    Async(FsmAsyncTransitionSyntax),
    Output(FsmOutputSyntax),
    Statement(FsmStatementTransitionSyntax),
    Block(FsmBlockTransitionSyntax),
}

fn fsm_body_transitions(node: &SyntaxNode) -> Vec<FsmBodyTransitionSyntax> {
    node.children()
        .filter_map(|child| match child.kind() {
            SyntaxKind::FsmStateTransition => {
                FsmStateTransitionSyntax::cast(child).map(FsmBodyTransitionSyntax::State)
            }
            SyntaxKind::FsmAsyncTransition => {
                FsmAsyncTransitionSyntax::cast(child).map(FsmBodyTransitionSyntax::Async)
            }
            SyntaxKind::FsmOutput => {
                FsmOutputSyntax::cast(child).map(FsmBodyTransitionSyntax::Output)
            }
            SyntaxKind::FsmStatementTransition => {
                FsmStatementTransitionSyntax::cast(child).map(FsmBodyTransitionSyntax::Statement)
            }
            SyntaxKind::FsmBlockTransition => {
                FsmBlockTransitionSyntax::cast(child).map(FsmBodyTransitionSyntax::Block)
            }
            _ => None,
        })
        .collect()
}

impl FsmSpecificationSyntax {
    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }

    pub fn inputs(&self) -> Vec<VariableSyntax> {
        self.syntax()
            .children()
            .filter_map(VariableSyntax::cast)
            .collect()
    }

    pub fn output(&self) -> Option<KindAnnotationSyntax> {
        self.syntax()
            .children()
            .find_map(KindAnnotationSyntax::cast)
    }

    pub fn states(&self) -> Vec<FsmStateDefinitionSyntax> {
        self.syntax()
            .children()
            .filter_map(FsmStateDefinitionSyntax::cast)
            .collect()
    }
}

impl FsmStateDefinitionSyntax {
    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax()
            .children()
            .find_map(AtomLiteralSyntax::cast)
            .and_then(|atom| atom.name())
    }

    pub fn variables(&self) -> Vec<VariableSyntax> {
        self.syntax()
            .children()
            .find_map(FsmStateDefinitionVariablesSyntax::cast)
            .map(|variables| {
                variables
                    .syntax()
                    .children()
                    .filter_map(VariableSyntax::cast)
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl FsmImplementationSyntax {
    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }

    pub fn inputs(&self) -> Vec<VariableSyntax> {
        self.syntax()
            .children()
            .filter_map(VariableSyntax::cast)
            .collect()
    }

    pub fn start(&self) -> Option<FsmValueSyntax> {
        self.syntax().children().find_map(FsmValueSyntax::cast)
    }

    pub fn arms(&self) -> Vec<FsmArmSyntax> {
        self.syntax()
            .children()
            .filter_map(FsmArmSyntax::cast)
            .collect()
    }
}

impl FsmArmSyntax {
    pub fn body(&self) -> Option<FsmArmBodySyntax> {
        self.syntax()
            .children()
            .find_map(|child| match child.kind() {
                SyntaxKind::FsmTransition => {
                    FsmTransitionSyntax::cast(child).map(FsmArmBodySyntax::Transition)
                }
                SyntaxKind::FsmGuardArm => {
                    FsmGuardArmSyntax::cast(child).map(FsmArmBodySyntax::Guard)
                }
                SyntaxKind::FsmCommentArm => {
                    FsmCommentArmSyntax::cast(child).map(FsmArmBodySyntax::Comment)
                }
                _ => None,
            })
    }
}

impl FsmTransitionSyntax {
    pub fn pattern(&self) -> Option<PatternSyntax> {
        self.syntax().children().find_map(PatternSyntax::cast)
    }

    pub fn transitions(&self) -> Vec<FsmBodyTransitionSyntax> {
        fsm_body_transitions(self.syntax())
    }
}

impl FsmGuardArmSyntax {
    pub fn pattern(&self) -> Option<PatternSyntax> {
        self.syntax().children().find_map(PatternSyntax::cast)
    }

    pub fn guards(&self) -> Vec<FsmGuardSyntax> {
        self.syntax()
            .children()
            .filter_map(FsmGuardSyntax::cast)
            .collect()
    }
}

impl FsmGuardSyntax {
    pub fn condition(&self) -> Option<PatternSyntax> {
        self.syntax().children().find_map(PatternSyntax::cast)
    }

    pub fn transitions(&self) -> Vec<FsmBodyTransitionSyntax> {
        fsm_body_transitions(self.syntax())
    }
}

impl FsmStatementTransitionSyntax {
    pub fn statement(&self) -> Option<StatementSyntax> {
        self.syntax().children().find_map(StatementSyntax::cast)
    }
}

impl FsmBlockTransitionSyntax {
    pub fn items(&self) -> Vec<MechCodeAltSyntax> {
        self.syntax()
            .children()
            .filter_map(MechCodeAltSyntax::cast)
            .collect()
    }
}

impl KindDefineSyntax {
    /// A declaration carrying formal arguments or an affine marker has a
    /// kirby on its left, distinct from the representation on its right.
    pub fn declaration(&self) -> Option<KindAnnotationSyntax> {
        self.syntax()
            .children()
            .next()
            .and_then(KindAnnotationSyntax::cast)
    }

    pub fn is_nominal(&self) -> bool {
        self.syntax().children_with_tokens().iter().any(|element|
            matches!(element, crate::document::SyntaxElement::Token(t) if t.text().is_ok_and(|s| s=="::=")))
    }

    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }

    pub fn annotation(&self) -> Option<KindAnnotationSyntax> {
        self.syntax()
            .children()
            .nth(1)
            .and_then(KindAnnotationSyntax::cast)
    }
}

impl EnumDefineSyntax {
    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }

    pub fn variants(&self) -> Vec<EnumVariantSyntax> {
        self.syntax()
            .children()
            .filter_map(EnumVariantSyntax::cast)
            .collect()
    }
}

impl EnumVariantSyntax {
    pub fn name(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }

    pub fn payload(&self) -> Option<KindAnnotationSyntax> {
        self.syntax().children().find_map(|child| {
            if let Some(inline) = EnumVariantInlineKindSyntax::cast(child.clone()) {
                inline
                    .syntax()
                    .children()
                    .find_map(KindAnnotationSyntax::cast)
            } else {
                EnumVariantKindSyntax::cast(child).and_then(|payload| {
                    payload
                        .syntax()
                        .children()
                        .find_map(KindAnnotationSyntax::cast)
                })
            }
        })
    }
}

impl DocumentSyntax {
    /// Visit the retained nodes that can contribute to the root environment.
    /// Hidden root fences participate. Named and disabled fences, literal
    /// inline code and Mika bodies do not declare names in that environment.
    pub fn root_scope_nodes(&self) -> impl Iterator<Item = SyntaxNode> {
        let mut pending = alloc::vec![self.syntax().clone()];
        core::iter::from_fn(move || {
            loop {
                let node = pending.pop()?;
                if matches!(
                    node.kind(),
                    SyntaxKind::InlineMechCode | SyntaxKind::MikaSection
                ) {
                    continue;
                }
                if let Some(fence) = CodeBlockSyntax::cast(node.clone()) {
                    if fence.participates_in_root()
                        && let Some(body) = fence.mech_code()
                    {
                        pending.push(body.syntax().clone());
                    }
                    continue;
                }
                pending.extend(node.children());
                return Some(node);
            }
        })
    }

    pub fn title(&self) -> Option<TitleSyntax> {
        self.syntax().children().find_map(TitleSyntax::cast)
    }

    pub fn body(&self) -> Option<BodySyntax> {
        self.syntax().children().find_map(BodySyntax::cast)
    }

    /// Whether this clean document contains executable source syntax.
    ///
    /// This is a source-classification query, not target-capability validation.
    /// It excludes comments, displayed inline code, Mika-local source, and
    /// disabled/inert fences. Evaluated inline expressions and named Mech
    /// scopes count as source. Consumers still perform semantic validation.
    pub fn contains_executable_source(&self) -> bool {
        self.contains_program_source_inner(false)
    }

    /// Whether this document contains active program syntax, including imports
    /// and context/export declarations. This supports CLI source/path
    /// disambiguation without treating metadata as an executable result.
    pub fn contains_program_source(&self) -> bool {
        self.contains_program_source_inner(true)
    }

    fn contains_program_source_inner(&self, include_declarations: bool) -> bool {
        use crate::document::{CodeFenceScope, NodeFlags};
        if self.syntax().flags().intersects(
            NodeFlags::ERROR
                | NodeFlags::MISSING
                | NodeFlags::CONTAINS_ERROR
                | NodeFlags::CONTAINS_MISSING,
        ) {
            return false;
        }
        let mut pending = alloc::vec![self.syntax().clone()];
        while let Some(node) = pending.pop() {
            if matches!(
                node.kind(),
                SyntaxKind::InlineMechCode | SyntaxKind::MikaSection
            ) {
                continue;
            }
            if let Some(fence) = CodeBlockSyntax::cast(node.clone()) {
                if matches!(
                    fence.info().map(|info| info.scope),
                    Some(CodeFenceScope::Root | CodeFenceScope::Named(_))
                ) && let Some(body) = fence.mech_code()
                {
                    pending.push(body.syntax().clone());
                }
                continue;
            }
            if EvalInlineMechCodeSyntax::cast(node.clone()).is_some() {
                return true;
            }
            // Title imports are retained directly under front matter rather
            // than a MechCode wrapper, but remain ordinary root declarations.
            if include_declarations && node.kind() == SyntaxKind::ModuleImport {
                return true;
            }
            if let Some(code) = MechCodeSyntax::cast(node.clone()) {
                if code
                    .items()
                    .iter()
                    .filter_map(MechCodeAltSyntax::value)
                    .any(|item| {
                        mech_code_item_is_executable(&item)
                            || (include_declarations && mech_code_item_is_declaration(&item))
                    })
                {
                    return true;
                }
                continue;
            }
            pending.extend(node.children());
        }
        false
    }

    pub fn sections(&self) -> Vec<SectionSyntax> {
        let mut sections = Vec::new();
        collect_sections(self.syntax(), &mut sections);
        sections
    }
}

fn mech_code_item_is_declaration(item: &SyntaxNode) -> bool {
    match item.kind() {
        SyntaxKind::ContextDeclaration
        | SyntaxKind::ExportDeclaration
        | SyntaxKind::ImportDeclaration
        | SyntaxKind::ModuleImport => true,
        SyntaxKind::Statement => item
            .children()
            .any(|child| mech_code_item_is_declaration(&child)),
        _ => false,
    }
}

fn mech_code_item_is_executable(item: &SyntaxNode) -> bool {
    fn is_metadata(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            SyntaxKind::Comment
                | SyntaxKind::ContextDeclaration
                | SyntaxKind::ExportDeclaration
                | SyntaxKind::ImportDeclaration
                | SyntaxKind::ModuleImport
        )
    }

    if is_metadata(item.kind()) {
        return false;
    }
    if item.kind() == SyntaxKind::Statement {
        return item.children().any(|child| !is_metadata(child.kind()));
    }
    true
}

impl BodySyntax {
    pub fn sections(&self) -> Vec<SectionSyntax> {
        self.syntax()
            .children()
            .filter_map(SectionSyntax::cast)
            .collect()
    }
}

impl TitleSyntax {
    pub fn front_matter(&self) -> Option<TitleFrontMatterSyntax> {
        self.syntax()
            .children()
            .find_map(TitleFrontMatterSyntax::cast)
    }
}

impl TitleFrontMatterSyntax {
    pub fn keys(&self) -> Vec<IdentifierSyntax> {
        self.syntax()
            .children()
            .filter_map(IdentifierSyntax::cast)
            .collect()
    }

    /// Root imports share the title's retained source without becoming fields.
    pub fn imports(&self) -> Vec<ModuleImportSyntax> {
        self.syntax()
            .children()
            .filter_map(ModuleImportSyntax::cast)
            .collect()
    }
}

impl UlSubtitleSyntax {
    /// The heading line without its optional alphabetic/numeric authoring ordinal.
    /// Ordinals follow the subtitle grammar: one or more alpha/digit graphemes,
    /// a period, and optional horizontal whitespace.
    pub fn title_text(&self) -> Result<String, crate::document::SourceError> {
        let text = self.syntax().text()?;
        let heading = text.lines().next().unwrap_or_default().trim();
        let ordinal_bytes: usize = heading
            .graphemes(true)
            .take_while(|grapheme| grapheme.chars().next().is_some_and(char::is_alphanumeric))
            .map(str::len)
            .sum();
        let title = if ordinal_bytes > 0 && heading.as_bytes().get(ordinal_bytes) == Some(&b'.') {
            heading[ordinal_bytes + 1..].trim_start_matches([' ', '\t'])
        } else {
            heading
        };
        Ok(title.into())
    }
}

impl SectionSyntax {
    pub fn subtitle(&self) -> Option<UlSubtitleSyntax> {
        self.syntax().children().find_map(UlSubtitleSyntax::cast)
    }

    pub fn elements(&self) -> Vec<SectionElementSyntax> {
        self.syntax()
            .children()
            .filter_map(SectionElementSyntax::cast)
            .collect()
    }

    pub fn mech_blocks(&self) -> Vec<MechCodeSyntax> {
        self.syntax()
            .children()
            .filter_map(MechCodeSyntax::cast)
            .collect()
    }
}

impl SectionElementSyntax {
    pub fn value(&self) -> Option<SyntaxNode> {
        self.syntax().children().next()
    }
}

impl ParagraphSyntax {
    pub fn elements(&self) -> Vec<ParagraphElementSyntax> {
        self.syntax()
            .children()
            .filter_map(ParagraphElementSyntax::cast)
            .collect()
    }
}

impl CodeBlockSyntax {
    pub fn participates_in_root(&self) -> bool {
        self.info()
            .is_some_and(|info| matches!(info.scope, crate::document::CodeFenceScope::Root))
    }

    /// The fence's delimiters and contents, excluding neighboring whitespace.
    pub fn delimiter_range(&self) -> Option<TextRange> {
        let delimiters = self.delimiters();
        (delimiters.len() >= 2).then(|| {
            TextRange::new(
                delimiters.first().unwrap().range().start,
                delimiters.last().unwrap().range().end,
            )
        })
    }

    pub fn info_range(&self) -> Option<TextRange> {
        let start = self.delimiters().first()?.range().end;
        let end = self
            .syntax()
            .tokens()
            .into_iter()
            .find(|token| {
                matches!(
                    token.kind(),
                    SyntaxKind::Newline | SyntaxKind::CarriageReturn
                )
            })?
            .range()
            .start;
        Some(TextRange::new(start, end))
    }

    pub fn info(&self) -> Option<CodeFenceInfo> {
        let text = self.syntax().source().text(self.info_range()?).ok()?;
        let info = text.split_once('{').map_or(text.as_str(), |(info, _)| info);
        Some(CodeFenceInfo::from_info_string(info))
    }

    pub fn presentation(&self) -> Option<crate::document::CodeFencePresentation> {
        use crate::document::NodeFlags;
        if self.syntax().flags().intersects(
            NodeFlags::ERROR
                | NodeFlags::MISSING
                | NodeFlags::CONTAINS_ERROR
                | NodeFlags::CONTAINS_MISSING,
        ) {
            return None;
        }
        let mut presentation = crate::document::CodeFencePresentation::default();
        if let Some(options) = self.options() {
            for mapping in options.mappings() {
                let key = mapping.key()?.syntax().text().ok()?;
                let value = mapping.value()?.decoded_text()?;
                if key == "output" {
                    presentation.show_output = !matches!(
                        value.trim().to_ascii_lowercase().as_str(),
                        "false" | "no" | "off" | "0"
                    );
                } else {
                    presentation.styles.push((key, value));
                }
            }
        }
        if self.info()?.hidden {
            presentation.show_output = false;
        }
        Some(presentation)
    }

    pub fn options(&self) -> Option<OptionMapSyntax> {
        self.syntax().children().find_map(OptionMapSyntax::cast)
    }

    pub fn mech_code(&self) -> Option<MechCodeSyntax> {
        self.syntax().children().find_map(MechCodeSyntax::cast)
    }

    pub fn delimiters(&self) -> Vec<SyntaxToken> {
        self.syntax()
            .tokens()
            .into_iter()
            .filter(|token| {
                matches!(
                    token.kind(),
                    SyntaxKind::GraveCodeBlockSigil | SyntaxKind::TildeCodeBlockSigil
                )
            })
            .collect()
    }
}

impl EvalInlineMechCodeSyntax {
    pub fn expression(&self) -> Option<ExpressionSyntax> {
        self.syntax().children().find_map(ExpressionSyntax::cast)
    }
}

impl ContextSendSyntax {
    pub fn target(&self) -> Option<VariableSyntax> {
        self.syntax().children().find_map(VariableSyntax::cast)
    }

    pub fn expression(&self) -> Option<ExpressionSyntax> {
        self.syntax().children().find_map(ExpressionSyntax::cast)
    }
}

impl MechCodeSyntax {
    pub fn items(&self) -> Vec<MechCodeAltSyntax> {
        self.syntax()
            .children()
            .filter_map(MechCodeAltSyntax::cast)
            .collect()
    }
}

impl MechCodeAltSyntax {
    pub fn value(&self) -> Option<SyntaxNode> {
        self.syntax().children().next()
    }
}

impl SliceRefSyntax {
    pub fn stem(&self) -> Option<SliceStemSyntax> {
        self.syntax().children().find_map(SliceStemSyntax::cast)
    }

    pub fn subscripts(&self) -> Option<SubscriptListSyntax> {
        self.syntax().children().find_map(SubscriptListSyntax::cast)
    }
}

impl OpAssignSyntax {
    pub fn target(&self) -> Option<SliceRefSyntax> {
        self.syntax().children().find_map(SliceRefSyntax::cast)
    }

    pub fn operator(&self) -> Option<OpAssignOperatorSyntax> {
        self.syntax()
            .children()
            .find_map(OpAssignOperatorSyntax::cast)
    }

    pub fn value(&self) -> Option<ExpressionSyntax> {
        self.syntax().children().find_map(ExpressionSyntax::cast)
    }
}

impl VariableAssignSyntax {
    pub fn target(&self) -> Option<SliceRefSyntax> {
        self.syntax().children().find_map(SliceRefSyntax::cast)
    }

    pub fn value(&self) -> Option<ExpressionSyntax> {
        self.syntax().children().find_map(ExpressionSyntax::cast)
    }
}

fn collect_sections(node: &SyntaxNode, output: &mut Vec<SectionSyntax>) {
    for child in node.children() {
        if let Some(section) = SectionSyntax::cast(child.clone()) {
            output.push(section);
        } else if child.kind() == SyntaxKind::Body {
            collect_sections(&child, output);
        }
    }
}

impl OptionMapSyntax {
    pub fn mappings(&self) -> Vec<crate::document::OptionMappingSyntax> {
        self.syntax()
            .children()
            .filter_map(crate::document::OptionMappingSyntax::cast)
            .collect()
    }
}

impl crate::document::OptionMappingSyntax {
    pub fn key(&self) -> Option<IdentifierSyntax> {
        self.syntax().children().find_map(IdentifierSyntax::cast)
    }
    pub fn value(&self) -> Option<crate::document::OptionValueSyntax> {
        self.syntax()
            .children()
            .find_map(crate::document::OptionValueSyntax::cast)
    }
}

impl crate::document::OptionValueSyntax {
    pub fn decoded_text(&self) -> Option<alloc::string::String> {
        if let Some(string) = self
            .syntax()
            .children()
            .find_map(crate::document::StringLiteralSyntax::cast)
        {
            return string.decoded_text();
        }
        self.syntax()
            .children()
            .find_map(IdentifierSyntax::cast)?
            .syntax()
            .text()
            .ok()
    }
}

impl TupleDestructureSyntax {
    pub fn names(&self) -> Vec<IdentifierSyntax> {
        self.syntax()
            .children()
            .filter_map(IdentifierSyntax::cast)
            .collect()
    }

    pub fn value(&self) -> Option<ExpressionSyntax> {
        self.syntax().children().find_map(ExpressionSyntax::cast)
    }
}
