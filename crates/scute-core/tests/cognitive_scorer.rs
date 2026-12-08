//! The cognitive scorer never learns which language it's scoring. These tests read the source
//! under `src/code_complexity/cognitive/`, its tests included, and fail when it names
//! tree-sitter or reaches into the crate outside its own module, where the languages live.

use std::fs;
use std::path::{Path, PathBuf};

/// The scorer's source, relative to this crate's root.
const SCORER_DIR: &str = "src/code_complexity/cognitive";

/// The scorer's module: every path into the crate stays under it.
const SCORER_MODULE: &str = "crate::code_complexity::cognitive";

#[test]
fn cognitive_scorer_names_no_tree_sitter() {
    let lines = offending_lines(|_, line| line.contains("tree_sitter"));

    assert!(
        lines.is_empty(),
        "the cognitive scorer names tree-sitter:\n{}",
        lines.join("\n")
    );
}

#[test]
fn cognitive_scorer_reaches_no_module_outside_its_own() {
    let lines = offending_lines(|file, line| {
        leaves_through_crate(line) || leaves_through_super(line, file.depth)
    });

    assert!(
        lines.is_empty(),
        "the cognitive scorer reaches outside its module:\n{}",
        lines.join("\n")
    );
}

/// A source file of the scorer.
struct ScorerFile {
    /// Relative to the scorer's directory.
    path: PathBuf,
    /// How many modules below the scorer's own module it is.
    depth: usize,
    text: String,
}

impl ScorerFile {
    /// Each of its lines that `offends`, as `path:line: text`.
    fn lines_where<'f, F>(&'f self, offends: &'f F) -> impl Iterator<Item = String> + 'f
    where
        F: Fn(&ScorerFile, &str) -> bool,
    {
        let numbered = self.text.lines().zip(1..);
        numbered
            .filter(move |(line, _)| offends(self, line))
            .map(move |(line, number)| format!("{}:{number}: {}", self.path.display(), line.trim()))
    }
}

/// Every line of the scorer's source that `offends`, as `path:line: text`.
fn offending_lines(offends: impl Fn(&ScorerFile, &str) -> bool) -> Vec<String> {
    let files = scorer_files();
    files
        .iter()
        .flat_map(|file| file.lines_where(&offends))
        .collect()
}

/// Every Rust file under the scorer's directory. Fails when there's none, so the tests can't
/// pass for a directory that moved.
fn scorer_files() -> Vec<ScorerFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCORER_DIR);
    let mut paths = vec![];
    collect_rust_files(&root, &mut paths);
    assert!(
        paths.iter().any(|path| path.ends_with("kind.rs")),
        "found no scorer source under {}",
        root.display()
    );
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("scorer source is readable");
            let relative = path
                .strip_prefix(&root)
                .expect("under the scorer's directory");
            ScorerFile {
                depth: module_depth(relative),
                path: relative.to_path_buf(),
                text,
            }
        })
        .collect()
}

fn collect_rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("scorer directory is readable") {
        let path = entry.expect("scorer directory entry is readable").path();
        if path.is_dir() {
            collect_rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// How many modules below the scorer's own module a file is: a `mod.rs` is its directory's.
fn module_depth(relative: &Path) -> usize {
    let components = relative.components().count();
    if relative.ends_with("mod.rs") {
        components - 1
    } else {
        components
    }
}

/// Whether `line` writes a path from the crate's root that leads outside the scorer's module.
fn leaves_through_crate(line: &str) -> bool {
    path_starts(line, "crate::").any(|at| !starts_with_segments(&line[at..], SCORER_MODULE))
}

/// Whether `line` climbs above the scorer's module with `super`, from `depth` modules below it.
fn leaves_through_super(line: &str, depth: usize) -> bool {
    path_starts(line, "super::").any(|at| leading_supers(&line[at..]) > depth)
}

/// Where `first` starts a path in `line`: not inside a longer name, nor after another segment.
fn path_starts<'l>(line: &'l str, first: &'l str) -> impl Iterator<Item = usize> + 'l {
    line.match_indices(first)
        .map(|(at, _)| at)
        .filter(move |&at| {
            let before = &line[..at];
            !before.ends_with("::") && !before.ends_with(is_name_char)
        })
}

/// Whether `path` starts with the segments of `prefix`, and not just with a longer name.
fn starts_with_segments(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .is_some_and(|rest| !rest.starts_with(is_name_char))
}

/// How many `super` segments `path` starts with.
fn leading_supers(path: &str) -> usize {
    path.split("::")
        .take_while(|segment| segment.split(|c| !is_name_char(c)).next() == Some("super"))
        .count()
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
