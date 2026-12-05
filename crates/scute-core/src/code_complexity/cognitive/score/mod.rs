mod evidence;
mod facts;
mod recursion;
mod walk;

pub use evidence::{
    Detail, Evidence, FunctionRef, FunctionScore, IncrementKind, Level, LevelKind, Rule,
};

use super::outline::Outline;

/// R1 to R14 over one outline: a pre-pass that locates and names every function, one walk from
/// the root, recursion over the calls the walk collected, then assembly. Each scored function
/// comes with its evidence, in the order the walk meets them.
pub fn score(outline: &Outline) -> Vec<FunctionScore> {
    let facts = facts::Facts::gather(outline);
    let mut walked = walk::walk(outline, &facts);
    let recursion = recursion::entries(&walked, &facts);
    walked.entries.extend(recursion);
    evidence::assemble(&facts, walked)
}

#[cfg(test)]
mod tests;
