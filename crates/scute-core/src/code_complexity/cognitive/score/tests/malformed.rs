//! Outlines that aren't a tree of their own elements, or whose calls name something that isn't a
//! function: the scorer reports the element that breaks the outline, and what holds it, instead
//! of scoring it.

use test_case::test_case;

use super::builder::{and, mark};
use super::writer::Writer;
use crate::code_complexity::cognitive::kind::{
    Call, Conditional, ElsePart, Kind, Logical, Neutral,
};
use crate::code_complexity::cognitive::outline::{ElementId, Outline};
use crate::code_complexity::cognitive::score::{Holder, MalformedOutline, score};

#[test]
fn reports_an_id_that_names_no_element_with_the_element_holding_it() {
    let mut writer = Writer::default();
    let missing = ElementId::new(999);
    let function = writer.function(vec![missing]);
    let outline = writer.file_holding(vec![function]);

    assert_malformed(
        &outline,
        MalformedOutline::MissingElement {
            id: missing,
            holder: Holder::Element(function),
        },
    );
}

#[test]
fn reports_a_root_that_names_no_element() {
    let missing = ElementId::new(0);
    let outline = Outline {
        elements: vec![],
        root: missing,
    };

    assert_malformed(
        &outline,
        MalformedOutline::MissingElement {
            id: missing,
            holder: Holder::Root,
        },
    );
}

#[test]
fn reports_an_element_two_elements_hold_with_both_holders() {
    let mut writer = Writer::default();
    let shared = writer.conditional(3);
    let first = writer.function(vec![shared]);
    let second = writer.function(vec![shared]);
    let outline = writer.file_holding(vec![first, second]);

    assert_malformed(
        &outline,
        MalformedOutline::HeldTwice {
            id: shared,
            first: Holder::Element(first),
            second: Holder::Element(second),
        },
    );
}

#[test]
fn reports_an_element_that_holds_itself() {
    let mut writer = Writer::default();
    let itself = writer.next_id();
    writer.push(Kind::Neutral(Neutral {
        parts: vec![itself],
    }));
    let function = writer.function(vec![itself]);
    let outline = writer.file_holding(vec![function]);

    assert_malformed(
        &outline,
        MalformedOutline::HeldTwice {
            id: itself,
            first: Holder::Element(function),
            second: Holder::Element(itself),
        },
    );
}

#[test]
fn reports_parentheses_that_hold_themselves_inside_an_expression() {
    let mut writer = Writer::default();
    let parentheses = writer.next_id();
    writer.push_with_rest(Kind::Parentheses, vec![parentheses]);
    let operand = writer.plain();
    let expression = writer.push_with_rest(
        Kind::Logical(Logical {
            operators: vec![and((2, 3))],
        }),
        vec![operand, parentheses],
    );
    let function = writer.function(vec![expression]);
    let outline = writer.file_holding(vec![function]);

    assert_malformed(
        &outline,
        MalformedOutline::HeldTwice {
            id: parentheses,
            first: Holder::Element(expression),
            second: Holder::Element(parentheses),
        },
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
    let function = writer.function(vec![conditional]);
    let outline = writer.file_holding(vec![function]);

    assert_malformed(
        &outline,
        MalformedOutline::HeldTwice {
            id: conditional,
            first: Holder::Element(function),
            second: Holder::Element(conditional),
        },
    );
}

#[test]
fn reports_an_element_the_root_never_reaches() {
    let mut writer = Writer::default();
    let unreached = writer.plain();
    let outline = writer.function_holding(vec![]);

    assert_malformed(&outline, MalformedOutline::Unreached { id: unreached });
}

#[test]
fn reports_a_function_only_a_call_names_as_unreached() {
    let mut writer = Writer::default();
    let candidate = writer.function(vec![]);
    let call = writer.push(Kind::Call(Call {
        mark: mark(2, "go(…)"),
        candidates: vec![candidate],
    }));
    let outline = writer.function_holding(vec![call]);

    assert_malformed(&outline, MalformedOutline::Unreached { id: candidate });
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

    assert_malformed(
        &outline,
        MalformedOutline::CandidateNotAFunction {
            call,
            candidate: not_a_function,
        },
    );
}

#[test]
fn reports_a_call_candidate_that_names_no_element_with_the_call() {
    let mut writer = Writer::default();
    let missing = ElementId::new(999);
    let call = writer.push(Kind::Call(Call {
        mark: mark(2, "go(…)"),
        candidates: vec![missing],
    }));
    let outline = writer.function_holding(vec![call]);

    assert_malformed(
        &outline,
        MalformedOutline::MissingElement {
            id: missing,
            holder: Holder::Element(call),
        },
    );
}

#[test_case(
    MalformedOutline::MissingElement { id: ElementId::new(9), holder: Holder::Element(ElementId::new(2)) },
    "element #2 refers to element #9, which isn't in the outline" ;
    "an element that names no element"
)]
#[test_case(
    MalformedOutline::MissingElement { id: ElementId::new(0), holder: Holder::Root },
    "the outline's root refers to element #0, which isn't in the outline" ;
    "a root that names no element"
)]
#[test_case(
    MalformedOutline::HeldTwice {
        id: ElementId::new(7),
        first: Holder::Element(ElementId::new(3)),
        second: Holder::Element(ElementId::new(5)),
    },
    "element #7 is held by element #3 and again by element #5: the outline isn't a tree" ;
    "an element held twice"
)]
#[test_case(
    MalformedOutline::Unreached { id: ElementId::new(4) },
    "element #4 isn't reached from the outline's root" ;
    "an element never reached"
)]
#[test_case(
    MalformedOutline::CandidateNotAFunction { call: ElementId::new(6), candidate: ElementId::new(1) },
    "call #6 names element #1 as a candidate, which isn't a function" ;
    "a candidate that isn't a function"
)]
fn names_what_breaks_the_outline_in_its_message(malformed: MalformedOutline, message: &str) {
    assert_eq!(malformed.to_string(), message);
}

fn assert_malformed(outline: &Outline, expected: MalformedOutline) {
    assert_eq!(score(outline), Err(expected));
}
