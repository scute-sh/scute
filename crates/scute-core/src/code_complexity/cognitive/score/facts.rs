//! C31, C33, D21: where each function is located and what it's called.

use std::collections::HashMap;

use crate::code_complexity::cognitive::kind::{Kind, Naming, PassedTo};
use crate::code_complexity::cognitive::outline::{ElementId, FunctionId, Mark, Outline};

#[derive(Default)]
pub struct Facts {
    functions: HashMap<FunctionId, Name>,
    /// Each function's name after the named groupings around it.
    reported: HashMap<FunctionId, String>,
}

/// A name and where it's written.
struct Name {
    text: String,
    at: Mark,
}

impl Facts {
    pub fn gather(outline: &Outline) -> Self {
        let mut facts = Self::default();
        facts.visit(outline, outline.root, &mut vec![]);
        facts
    }

    /// C33: the name a scored function is reported under, after the named groupings around it.
    pub fn reported_name(&self, f: FunctionId) -> &str {
        &self.reported[&f]
    }

    /// C31: where the function's name is written, or its first token when it has none.
    pub fn location(&self, f: FunctionId) -> &Mark {
        &self.functions[&f].at
    }

    /// D21: the function's own name, or its label when it has none.
    pub fn name(&self, f: FunctionId) -> &str {
        &self.functions[&f].text
    }

    fn visit(&mut self, outline: &Outline, id: ElementId, groupings: &mut Vec<String>) {
        let element = outline.element(id);
        let entered = self.enter(id, &element.kind, groupings);
        let children = element
            .kind
            .parts()
            .into_iter()
            .chain(element.rest.iter().copied());
        for child in children {
            self.visit(outline, child, groupings);
        }
        if entered {
            groupings.pop();
        }
    }

    /// Names a function, or enters a named grouping. True when a grouping's name was pushed.
    fn enter(
        &mut self,
        id: ElementId,
        kind: &Kind<ElementId, Mark>,
        groupings: &mut Vec<String>,
    ) -> bool {
        match kind {
            Kind::Function { mark, naming, .. } => {
                let name = own_name(naming).unwrap_or_else(|| Name::of(mark));
                let mut path = groupings.clone();
                path.push(name.text.clone());
                self.reported.insert(id, path.join(" > "));
                self.functions.insert(id, name);
                false
            }
            Kind::Grouping { naming } => {
                let Some(name) = own_name(naming) else {
                    return false;
                };
                groupings.push(name.text);
                true
            }
            _ => false,
        }
    }
}

impl Name {
    fn of(mark: &Mark) -> Self {
        Self {
            text: mark.label.to_string(),
            at: mark.clone(),
        }
    }
}

/// D21, C33: the first name that's written, in the model's order.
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
