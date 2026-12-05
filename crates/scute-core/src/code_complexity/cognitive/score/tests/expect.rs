//! Assertions on scores, with evidence written like the model's tables:
//! `line rule kind +amount label (detail)`.

use crate::code_complexity::cognitive::kind::{Connective, Target};
use crate::code_complexity::cognitive::outline::Outline;
use crate::code_complexity::cognitive::score::{
    Detail, Evidence, FunctionRef, FunctionScore, IncrementKind, Level, LevelKind, Rule, score,
};

/// Asserts each scored function, written `name @line: score`, in the order reported.
pub fn assert_scores<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(summary(&score(outline)), expected);
}

/// Asserts the evidence of the outline's only scored function, one entry per line, written like
/// the model's tables: `line rule kind +amount label (detail)`.
pub fn assert_evidence<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(evidence(outline), expected);
}

/// Asserts the evidence of the scored function reported as `name`.
pub fn assert_function_evidence<const N: usize>(
    outline: &Outline,
    name: &str,
    expected: [&str; N],
) {
    let scores = score(outline);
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
        .filter_map(|entry| match &entry.detail {
            Detail::Nesting(levels) => Some(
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
    let scores = score(outline);
    let [only] = scores.as_slice() else {
        panic!("expected one scored function, got {:?}", summary(&scores));
    };
    only.evidence.iter().map(render).collect()
}

fn render(entry: &Evidence) -> String {
    let line = format!(
        "{} {} {} +{} {}",
        entry.line,
        rule_name(entry.rule),
        kind_name(entry.kind()),
        entry.amount,
        entry.label
    );
    match &entry.detail {
        Detail::None => line,
        Detail::Nesting(levels) => format!("{line} ({})", chain(levels)),
        Detail::Jump(Target::Label(label)) => format!("{line} (label {label})"),
        Detail::Jump(Target::Levels(levels)) => format!("{line} ({levels} levels)"),
        Detail::Recursion(cycle) => format!("{line} ({})", functions(cycle)),
        Detail::Run(connective) => format!("{line} ({})", connective_name(*connective)),
    }
}

/// Levels named like the model's tables: `loop body @416 › if branch @418`.
fn chain(levels: &[Level]) -> String {
    let names: Vec<String> = levels
        .iter()
        .map(|level| format!("{} @{}", level_name(level.kind), level.line))
        .collect();
    names.join(" › ")
}

fn rule_name(rule: Rule) -> &'static str {
    match rule {
        Rule::R6 => "R6",
        Rule::R7 => "R7",
        Rule::R8 => "R8",
        Rule::R11 => "R11",
        Rule::R12 => "R12",
    }
}

fn kind_name(kind: IncrementKind) -> &'static str {
    match kind {
        IncrementKind::Structural => "structural",
        IncrementKind::Nesting => "nesting",
        IncrementKind::Hybrid => "hybrid",
        IncrementKind::Fundamental => "fundamental",
    }
}

fn level_name(kind: LevelKind) -> &'static str {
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

fn functions(cycle: &[FunctionRef]) -> String {
    let names: Vec<String> = cycle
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
