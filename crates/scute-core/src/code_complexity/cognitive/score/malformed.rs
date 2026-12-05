//! What can be wrong with an outline: it isn't a tree of the elements it lists, or a call's
//! candidate isn't a function.

use std::fmt;

use crate::code_complexity::cognitive::outline::{ElementId, FunctionId};

/// An outline the scorer can't score, naming the element that breaks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MalformedOutline {
    /// An id names no element of the outline: the root, a part, plain code or a candidate.
    MissingElement { id: ElementId },
    /// An element is reached a second time: two elements hold it, or it holds itself.
    ReachedTwice { id: ElementId },
    /// A call's candidate is an element that isn't a function.
    CandidateNotAFunction {
        call: ElementId,
        candidate: FunctionId,
    },
}

impl fmt::Display for MalformedOutline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingElement { id } => write!(f, "element {id} isn't in the outline"),
            Self::ReachedTwice { id } => {
                write!(f, "element {id} is held twice: the outline isn't a tree")
            }
            Self::CandidateNotAFunction { call, candidate } => {
                write!(
                    f,
                    "call {call} names element {candidate} as a candidate, which isn't a function"
                )
            }
        }
    }
}

impl std::error::Error for MalformedOutline {}
