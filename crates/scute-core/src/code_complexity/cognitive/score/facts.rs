//! C31, C33, D21: where each function is located and what it's called.

use std::collections::HashMap;

use crate::code_complexity::cognitive::kind::Kind;
use crate::code_complexity::cognitive::outline::{FunctionId, Mark, Outline};

pub struct Facts {
    functions: HashMap<FunctionId, Named>,
}

/// A function's own name and where it's written.
struct Named {
    name: String,
    location: Mark,
}

impl Facts {
    pub fn gather(outline: &Outline) -> Self {
        let functions = outline
            .ids()
            .filter_map(|id| match &outline.element(id).kind {
                Kind::Function { mark, naming, .. } => {
                    let location = naming.declared.as_ref().unwrap_or(mark).clone();
                    let name = location.label.to_string();
                    Some((id, Named { name, location }))
                }
                _ => None,
            })
            .collect();
        Self { functions }
    }

    /// C31: where the function's name is written, or its first token when it has none.
    pub fn location(&self, f: FunctionId) -> &Mark {
        &self.named(f).location
    }

    /// D21: the function's own name, or its label when it has none.
    pub fn name(&self, f: FunctionId) -> &str {
        &self.named(f).name
    }

    fn named(&self, f: FunctionId) -> &Named {
        &self.functions[&f]
    }
}
