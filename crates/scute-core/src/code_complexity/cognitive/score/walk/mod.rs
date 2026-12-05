//! One walk from the root. It carries the functions enclosing the current element, whose
//! outermost one owns every entry (R1), and the levels around it (R4, R5).

mod chain;
use chain::Clause;
mod logical;

use std::collections::HashMap;

use super::names::FunctionNames;
use crate::code_complexity::cognitive::kind::{Catch, ElseClause, Kind, Target};
use crate::code_complexity::cognitive::outline::{ElementId, FunctionId, Mark, Outline, Position};
use crate::code_complexity::cognitive::score::evidence::{Evidence, Increment, Level, LevelKind};

/// An increment, owned by the scored function it belongs to.
pub struct Entry {
    pub owner: FunctionId,
    pub at: Position,
    pub evidence: Evidence,
}

impl Entry {
    /// An increment owned by `owner`, located and labelled by `mark`.
    pub fn at(owner: FunctionId, mark: &Mark, increment: Increment) -> Self {
        Self {
            owner,
            at: mark.at,
            evidence: Evidence {
                line: mark.at.line,
                label: mark.label.clone(),
                increment,
            },
        }
    }
}

pub struct Walked {
    /// The scored functions, in the order the walk meets them.
    pub scored: Vec<FunctionId>,
    /// Each function's scored function: itself when it's scored (R1).
    pub owners: HashMap<FunctionId, FunctionId>,
    pub entries: Vec<Entry>,
    /// Every call that links, for R12.
    pub calls: Vec<CallMade>,
}

/// C27, D12: a call with one candidate, made by every function enclosing it.
pub struct CallMade {
    pub by: Vec<FunctionId>,
    pub mark: Mark,
    pub target: FunctionId,
}

pub fn walk(outline: &Outline, names: &FunctionNames) -> Walked {
    let mut walk = Walk {
        outline,
        names,
        levels: vec![],
        callers: vec![],
        walked: Walked {
            scored: vec![],
            owners: HashMap::new(),
            entries: vec![],
            calls: vec![],
        },
    };
    walk.element(outline.root);
    walk.walked
}

struct Walk<'o> {
    outline: &'o Outline,
    names: &'o FunctionNames,
    levels: Vec<Level>,
    /// The functions enclosing the current element, outermost first (C2).
    callers: Vec<FunctionId>,
    walked: Walked,
}

impl Walk<'_> {
    fn element(&mut self, id: ElementId) {
        let outline = self.outline;
        let element = outline.element(id);
        match &element.kind {
            Kind::Function { .. } => self.function(id),
            Kind::Conditional {
                keyword,
                then_branch,
                else_part,
            } => self.chain(Clause {
                keyword,
                condition: &element.rest,
                then_branch,
                else_part: else_part.as_ref(),
            }),
            Kind::Ternary {
                operator,
                then_branch,
                else_branch,
            } => self.structure(
                operator,
                &element.rest,
                &[
                    (LevelKind::TernaryThen, then_branch),
                    (LevelKind::TernaryElse, else_branch),
                ],
            ),
            Kind::Switch { keyword, cases } => {
                self.structure(keyword, &element.rest, &[(LevelKind::SwitchCases, cases)]);
            }
            Kind::Loop {
                keyword,
                body,
                else_clause,
            } => {
                self.structure(keyword, &element.rest, &[(LevelKind::LoopBody, body)]);
                self.standalone_else(else_clause.as_ref());
            }
            Kind::Try {
                catches,
                else_clause,
            } => self.try_(&element.rest, catches, else_clause.as_ref()),
            Kind::Logical { operators } => self.logical(operators, &element.rest),
            Kind::Jump { keyword, target } => {
                self.jump(keyword, target);
                self.region(&element.rest);
            }
            Kind::Call { mark, candidates } => {
                self.region(&element.rest);
                self.call(mark, candidates);
            }
            Kind::Grouping { .. } | Kind::Parentheses => self.region(&element.rest),
            Kind::Neutral { parts } => {
                self.region(parts);
                self.region(&element.rest);
            }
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
        let owner = self.owner().expect("a function owns itself or is owned");
        self.walked.owners.insert(f, owner);
        self.region(header);
        self.region(&element.rest);
        if scored {
            self.region(body);
        } else {
            let opened = Level {
                kind: LevelKind::FunctionBody,
                line: self.names.location(f).at.line,
                label: mark.label.clone(),
            };
            self.governed(opened, body);
        }
        self.callers.pop();
    }

    /// R6 at `at`, its header at its own level (D2), and each governed region one level deeper (R4).
    fn structure(
        &mut self,
        at: &Mark,
        header: &[ElementId],
        governed: &[(LevelKind, &Vec<ElementId>)],
    ) {
        self.structural(at);
        self.region(header);
        for (kind, region) in governed {
            self.governed(level(*kind, at), region);
        }
    }

    /// C16, C14: the protected block and `finally` are plain, each catch clause is a structure.
    fn try_(
        &mut self,
        plain: &[ElementId],
        catches: &[Catch<ElementId, Mark>],
        else_clause: Option<&ElseClause<ElementId, Mark>>,
    ) {
        self.region(plain);
        for catch in catches {
            self.structure(&catch.keyword, &[], &[(LevelKind::CatchBody, &catch.body)]);
        }
        self.standalone_else(else_clause);
    }

    /// D14: the else clause of a loop or a `try`, at that structure's level.
    fn standalone_else(&mut self, clause: Option<&ElseClause<ElementId, Mark>>) {
        if let Some(clause) = clause {
            self.else_clause(&clause.keyword, &clause.branch);
        }
    }

    /// R11, D11: a jump to a label always counts, a jump by k levels when k is 2 or more.
    fn jump(&mut self, keyword: &Mark, target: &Target) {
        let counts = match target {
            Target::Label(_) => true,
            Target::Levels(levels) => *levels >= 2,
        };
        if counts {
            self.entry(keyword, Increment::Jump(target.clone()));
        }
    }

    /// C27, D10: only a call with exactly one candidate links.
    fn call(&mut self, mark: &Mark, candidates: &[FunctionId]) {
        if let Some(target) = only_candidate(candidates) {
            self.walked.calls.push(CallMade {
                by: self.callers.clone(),
                mark: mark.clone(),
                target,
            });
        }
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
        self.entry(at, Increment::Structure);
        if !self.levels.is_empty() {
            self.entry(at, Increment::Nesting(self.levels.clone()));
        }
    }

    fn entry(&mut self, at: &Mark, increment: Increment) {
        if let Some(owner) = self.owner() {
            self.walked.entries.push(Entry::at(owner, at, increment));
        }
    }
}

fn level(kind: LevelKind, opened_by: &Mark) -> Level {
    Level {
        kind,
        line: opened_by.at.line,
        label: opened_by.label.clone(),
    }
}

/// The one function a call may make run, however many times its candidates list it.
fn only_candidate(candidates: &[FunctionId]) -> Option<FunctionId> {
    let (&first, others) = candidates.split_first()?;
    others.iter().all(|&other| other == first).then_some(first)
}
