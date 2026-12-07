//! Scores an outline: one walk, the recursion among the calls it found, then each scored
//! function's evidence.

mod entry;
mod evidence;
mod malformed;
mod names;
mod recursion;
mod stack;
mod walk;

use std::collections::{HashMap, HashSet};

pub use evidence::{
    Cycle, Evidence, FunctionRef, FunctionScore, Increment, IncrementType, Level, Levels,
    NotScored, NotScoredReason, Region, ReportedName, Scores,
};
pub use malformed::{Holder, MalformedOutline};

use super::outline::{FunctionId, Outline};
use entry::Entry;
use walk::Scored;

/// How many levels functions may nest inside a scored function. A function whose functions nest
/// deeper isn't scored, which keeps the cost of the recursion bounded.
pub const FUNCTION_NESTING_LIMIT: usize = 256;

/// How many functions that each lead to all the others through their calls get a cycle traced
/// through them. Past it, each of them is still charged, without a cycle, which keeps the cost of
/// the recursion bounded.
pub const CYCLE_TRACING_LIMIT: usize = 256;

/// Every function of the outline that no function encloses, scored with its evidence or not
/// scored with the reason, in source order, or what makes the outline impossible to score.
pub fn score(outline: &Outline) -> Result<Scores, MalformedOutline> {
    let walked = walk::walk(outline)?;
    let cycles = recursion::entries(&walked.calls, &walked.functions)?;
    Ok(assemble(
        walked.scored,
        &walked.too_deep,
        walked.entries.into_iter().chain(cycles),
    ))
}

/// Each scored function with its entries in source order, summed. Entries at the same
/// position keep the order they were charged in, so a structure's entry comes before the
/// entry for its nesting. Functions whose names are written at the same place come in the
/// order they start.
fn assemble(
    mut functions: Vec<Scored>,
    too_deep: &HashSet<FunctionId>,
    entries: impl Iterator<Item = Entry>,
) -> Scores {
    let mut entries: Vec<Entry> = entries.collect();
    entries.sort_by_key(|entry| entry.byte);
    let mut owned: HashMap<FunctionId, Vec<Evidence>> = HashMap::new();
    for entry in entries {
        owned.entry(entry.owner).or_default().push(entry.evidence);
    }
    functions.sort_by_key(|function| (function.location.byte, function.start.byte));
    let (not_scored, scored): (Vec<Scored>, Vec<Scored>) = functions
        .into_iter()
        .partition(|function| too_deep.contains(&function.id));
    Scores {
        scored: scored
            .into_iter()
            .map(|function| {
                let evidence = owned.remove(&function.id).unwrap_or_default();
                function_score(function, evidence)
            })
            .collect(),
        not_scored: not_scored.into_iter().map(nested_too_deep).collect(),
    }
}

fn function_score(function: Scored, evidence: Vec<Evidence>) -> FunctionScore {
    FunctionScore {
        name: function.name,
        line: function.location.line,
        score: evidence.iter().map(|entry| u64::from(entry.amount())).sum(),
        evidence,
    }
}

fn nested_too_deep(function: Scored) -> NotScored {
    NotScored {
        name: function.name,
        line: function.location.line,
        reason: NotScoredReason::FunctionsNestedTooDeep {
            limit: FUNCTION_NESTING_LIMIT,
        },
    }
}

#[cfg(test)]
mod tests;
