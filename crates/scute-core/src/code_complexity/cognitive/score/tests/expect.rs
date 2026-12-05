//! Assertions on scores. Evidence is written one entry per string, `line kind +amount label`,
//! then what the entry counts in parentheses: its levels, its connective, its target or its
//! cycle.

use crate::code_complexity::cognitive::kind::{Connective, Target};
use crate::code_complexity::cognitive::outline::Outline;
use crate::code_complexity::cognitive::score::{
    Evidence, FunctionRef, FunctionScore, Increment, IncrementKind, Level, LevelKind, Levels, score,
};

/// The outline's scores, which a test expects to be well formed.
pub fn scored(outline: &Outline) -> Vec<FunctionScore> {
    score(outline).unwrap_or_else(|malformed| panic!("a malformed outline: {malformed}"))
}

/// Asserts each scored function, written `name @line: score`, in the order reported.
pub fn assert_scores<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(summary(&scored(outline)), expected);
}

/// Asserts the evidence of the outline's only scored function, one entry per string.
pub fn assert_evidence<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(evidence(outline), expected);
}

/// Asserts the evidence of the scored function reported as `name`.
pub fn assert_function_evidence<const N: usize>(
    outline: &Outline,
    name: &str,
    expected: [&str; N],
) {
    let scores = scored(outline);
    let function = scores
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no function reported as {name} in {:?}", summary(&scores)));
    let evidence: Vec<String> = function.evidence.iter().map(render).collect();
    assert_eq!(evidence, expected, "evidence of {name}");
}

/// The labels of the levels of each nesting entry, outermost first, joined by ` > `.
pub fn level_labels(function: &FunctionScore) -> Vec<String> {
    function
        .evidence
        .iter()
        .filter_map(|entry| match &entry.increment {
            Increment::Nesting(levels) => Some(
                levels
                    .iter()
                    .map(|l| l.label.to_string())
                    .collect::<Vec<_>>()
                    .join(" > "),
            ),
            _ => None,
        })
        .collect()
}

fn summary(scores: &[FunctionScore]) -> Vec<String> {
    scores
        .iter()
        .map(|s| format!("{} @{}: {}", s.name, s.line, s.score))
        .collect()
}

fn evidence(outline: &Outline) -> Vec<String> {
    let scores = scored(outline);
    let [only] = scores.as_slice() else {
        panic!("expected one scored function, got {:?}", summary(&scores));
    };
    only.evidence.iter().map(render).collect()
}

fn render(entry: &Evidence) -> String {
    let line = format!(
        "{} {} +{} {}",
        entry.line,
        kind_name(entry.kind()),
        entry.amount(),
        entry.label
    );
    match &entry.increment {
        Increment::Structure | Increment::Else => line,
        Increment::Nesting(levels) => format!("{line} ({})", nesting(levels)),
        Increment::Jump(Target::Label(label)) => format!("{line} (label {label})"),
        Increment::Jump(Target::Levels(levels)) => format!("{line} ({levels} levels)"),
        Increment::Recursion(cycle_members) => format!("{line} ({})", cycle(cycle_members)),
        Increment::Run(connective) => format!("{line} ({})", connective_name(*connective)),
    }
}

/// Levels named by their kind and the words of the structure that opened them:
/// `loop body 'for' › if branch 'if'`.
fn nesting(levels: &Levels) -> String {
    let names: Vec<String> = levels.iter().map(level_name).collect();
    names.join(" › ")
}

fn kind_name(kind: IncrementKind) -> &'static str {
    match kind {
        IncrementKind::Structural => "structural",
        IncrementKind::Nesting => "nesting",
        IncrementKind::Hybrid => "hybrid",
        IncrementKind::Fundamental => "fundamental",
    }
}

fn level_name(level: &Level) -> String {
    format!("{} '{}'", region_name(level.kind), level.label)
}

fn region_name(kind: LevelKind) -> &'static str {
    match kind {
        LevelKind::IfBranch => "if branch",
        LevelKind::ElseIfBranch => "else-if branch",
        LevelKind::ElseBranch => "else branch",
        LevelKind::TernaryThen => "ternary then-branch",
        LevelKind::TernaryElse => "ternary else-branch",
        LevelKind::SwitchCases => "switch cases",
        LevelKind::LoopBody => "loop body",
        LevelKind::CatchBody => "catch body",
        LevelKind::FunctionBody => "function body",
    }
}

fn cycle(members: &[FunctionRef]) -> String {
    let names: Vec<String> = members
        .iter()
        .map(|f| format!("{} @{}", f.name, f.line))
        .collect();
    names.join(" > ")
}

fn connective_name(connective: Connective) -> &'static str {
    match connective {
        Connective::Conjunction => "conjunction",
        Connective::Disjunction => "disjunction",
        Connective::ExclusiveOr => "exclusive-or",
    }
}
