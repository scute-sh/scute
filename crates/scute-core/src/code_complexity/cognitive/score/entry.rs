//! The increments the walk and the recursion charge, before they're assembled per function.

use super::evidence::{Evidence, Increment};
use crate::code_complexity::cognitive::outline::{FunctionId, Mark};

/// An increment, owned by the scored function it belongs to.
pub(super) struct Entry {
    pub(super) owner: FunctionId,
    /// Where it's charged, to sort entries in source order.
    pub(super) byte: usize,
    pub(super) evidence: Evidence,
}

impl Entry {
    /// An increment owned by `owner`, located and labelled by `mark`.
    pub(super) fn at(owner: FunctionId, mark: &Mark, increment: Increment) -> Self {
        Self {
            owner,
            byte: mark.at.byte,
            evidence: Evidence {
                line: mark.at.line,
                label: mark.label.clone(),
                increment,
            },
        }
    }
}
