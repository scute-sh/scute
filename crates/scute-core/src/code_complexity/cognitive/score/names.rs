//! What each function is called and where it's located.

use std::collections::HashMap;

use crate::code_complexity::cognitive::kind::{Function, Grouping, Kind, Naming, PassedTo};
use crate::code_complexity::cognitive::outline::{ElementId, FunctionId, Mark, Outline};

#[derive(Default)]
pub struct FunctionNames {
    functions: HashMap<FunctionId, FunctionName>,
}

struct FunctionName {
    own: Name,
    /// Where the function itself starts: its first token.
    start: usize,
    /// For a function no function encloses: the named groupings around it, then its own name.
    reported: Option<String>,
}

/// A name and where it's written.
struct Name {
    text: String,
    at: Mark,
}

/// An element still to name, with how many grouping names lead to it and whether a function
/// encloses it.
struct Pending {
    id: ElementId,
    path_length: usize,
    enclosed: bool,
}

impl FunctionNames {
    pub fn of(outline: &Outline) -> Self {
        let mut names = Self::default();
        let mut path: Vec<String> = vec![];
        let mut pending = vec![Pending {
            id: outline.root,
            path_length: 0,
            enclosed: false,
        }];
        while let Some(Pending {
            id,
            path_length,
            enclosed,
        }) = pending.pop()
        {
            path.truncate(path_length);
            let element = outline.element(id);
            let encloses = names.name(id, &element.kind, enclosed, &mut path);
            let children = element
                .kind
                .parts()
                .into_iter()
                .chain(element.rest.iter().copied());
            pending.extend(children.rev().map(|child| Pending {
                id: child,
                path_length: path.len(),
                enclosed: enclosed || encloses,
            }));
        }
        names
    }

    /// The name a function no function encloses is reported under: the named groupings around
    /// it, outermost first, then its own name, joined by ` > `.
    pub fn reported(&self, f: FunctionId) -> &str {
        self.function(f)
            .reported
            .as_deref()
            .expect("only a function no function encloses is reported")
    }

    /// Where the function's own name is written, or its first token when it has none.
    pub fn location(&self, f: FunctionId) -> &Mark {
        &self.function(f).own.at
    }

    /// Where the function itself starts, to order functions whose names are written at the same
    /// place, such as two callbacks of one call.
    pub fn start(&self, f: FunctionId) -> usize {
        self.function(f).start
    }

    /// The function's own name, or its label when it has none.
    pub fn own(&self, f: FunctionId) -> &str {
        &self.function(f).own.text
    }

    fn function(&self, f: FunctionId) -> &FunctionName {
        self.functions
            .get(&f)
            .expect("a function element of the outline")
    }

    /// Names a function, or adds a named grouping outside every function to `path`. True when
    /// the element is a function, which encloses everything under it.
    fn name(
        &mut self,
        id: ElementId,
        kind: &Kind<ElementId, FunctionId, Mark>,
        enclosed: bool,
        path: &mut Vec<String>,
    ) -> bool {
        match kind {
            Kind::Function(Function { mark, naming, .. }) => {
                let own = own_name(naming).unwrap_or_else(|| Name::of(mark));
                let reported = (!enclosed).then(|| reported_name(path, &own.text));
                self.functions.insert(
                    id,
                    FunctionName {
                        own,
                        start: mark.at.byte,
                        reported,
                    },
                );
                true
            }
            Kind::Grouping(Grouping { naming }) if !enclosed => {
                path.extend(own_name(naming).map(|name| name.text));
                false
            }
            _ => false,
        }
    }
}

fn reported_name(groupings: &[String], own: &str) -> String {
    groupings
        .iter()
        .map(String::as_str)
        .chain([own])
        .collect::<Vec<_>>()
        .join(" > ")
}

impl Name {
    fn of(mark: &Mark) -> Self {
        Self {
            text: mark.label.to_string(),
            at: mark.clone(),
        }
    }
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
        at: callee.clone(),
    })
}
