//! One walk from the root, charging each increment to the scored function around it.

mod chain;
mod logical;

use std::collections::HashMap;

use chain::Clause;

use crate::code_complexity::cognitive::kind::{Catch, ElseClause, Kind, Target};
use crate::code_complexity::cognitive::outline::{ElementId, FunctionId, Mark, Outline, Position};
use crate::code_complexity::cognitive::score::evidence::{
    Evidence, Increment, Level, LevelKind, Levels,
};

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
    /// Each function's scored function: itself when it's scored.
    pub owners: HashMap<FunctionId, FunctionId>,
    pub entries: Vec<Entry>,
    /// Every call that links to a function.
    pub calls: Vec<CallMade>,
}

/// A call that may make one function run, made by every function enclosing it.
pub struct CallMade {
    pub by: Vec<FunctionId>,
    pub mark: Mark,
    pub target: FunctionId,
}

pub fn walk(outline: &Outline) -> Walked {
    let mut walk = Walk {
        outline,
        levels: Levels::default(),
        enclosing: vec![],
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
    /// The levels around the current element, inside its scored function, outermost first.
    levels: Levels,
    /// The functions enclosing the current element, outermost first. The outermost one is the
    /// scored function that owns what the walk charges.
    enclosing: Vec<FunctionId>,
    walked: Walked,
}

impl Walk<'_> {
    fn element(&mut self, id: ElementId) {
        let outline = self.outline;
        let element = outline.element(id);
        let plain = element.rest.as_slice();
        match &element.kind {
            Kind::Function(function) => {
                self.function(
                    id,
                    &function.mark,
                    &[&function.header, plain],
                    &function.body,
                );
            }
            Kind::Conditional(conditional) => self.chain(Clause::new(conditional, plain)),
            Kind::Ternary(ternary) => self.ternary(
                &ternary.operator,
                plain,
                &ternary.then_branch,
                &ternary.else_branch,
            ),
            Kind::Switch(switch) => self.switch(&switch.keyword, plain, &switch.cases),
            Kind::Loop(a_loop) => {
                self.loop_(
                    &a_loop.keyword,
                    plain,
                    &a_loop.body,
                    a_loop.else_clause.as_ref(),
                );
            }
            Kind::Try(a_try) => self.try_(plain, &a_try.catches, a_try.else_clause.as_ref()),
            Kind::Logical(logical) => self.logical(&logical.operators, plain),
            Kind::Jump(jump) => self.jump(&jump.keyword, &jump.target, plain),
            Kind::Call(call) => self.call(&call.mark, &call.candidates, plain),
            Kind::Neutral(neutral) => self.neutral(&neutral.parts, plain),
            Kind::Grouping(_) | Kind::Parentheses => self.region(plain),
        }
    }

    /// A function no function encloses is scored and owns everything it encloses. Any other
    /// function opens a level for its body. Either way, its header sits at the level around it.
    fn function(
        &mut self,
        f: FunctionId,
        mark: &Mark,
        header: &[&[ElementId]],
        body: &[ElementId],
    ) {
        let scored = self.enclosing.is_empty();
        if scored {
            self.walked.scored.push(f);
        }
        self.enclosing.push(f);
        self.walked.owners.insert(f, self.enclosing[0]);
        for region in header {
            self.region(region);
        }
        if scored {
            self.region(body);
        } else {
            self.governed(level(LevelKind::FunctionBody, mark), body);
        }
        self.enclosing.pop();
    }

    fn ternary(
        &mut self,
        operator: &Mark,
        condition: &[ElementId],
        then_branch: &[ElementId],
        else_branch: &[ElementId],
    ) {
        let branches = [
            (LevelKind::TernaryThen, then_branch),
            (LevelKind::TernaryElse, else_branch),
        ];
        self.structure(operator, condition, &branches);
    }

    fn switch(&mut self, keyword: &Mark, subject: &[ElementId], cases: &[ElementId]) {
        self.structure(keyword, subject, &[(LevelKind::SwitchCases, cases)]);
    }

    fn loop_(
        &mut self,
        keyword: &Mark,
        control: &[ElementId],
        body: &[ElementId],
        else_clause: Option<&ElseClause<ElementId, Mark>>,
    ) {
        self.structure(keyword, control, &[(LevelKind::LoopBody, body)]);
        self.loop_or_try_else(else_clause);
    }

    /// The protected block and `finally` are plain code. Each catch clause is a structure.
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
        self.loop_or_try_else(else_clause);
    }

    /// The else of a loop or a `try` stands beside it, at its level.
    fn loop_or_try_else(&mut self, clause: Option<&ElseClause<ElementId, Mark>>) {
        if let Some(clause) = clause {
            self.else_clause(&clause.keyword, &clause.body);
        }
    }

    /// A jump to a label always costs one. A jump by a number of levels costs one from two
    /// levels up, since a `break 1` goes no further than a plain `break`. What the jump carries
    /// is plain code.
    fn jump(&mut self, keyword: &Mark, target: &Target, carried: &[ElementId]) {
        let counts = match target {
            Target::Label(_) => true,
            Target::Levels(levels) => *levels >= 2,
        };
        if counts {
            self.entry(keyword, Increment::Jump(target.clone()));
        }
        self.region(carried);
    }

    /// A call links when it may make one function run. With none, or several it can't tell
    /// apart, it links nothing.
    fn call(&mut self, mark: &Mark, candidates: &[FunctionId], callee_and_arguments: &[ElementId]) {
        self.region(callee_and_arguments);
        if let Some(target) = only_candidate(candidates) {
            self.walked.calls.push(CallMade {
                by: self.enclosing.clone(),
                mark: mark.clone(),
                target,
            });
        }
    }

    fn neutral(&mut self, parts: &[ElementId], plain: &[ElementId]) {
        self.region(parts);
        self.region(plain);
    }

    /// A structure's increment, its header at its own level, and each region it governs one
    /// level deeper.
    fn structure(
        &mut self,
        at: &Mark,
        header: &[ElementId],
        governed: &[(LevelKind, &[ElementId])],
    ) {
        self.structural(at);
        self.region(header);
        for &(kind, region) in governed {
            self.governed(level(kind, at), region);
        }
    }

    fn owner(&self) -> Option<FunctionId> {
        self.enclosing.first().copied()
    }

    fn region(&mut self, region: &[ElementId]) {
        for &id in region {
            self.element(id);
        }
    }

    /// A region one level deeper. Outside every function, nothing nests.
    fn governed(&mut self, level: Level, region: &[ElementId]) {
        if self.owner().is_none() {
            return self.region(region);
        }
        let around = self.levels.clone();
        self.levels = around.within(level);
        self.region(region);
        self.levels = around;
    }

    /// One for the structure, and one for each level around it.
    fn structural(&mut self, at: &Mark) {
        self.entry(at, Increment::Structure);
        if !self.levels.is_empty() {
            self.entry(at, Increment::Nesting(self.levels.clone()));
        }
    }

    /// Charges `increment` to the scored function around the current element, if any.
    fn entry(&mut self, at: &Mark, increment: Increment) {
        if let Some(owner) = self.owner() {
            self.walked.entries.push(Entry::at(owner, at, increment));
        }
    }
}

fn level(kind: LevelKind, opened_by: &Mark) -> Level {
    Level {
        kind,
        label: opened_by.label.clone(),
    }
}

/// The one function a call may make run, however many times its candidates list it.
fn only_candidate(candidates: &[FunctionId]) -> Option<FunctionId> {
    let (&first, others) = candidates.split_first()?;
    others.iter().all(|&other| other == first).then_some(first)
}
