//! Outlines far deeper than handwritten code goes, as generated code writes them. Each outline is
//! built element by element, so nothing but the scorer runs deep, on a test thread's stack.

use super::builder::mark;
use super::expect::{assert_scores, scored};
use super::writer::Writer;
use crate::code_complexity::cognitive::kind::{
    Call, Conditional, Connective, ElsePart, Function, Grouping, Kind, Logical, Naming, Neutral,
    Operator, Ternary,
};
use crate::code_complexity::cognitive::outline::ElementId;
use crate::code_complexity::cognitive::score::ReportedName;

const DEPTH: u32 = 100_000;

#[test]
fn scores_else_if_chain_of_a_hundred_thousand_clauses() {
    let mut outline = Writer::default();
    let mut next = None;
    for line in (2..DEPTH + 2).rev() {
        let else_part = next.map(|conditional| ElsePart {
            keyword: Some(mark(line + 1, "else")),
            is_block: false,
            content: vec![conditional],
        });
        next = Some(outline.push(Kind::Conditional(Conditional {
            keyword: mark(line, "if"),
            then_branch: vec![],
            else_part,
        })));
    }
    let outline = outline.function_holding(next.into_iter().collect());

    assert_scores(&outline, [format!("f @1: {DEPTH}").as_str()]);
}

#[test]
fn scores_expression_of_a_hundred_thousand_operators() {
    let mut outline = Writer::default();
    let mut expression = outline.plain();
    for line in 2..DEPTH + 2 {
        let connective = if line % 2 == 0 {
            Connective::Conjunction
        } else {
            Connective::Disjunction
        };
        let operand = outline.plain();
        let operator = Operator {
            mark: mark(line, "op"),
            connective,
        };
        expression = outline.push_with_rest(
            Kind::Logical(Logical {
                operators: vec![operator],
            }),
            vec![expression, operand],
        );
    }
    let outline = outline.function_holding(vec![expression]);

    assert_scores(&outline, [format!("f @1: {DEPTH}").as_str()]);
}

#[test]
fn scores_conditional_under_a_hundred_thousand_nested_blocks_at_depth_zero() {
    let mut outline = Writer::default();
    let mut code = outline.conditional(DEPTH + 2);
    for _ in 0..DEPTH {
        code = outline.push_with_rest(Kind::Neutral(Neutral { parts: vec![] }), vec![code]);
    }
    let outline = outline.function_holding(vec![code]);

    assert_scores(&outline, ["f @1: 1"]);
}

#[test]
fn scores_conditional_under_a_hundred_thousand_claimed_neutral_parts_at_depth_zero() {
    let mut outline = Writer::default();
    let mut code = outline.conditional(DEPTH + 2);
    for _ in 0..DEPTH {
        code = outline.push(Kind::Neutral(Neutral { parts: vec![code] }));
    }
    let outline = outline.function_holding(vec![code]);

    assert_scores(&outline, ["f @1: 1"]);
}

#[test]
fn scores_conditional_at_the_end_of_a_hundred_thousand_chained_calls() {
    let mut outline = Writer::default();
    let mut code = outline.conditional(DEPTH + 2);
    for line in 2..DEPTH + 2 {
        let call = Kind::Call(Call {
            mark: mark(line, "next(…)"),
            candidates: vec![],
        });
        code = outline.push_with_rest(call, vec![code]);
    }
    let outline = outline.function_holding(vec![code]);

    assert_scores(&outline, ["f @1: 1"]);
}

#[test]
fn scores_a_hundred_thousand_ternaries_each_in_the_last_ones_else_branch() {
    let mut outline = Writer::default();
    let mut code = outline.plain();
    for line in (2..DEPTH + 2).rev() {
        code = outline.push(Kind::Ternary(Ternary {
            operator: mark(line, "?"),
            then_branch: vec![],
            else_branch: vec![code],
        }));
    }
    let outline = outline.function_holding(vec![code]);

    let depth = u64::from(DEPTH);
    let score = depth + depth * (depth - 1) / 2;
    assert_scores(&outline, [format!("f @1: {score}").as_str()]);
}

#[test]
fn reports_function_holding_a_hundred_thousand_nested_functions_that_call_themselves_unscored() {
    let mut outline = Writer::default();
    let mut code = vec![];
    for line in (2..DEPTH + 2).rev() {
        let itself = ElementId::new(outline.next_id().index() + 1);
        let call = outline.push(Kind::Call(Call {
            mark: mark(line, "self(…)"),
            candidates: vec![itself],
        }));
        code = vec![outline.push(Kind::Function(Function {
            mark: mark(line, "lambda"),
            naming: Naming::default(),
            header: vec![],
            body: code.into_iter().chain([call]).collect(),
        }))];
    }
    let outline = outline.function_holding(code);

    assert_scores(
        &outline,
        ["f @1: not scored (functions nested deeper than 256 levels)"],
    );
}

#[test]
fn names_functions_of_a_hundred_thousand_nested_named_groupings() {
    let mut outline = Writer::default();
    let mut inner = vec![];
    for line in (2..DEPTH + 2).rev() {
        let function = outline.push(Kind::Function(Function {
            mark: mark(line, "function"),
            naming: Naming::default(),
            header: vec![],
            body: vec![],
        }));
        inner.push(function);
        inner = vec![outline.push_with_rest(
            Kind::Grouping(Grouping {
                naming: Naming {
                    declared: Some(mark(line, "G")),
                    ..Naming::default()
                },
            }),
            inner,
        )];
    }
    let outline = outline.file_holding(inner);

    let scores = scored(&outline);
    let innermost: Option<&ReportedName> = scores.last().map(|function| &function.name);
    let innermost = innermost.map(|name| name.parts().count());
    assert_eq!(
        (scores.len(), innermost),
        (DEPTH as usize, Some(DEPTH as usize + 1))
    );
}
