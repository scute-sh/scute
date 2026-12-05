//! Cognitive Complexity, scored on an outline that no language shapes.
//!
//! An outline holds a file's code as elements of the model's concepts (`kind`, `outline`).
//! The scorer (`score`) applies every rule of the model to it, the same way for every outline.

pub mod kind;
pub mod outline;
pub mod score;
