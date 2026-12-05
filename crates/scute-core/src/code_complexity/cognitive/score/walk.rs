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
        owner: None,
        levels: vec![],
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
    owner: Option<FunctionId>,
    levels: Vec<Level>,
    walked: Walked,
}

impl Walk<'_> {
    fn element(&mut self, id: ElementId) {
        let element = self.outline.element(id);
        match &element.kind {
            Kind::Function { body, .. } => {
                self.owner = Some(id);
                self.walked.scored.push(id);
                self.region(body);
                self.owner = None;
            }
            Kind::Conditional {
                keyword,
                then_branch,
            } => {
                self.structural(keyword);
                self.governed(level(LevelKind::IfBranch, keyword), then_branch);
            }
            Kind::Neutral { .. } => self.region(&element.rest),
        }
    }

    fn region(&mut self, region: &[ElementId]) {
        for &id in region {
            self.element(id);
        }
    }

    /// R4, R5: a region one level deeper.
    fn governed(&mut self, level: Level, region: &[ElementId]) {
        self.levels.push(level);
        self.region(region);
        self.levels.pop();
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
        let Some(owner) = self.owner else { return };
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
