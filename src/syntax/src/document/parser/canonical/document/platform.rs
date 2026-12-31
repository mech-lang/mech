//! Handwritten Platform additions to the generated document productions.
//! They run in the same continuation as every other rule, including during
//! streaming and incremental parsing.
use super::{DocumentRule, GrammarExpression as E, rules::*};
use E::{Choice as C, Literal as L, Optional as Opt, Rule as R, Sequence as S, ZeroOrMore as Many};

const SEPARATOR: E = C(&[R(WHITESPACE1), R(STATEMENT_SEPARATOR)]);
const LOCAL: E = C(&[R(FUNCTION_DEFINE), R(STATEMENT)]);
const INPUT: E = S(&[Opt(&R(AT)), R(IDENTIFIER), R(KIND_ANNOTATION)]);
const KIND: E = S(&[
    C(&[
        S(&[R(LEFT_ANGLE), R(IDENTIFIER), R(RIGHT_ANGLE)]),
        R(KIND_ANNOTATION),
    ]),
    C(&[
        R(DEFINE_OPERATOR),
        S(&[R(WHITESPACE0), L("::="), R(WHITESPACE0)]),
    ]),
    C(&[R(KIND_ANNOTATION), R(LITERAL)]),
]);
const ANONYMOUS_RESULT: E = S(&[
    R(OUTPUT_OPERATOR),
    R(WHITESPACE0),
    R(KIND_ANNOTATION),
    R(DEFINE_OPERATOR),
    Many(&S(&[LOCAL, SEPARATOR])),
    R(EXPRESSION),
    Opt(&R(PERIOD)),
]);
const ARM: E = S(&[
    R(WHITESPACE0),
    C(&[R(BOX_T_LEFT), R(BOX_BL), R(BAR)]),
    R(WHITESPACE0),
    C(&[
        S(&[
            R(PATTERN),
            R(WHITESPACE0),
            Opt(&S(&[
                C(&[L("if"), R(BAR)]),
                R(WHITESPACE1),
                R(EXPRESSION),
                R(WHITESPACE0),
            ])),
            R(OUTPUT_OPERATOR),
            R(WHITESPACE0),
            R(EXPRESSION),
        ]),
        R(EXPRESSION),
    ]),
    Opt(&SEPARATOR),
]);

pub(super) fn expression(spec: &DocumentRule) -> &E {
    match spec.rule {
        KIND_DEFINE => &KIND,
        FUNCTION_ARG => &INPUT,
        FUNCTION_DEFINE_EXPRESSION => &ANONYMOUS_RESULT,
        FUNCTION_MATCH_ARM => &ARM,
        _ => &spec.expression,
    }
}
