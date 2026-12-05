//! Scores an outline: names, the walk, recursion, then each function's evidence.

mod evidence;
mod names;
mod recursion;
mod stack;
mod walk;

use std::collections::HashMap;

pub use evidence::{
    Evidence, FunctionRef, FunctionScore, Increment, IncrementKind, Level, LevelKind, Levels,
};

use super::outline::{FunctionId, Outline};
use names::FunctionNames;
use walk::Entry;

/// Every scored function of the outline with its evidence, in source order. Names come first,
/// then one walk from the root, then the recursion among the calls the walk collected.
pub fn score(outline: &Outline) -> Vec<FunctionScore> {
    let names = FunctionNames::of(outline);
    let walked = walk::walk(outline);
    let cycles = recursion::entries(&walked.calls, &walked.owners, &names);
    assemble(
        &names,
        walked.scored,
        walked.entries.into_iter().chain(cycles),
    )
}

/// Each scored function with its entries in source order, summed. Entries at the same
/// position keep the order they were charged in, so a structure's entry comes before the
/// entry for its nesting.
fn assemble(
    names: &FunctionNames,
    mut scored: Vec<FunctionId>,
    entries: impl Iterator<Item = Entry>,
) -> Vec<FunctionScore> {
    let mut entries: Vec<Entry> = entries.collect();
    entries.sort_by_key(|entry| entry.at.byte);
    let mut owned: HashMap<FunctionId, Vec<Evidence>> = HashMap::new();
    for entry in entries {
        owned.entry(entry.owner).or_default().push(entry.evidence);
    }
    scored.sort_by_key(|&f| (names.location(f).at.byte, names.start(f)));
    scored
        .into_iter()
        .map(|f| {
            let evidence = owned.remove(&f).unwrap_or_default();
            FunctionScore {
                name: names.reported(f).to_owned(),
                line: names.location(f).at.line,
                score: evidence.iter().map(|entry| u64::from(entry.amount())).sum(),
                evidence,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
