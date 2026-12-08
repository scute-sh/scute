//! Assertions on scores. Evidence is written one entry per string, `line type +amount label`,
//! then what the entry counts in parentheses: its levels, its connective, its target or its
//! cycle.

use crate::code_complexity::cognitive::kind::{Connective, Target};
use crate::code_complexity::cognitive::outline::Outline;
use crate::code_complexity::cognitive::score::{
    Cycle, Evidence, FunctionRef, FunctionScore, Increment, IncrementType, Level, Levels,
    NotScoredReason, Region, Scores, score,
};

/// What the scorer reports for an outline, which a test expects to be well formed.
pub fn scores(outline: &Outline) -> Scores {
    score(outline).unwrap_or_else(|malformed| panic!("a malformed outline: {malformed}"))
}

/// The outline's scored functions.
pub fn scored(outline: &Outline) -> Vec<FunctionScore> {
    scores(outline).scored
}

/// Asserts each function reported, written `name @line: score` when it's scored, in the order
/// reported, then `name @line: not scored (reason)` for each one that isn't.
pub fn assert_scores<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(summary(&scores(outline)), expected);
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
    assert_eq!(
        function_evidence(outline, name),
        expected,
        "evidence of {name}"
    );
}

/// The evidence of the scored function reported as `name`, one entry per string.
pub fn function_evidence(outline: &Outline, name: &str) -> Vec<String> {
    let scores = scored(outline);
    let function = scores
        .iter()
        .find(|s| s.name.to_string() == name)
        .unwrap_or_else(|| {
            panic!(
                "no function scored as {name} in {:?}",
                scored_summary(&scores)
            )
        });
    function.evidence.iter().map(render).collect()
}

fn summary(scores: &Scores) -> Vec<String> {
    let not_scored = scores.not_scored.iter().map(|function| {
        let reason = match function.reason {
            NotScoredReason::FunctionsNestedTooDeep { limit } => {
                format!("functions nested deeper than {limit} levels")
            }
        };
        format!(
            "{} @{}: not scored ({reason})",
            function.name, function.line
        )
    });
    scored_summary(&scores.scored)
        .into_iter()
        .chain(not_scored)
        .collect()
}

fn scored_summary(scores: &[FunctionScore]) -> Vec<String> {
    scores
        .iter()
        .map(|s| format!("{} @{}: {}", s.name, s.line, s.score))
        .collect()
}

fn evidence(outline: &Outline) -> Vec<String> {
    let scores = scored(outline);
    let [only] = scores.as_slice() else {
        panic!(
            "expected one scored function, got {:?}",
            scored_summary(&scores)
        );
    };
    only.evidence.iter().map(render).collect()
}

fn render(entry: &Evidence) -> String {
    let line = format!(
        "{} {} +{} {}",
        entry.line,
        type_name(entry.increment_type()),
        entry.amount(),
        entry.label
    );
    match &entry.increment {
        Increment::Structure | Increment::Else => line,
        Increment::Nesting(levels) => format!("{line} ({})", nesting(levels)),
        Increment::Jump(Target::Named(label)) => format!("{line} (label {label})"),
        Increment::Jump(Target::Levels(levels)) => format!("{line} ({levels} levels)"),
        Increment::Recursion(Cycle::Traced(members)) => format!("{line} ({})", cycle(members)),
        Increment::Recursion(Cycle::Untraced { function, called }) => {
            let ends = cycle(&[function.clone(), called.clone()]);
            format!("{line} ({ends} → … → {} @{})", function.name, function.line)
        }
        Increment::Run(connective) => format!("{line} ({})", connective_name(*connective)),
    }
}

/// Levels named by their kind and the words of the structure that opened them:
/// `loop body 'for' › if branch 'if'`.
fn nesting(levels: &Levels) -> String {
    let names: Vec<String> = levels.iter().map(level_name).collect();
    names.join(" › ")
}

fn type_name(increment_type: IncrementType) -> &'static str {
    match increment_type {
        IncrementType::Structural => "structural",
        IncrementType::Nesting => "nesting",
        IncrementType::Hybrid => "hybrid",
        IncrementType::Fundamental => "fundamental",
    }
}

fn level_name(level: &Level) -> String {
    format!("{} '{}'", region_name(level.region), level.label)
}

fn region_name(region: Region) -> &'static str {
    match region {
        Region::IfBranch => "if branch",
        Region::ElseIfBranch => "else-if branch",
        Region::ElseBranch => "else branch",
        Region::TernaryThen => "ternary then-branch",
        Region::TernaryElse => "ternary else-branch",
        Region::SwitchCases => "switch cases",
        Region::LoopBody => "loop body",
        Region::CatchBody => "catch body",
        Region::FunctionBody => "function body",
    }
}

fn cycle(members: &[FunctionRef]) -> String {
    let names: Vec<String> = members
        .iter()
        .map(|f| format!("{} @{}", f.name, f.line))
        .collect();
    names.join(" → ")
}

fn connective_name(connective: Connective) -> &'static str {
    match connective {
        Connective::Conjunction => "conjunction",
        Connective::Disjunction => "disjunction",
        Connective::ExclusiveOr => "exclusive-or",
    }
}
