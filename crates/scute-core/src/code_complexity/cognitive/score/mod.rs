mod evidence;
mod facts;
mod recursion;
mod walk;

pub use evidence::{Detail, Evidence, FunctionRef, FunctionScore, Level, LevelKind};

use super::outline::Outline;

pub fn score(outline: &Outline) -> Vec<FunctionScore> {
    let facts = facts::Facts::gather(outline);
    let mut walked = walk::walk(outline, &facts);
    let recursion = recursion::entries(&walked, &facts);
    walked.entries.extend(recursion);
    evidence::assemble(outline, walked)
}

#[cfg(test)]
mod tests;
