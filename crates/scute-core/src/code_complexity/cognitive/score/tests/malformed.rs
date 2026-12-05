//! Outlines that aren't a tree of their own elements, or whose calls name something that isn't a
//! function: the scorer reports the element that breaks the outline instead of scoring it.

use super::builder::mark;
use super::writer::Writer;
use crate::code_complexity::cognitive::kind::{
    Call, Conditional, Connective, ElsePart, Kind, Logical, Neutral, Operator,
};
use crate::code_complexity::cognitive::outline::{ElementId, Outline};
use crate::code_complexity::cognitive::score::{MalformedOutline, score};

#[test]
fn reports_an_id_that_names_no_element() {
    let missing = ElementId::new(999);
    let outline = Writer::default().function_holding(vec![missing]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::MissingElement { id: missing })
    );
}

#[test]
fn reports_a_root_that_names_no_element() {
    let missing = ElementId::new(0);
    let outline = Outline {
        elements: vec![],
        root: missing,
    };

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::MissingElement { id: missing })
    );
}

#[test]
fn reports_an_element_two_elements_hold() {
    let mut writer = Writer::default();
    let shared = writer.conditional(2);
    let outline = writer.function_holding(vec![shared, shared]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::ReachedTwice { id: shared })
    );
}

#[test]
fn reports_an_element_that_holds_itself() {
    let mut writer = Writer::default();
    let itself = writer.next_id();
    writer.push(Kind::Neutral(Neutral {
        parts: vec![itself],
    }));
    let outline = writer.function_holding(vec![itself]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::ReachedTwice { id: itself })
    );
}

#[test]
fn reports_parentheses_that_hold_themselves_inside_an_expression() {
    let mut writer = Writer::default();
    let parentheses = writer.next_id();
    writer.push_with_rest(Kind::Parentheses, vec![parentheses]);
    let operand = writer.plain();
    let and = Operator {
        mark: mark(2, "&&"),
        connective: Connective::Conjunction,
    };
    let expression = writer.push_with_rest(
        Kind::Logical(Logical {
            operators: vec![and],
        }),
        vec![operand, parentheses],
    );
    let outline = writer.function_holding(vec![expression]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::ReachedTwice { id: parentheses })
    );
}

#[test]
fn reports_a_conditional_whose_else_part_holds_it() {
    let mut writer = Writer::default();
    let conditional = writer.next_id();
    writer.push(Kind::Conditional(Conditional {
        keyword: mark(2, "if"),
        then_branch: vec![],
        else_part: Some(ElsePart {
            keyword: Some(mark(3, "else")),
            is_block: false,
            content: vec![conditional],
        }),
    }));
    let outline = writer.function_holding(vec![conditional]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::ReachedTwice { id: conditional })
    );
}

#[test]
fn reports_a_call_candidate_that_is_no_function() {
    let mut writer = Writer::default();
    let not_a_function = writer.plain();
    let call = writer.push(Kind::Call(Call {
        mark: mark(2, "go(…)"),
        candidates: vec![not_a_function],
    }));
    let outline = writer.function_holding(vec![not_a_function, call]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::CandidateNotAFunction {
            call,
            candidate: not_a_function,
        })
    );
}

#[test]
fn reports_a_call_candidate_that_names_no_element() {
    let mut writer = Writer::default();
    let missing = ElementId::new(999);
    let call = writer.push(Kind::Call(Call {
        mark: mark(2, "go(…)"),
        candidates: vec![missing],
    }));
    let outline = writer.function_holding(vec![call]);

    assert_eq!(
        score(&outline),
        Err(MalformedOutline::MissingElement { id: missing })
    );
}

#[test]
fn names_the_element_that_breaks_the_outline_in_its_message() {
    let malformed = MalformedOutline::ReachedTwice {
        id: ElementId::new(7),
    };

    assert_eq!(
        malformed.to_string(),
        "element #7 is held twice: the outline isn't a tree"
    );
}
