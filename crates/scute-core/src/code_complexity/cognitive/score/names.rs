//! What a function or a grouping is called, from what's written around it.

use crate::code_complexity::cognitive::kind::{Naming, PassedTo};
use crate::code_complexity::cognitive::outline::{Mark, Position};
use crate::code_complexity::cognitive::score::evidence::FunctionRef;

/// A name and where it's written.
pub struct Name {
    pub text: String,
    pub at: Position,
}

impl Name {
    fn of(mark: &Mark) -> Self {
        Self {
            text: mark.label.to_string(),
            at: mark.at,
        }
    }

    /// A function's own name, or the language's word for it, at its first token, when nothing
    /// written names it.
    pub fn of_function(naming: &Naming<Mark>, mark: &Mark) -> Self {
        own_name(naming).unwrap_or_else(|| Self::of(mark))
    }

    /// A grouping's own name, if anything written names it.
    pub fn of_grouping(naming: &Naming<Mark>) -> Option<Self> {
        own_name(naming)
    }

    /// The function this names, as a member of a recursion cycle.
    pub fn reference(&self) -> FunctionRef {
        FunctionRef {
            name: self.text.clone(),
            line: self.at.line,
        }
    }
}

/// The name a function no function encloses is reported under: the named groupings around it,
/// outermost first, then its own name, joined by ` > `.
pub fn reported(groupings: &[String], own: &str) -> String {
    groupings
        .iter()
        .map(String::as_str)
        .chain([own])
        .collect::<Vec<_>>()
        .join(" > ")
}

/// The first name written for a function or a grouping: the target it's bound to, the target
/// of the call it's the first function argument of, its declared name, then the call it's
/// passed to.
fn own_name(naming: &Naming<Mark>) -> Option<Name> {
    let passed_to = naming.passed_to.as_ref();
    naming
        .bound
        .as_ref()
        .or_else(|| passed_to.and_then(bound_result))
        .or(naming.declared.as_ref())
        .map(Name::of)
        .or_else(|| passed_to.and_then(call_name))
}

/// The target a call's result is bound to, when this is the call's first function argument.
fn bound_result(call: &PassedTo<Mark>) -> Option<&Mark> {
    call.result_bound.as_ref().filter(|_| call.position == 0)
}

/// The callee, then the first argument in quotes when it's a string: `it 'renders'`.
fn call_name(call: &PassedTo<Mark>) -> Option<Name> {
    let callee = call.callee.as_ref()?;
    let text = match &call.first_string {
        Some(string) => format!("{} '{string}'", callee.label),
        None => callee.label.to_string(),
    };
    Some(Name {
        text,
        at: callee.at,
    })
}
