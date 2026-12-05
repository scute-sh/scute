use super::evidence::{Detail, Evidence, Level, LevelKind, Rule};
use crate::code_complexity::cognitive::kind::Kind;
use crate::code_complexity::cognitive::outline::{ElementId, FunctionId, Mark, Outline};

/// An increment, owned by the scored function it belongs to.
pub struct Entry {
    pub owner: FunctionId,
    pub evidence: Evidence,
}

pub struct Walked {
    /// The scored functions, in the order the walk meets them.
    pub scored: Vec<FunctionId>,
    pub entries: Vec<Entry>,
}

pub fn walk(outline: &Outline) -> Walked {
    let mut walk = Walk {
        outline,
        levels: vec![],
        callers: vec![],
        walked: Walked {
            scored: vec![],
            entries: vec![],
        },
    };
    walk.element(outline.root);
    walk.walked
}

struct Walk<'o> {
    outline: &'o Outline,
    levels: Vec<Level>,
    /// The functions enclosing the current element, outermost first (C2).
    callers: Vec<FunctionId>,
    walked: Walked,
}

impl Walk<'_> {
    fn element(&mut self, id: ElementId) {
        let element = self.outline.element(id);
        match &element.kind {
            Kind::Function { .. } => self.function(id),
            Kind::Conditional {
                keyword,
                then_branch,
            } => {
                self.structural(keyword);
                self.region(&element.rest);
                self.governed(level(LevelKind::IfBranch, keyword), then_branch);
            }
            Kind::Neutral { .. } => self.region(&element.rest),
        }
    }

    /// R1, R2: a function no function encloses is scored and owns what it encloses. Any other
    /// function opens a level for its body.
    fn function(&mut self, f: FunctionId) {
        let element = self.outline.element(f);
        let Kind::Function {
            mark, header, body, ..
        } = &element.kind
        else {
            unreachable!("a function element")
        };
        let scored = self.callers.is_empty();
        if scored {
            self.walked.scored.push(f);
        }
        self.callers.push(f);
        self.region(header);
        self.region(&element.rest);
        if scored {
            self.region(body);
        } else {
            self.governed(level(LevelKind::FunctionBody, mark), body);
        }
        self.callers.pop();
    }

    /// R1: the scored function, the outermost function around the current element.
    fn owner(&self) -> Option<FunctionId> {
        self.callers.first().copied()
    }

    fn region(&mut self, region: &[ElementId]) {
        for &id in region {
            self.element(id);
        }
    }

    /// R4, R5: a region one level deeper. Outside every function, no level (D7).
    fn governed(&mut self, level: Level, region: &[ElementId]) {
        let nests = self.owner().is_some();
        if nests {
            self.levels.push(level);
        }
        self.region(region);
        if nests {
            self.levels.pop();
        }
    }

    /// R6.
    fn structural(&mut self, at: &Mark) {
        self.entry(at, 1, Rule::R6, Detail::None);
        if !self.levels.is_empty() {
            let levels = self.levels.clone();
            self.entry(at, levels.len(), Rule::R6, Detail::Nesting(levels));
        }
    }

    fn entry(&mut self, at: &Mark, amount: usize, rule: Rule, detail: Detail) {
        let Some(owner) = self.owner() else { return };
        self.walked.entries.push(Entry {
            owner,
            evidence: Evidence {
                rule,
                line: at.at.line,
                amount: u32::try_from(amount).expect("an amount fits in u32"),
                label: at.label.clone(),
                detail,
            },
        });
    }
}

fn level(kind: LevelKind, opened_by: &Mark) -> Level {
    Level {
        kind,
        line: opened_by.at.line,
        label: opened_by.label.clone(),
    }
}
