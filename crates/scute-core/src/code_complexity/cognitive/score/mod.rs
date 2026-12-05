//! Scores an outline: one walk, the recursion among the calls it found, then each scored
//! function's evidence.

mod evidence;
mod malformed;
mod names;
mod recursion;
mod stack;
mod walk;

use std::collections::HashMap;

pub use evidence::{
    Evidence, FunctionRef, FunctionScore, Increment, IncrementKind, Level, LevelKind, Levels,
};
pub use malformed::MalformedOutline;

use super::outline::{FunctionId, Mark, Outline};
use walk::Scored;

/// Every scored function of the outline with its evidence, in source order, or what makes the
/// outline impossible to score.
pub fn score(outline: &Outline) -> Result<Vec<FunctionScore>, MalformedOutline> {
    let walked = walk::walk(outline)?;
    let cycles = recursion::entries(&walked.calls, &walked.functions);
    Ok(assemble(
        walked.scored,
        walked.entries.into_iter().chain(cycles),
    ))
}

/// An increment, owned by the scored function it belongs to.
pub struct Entry {
    owner: FunctionId,
    /// Where it's charged, to sort entries in source order.
    byte: usize,
    evidence: Evidence,
}

impl Entry {
    /// An increment owned by `owner`, located and labelled by `mark`.
    pub fn at(owner: FunctionId, mark: &Mark, increment: Increment) -> Self {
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

/// Each scored function with its entries in source order, summed. Entries at the same
/// position keep the order they were charged in, so a structure's entry comes before the
/// entry for its nesting. Functions whose names are written at the same place come in the
/// order they start.
fn assemble(mut scored: Vec<Scored>, entries: impl Iterator<Item = Entry>) -> Vec<FunctionScore> {
    let mut entries: Vec<Entry> = entries.collect();
    entries.sort_by_key(|entry| entry.byte);
    let mut owned: HashMap<FunctionId, Vec<Evidence>> = HashMap::new();
    for entry in entries {
        owned.entry(entry.owner).or_default().push(entry.evidence);
    }
    scored.sort_by_key(|function| (function.location.byte, function.start));
    scored
        .into_iter()
        .map(|function| {
            let evidence = owned.remove(&function.id).unwrap_or_default();
            FunctionScore {
                name: function.name,
                line: function.location.line,
                score: evidence.iter().map(|entry| u64::from(entry.amount())).sum(),
                evidence,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
