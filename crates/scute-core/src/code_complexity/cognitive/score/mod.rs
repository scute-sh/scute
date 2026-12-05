mod evidence;
mod walk;

pub use evidence::{Detail, Evidence, FunctionScore, Level, LevelKind};

use super::outline::Outline;

pub fn score(outline: &Outline) -> Vec<FunctionScore> {
    evidence::assemble(outline, walk::walk(outline))
}

#[cfg(test)]
mod tests;
