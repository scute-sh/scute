mod evidence;
mod names;
mod recursion;
mod walk;

pub use evidence::{
    Detail, Evidence, FunctionRef, FunctionScore, IncrementKind, Level, LevelKind, Rule,
};

use super::outline::Outline;

/// R1 to R14 over one outline: a pre-pass that locates and names every function, one walk from
/// the root, recursion over the calls the walk collected, then assembly. Each scored function
/// comes with its evidence, in source order.
pub fn score(outline: &Outline) -> Vec<FunctionScore> {
    let names = names::FunctionNames::of(outline);
    let mut walked = walk::walk(outline, &names);
    let recursion = recursion::entries(&walked, &names);
    walked.entries.extend(recursion);
    evidence::assemble(&names, walked)
}

#[cfg(test)]
mod tests;
