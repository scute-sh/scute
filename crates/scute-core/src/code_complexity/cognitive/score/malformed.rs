//! What can be wrong with an outline: it isn't a tree of the elements it lists, or a call's
//! candidate isn't a function.

use std::fmt;

use crate::code_complexity::cognitive::outline::{ElementId, FunctionId};

/// An outline the scorer can't score, naming the element that breaks it and what holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MalformedOutline {
    /// An id names no element of the outline: the root, a part, plain code or a candidate.
    MissingElement { id: ElementId, holder: Holder },
    /// Two elements hold the same element, or an element holds itself, directly or not.
    HeldTwice {
        id: ElementId,
        first: Holder,
        second: Holder,
    },
    /// Nothing reached from the root holds the element.
    Unreached { id: ElementId },
    /// A call's candidate is an element that isn't a function.
    CandidateNotAFunction {
        call: ElementId,
        candidate: FunctionId,
    },
}

/// What holds an element: another element, or the outline, as its root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    Root,
    Element(ElementId),
}

impl fmt::Display for MalformedOutline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingElement { id, holder } => write!(
                f,
                "{holder} refers to element {id}, which isn't in the outline"
            ),
            Self::HeldTwice { id, first, second } => write!(
                f,
                "element {id} is held by {first} and again by {second}: the outline isn't a tree"
            ),
            Self::Unreached { id } => {
                write!(f, "element {id} isn't reached from the outline's root")
            }
            Self::CandidateNotAFunction { call, candidate } => write!(
                f,
                "call {call} names element {candidate} as a candidate, which isn't a function"
            ),
        }
    }
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root => write!(f, "the outline's root"),
            Self::Element(id) => write!(f, "element {id}"),
        }
    }
}

impl std::error::Error for MalformedOutline {}
