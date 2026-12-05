//! One walk from the root, charging each increment to the scored function around it. It keeps
//! its own stack of steps instead of recursing, so an outline of any depth takes the same stack.

mod chain;
mod logical;

use chain::Clause;

use std::collections::HashMap;

use crate::code_complexity::cognitive::kind::{
    Call, ElseClause, ElsePart, Function, Grouping, Jump, Kind, Loop, Switch, Target, Ternary, Try,
};
use crate::code_complexity::cognitive::outline::{
    Element, ElementId, FunctionId, Mark, Outline, Position,
};
use crate::code_complexity::cognitive::score::entry::Entry;
use crate::code_complexity::cognitive::score::evidence::{
    Increment, Level, Levels, Region, ReportedName,
};
use crate::code_complexity::cognitive::score::malformed::MalformedOutline;
use crate::code_complexity::cognitive::score::names::Name;
use crate::code_complexity::cognitive::score::stack::Stack;

/// A function no function encloses, with the name it's reported under.
pub struct Scored {
    pub id: FunctionId,
    pub name: ReportedName,
    /// Where its name is written.
    pub location: Position,
    /// Where the function itself starts.
    pub start: usize,
}

pub struct Walked {
    pub scored: Vec<Scored>,
    /// Every function's own name, for the recursion cycles they're on.
    pub functions: HashMap<FunctionId, Name>,
    pub entries: Vec<Entry>,
    /// Every call that links to a function.
    pub calls: Vec<CallMade>,
}

/// A call that may make one function run, made by every function enclosing it.
pub struct CallMade {
    pub by: Stack<FunctionId>,
    /// The scored function that encloses the call.
    pub owner: FunctionId,
    pub mark: Mark,
    pub target: FunctionId,
}

pub fn walk(outline: &Outline) -> Result<Walked, MalformedOutline> {
    let mut walk = Walk {
        outline,
        reached: vec![false; outline.elements.len()],
        pending: vec![Step::Visit(outline.root)],
        levels: Levels::default(),
        enclosing: Stack::new(),
        owner: None,
        groupings: Stack::new(),
        walked: Walked {
            scored: vec![],
            functions: HashMap::new(),
            entries: vec![],
            calls: vec![],
        },
    };
    while let Some(step) = walk.pending.pop() {
        walk.take(step)?;
    }
    Ok(walk.walked)
}

/// What's left to do, in the order it's taken off the stack.
enum Step<'o> {
    Visit(ElementId),
    /// Enters a region one level deeper.
    Enter(Level),
    /// Leaves for the levels around a region.
    Restore(Levels),
    /// Leaves a function for the functions around it.
    Leave {
        enclosing: Stack<FunctionId>,
        owner: Option<FunctionId>,
    },
    /// Leaves a named grouping outside every function.
    LeaveGrouping(Stack<String>),
    /// Reads a conditional's else part, once its condition and branch are done.
    ElsePart {
        else_part: &'o ElsePart<ElementId, Mark>,
        keyword: &'o Mark,
    },
}

struct Walk<'o> {
    outline: &'o Outline,
    /// Which elements the walk has reached, so none is reached twice.
    reached: Vec<bool>,
    pending: Vec<Step<'o>>,
    /// The levels around the current element, inside its scored function.
    levels: Levels,
    /// The functions enclosing the current element, innermost on top.
    enclosing: Stack<FunctionId>,
    /// The scored function that owns what the walk charges: the outermost enclosing function.
    owner: Option<FunctionId>,
    /// The names of the named groupings around the current element, outside every function.
    groupings: Stack<String>,
    walked: Walked,
}

impl<'o> Walk<'o> {
    fn take(&mut self, step: Step<'o>) -> Result<(), MalformedOutline> {
        let steps = match step {
            Step::Visit(id) => self.visit(id)?,
            Step::Enter(level) => {
                self.levels = self.levels.within(level);
                vec![]
            }
            Step::Restore(levels) => {
                self.levels = levels;
                vec![]
            }
            Step::Leave { enclosing, owner } => {
                self.enclosing = enclosing;
                self.owner = owner;
                vec![]
            }
            Step::LeaveGrouping(around) => {
                self.groupings = around;
                vec![]
            }
            Step::ElsePart { else_part, keyword } => self.else_part(else_part, keyword)?,
        };
        self.pending.extend(steps.into_iter().rev());
        Ok(())
    }

    /// The steps an element takes, in order.
    fn visit(&mut self, id: ElementId) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let element = self.reach(id)?;
        let plain = element.rest.as_slice();
        let steps = match &element.kind {
            Kind::Function(function) => self.function(id, function, plain),
            Kind::Grouping(grouping) => self.grouping(grouping, plain),
            Kind::Conditional(_) => {
                Clause::of(element).map_or_else(Vec::new, |head| self.chain(head))
            }
            Kind::Ternary(ternary) => self.ternary(ternary, plain),
            Kind::Switch(switch) => self.switch(switch, plain),
            Kind::Loop(a_loop) => self.loop_(a_loop, plain),
            Kind::Try(a_try) => self.try_(a_try, plain),
            Kind::Logical(logical) => self.logical(&logical.operators, plain)?,
            Kind::Jump(jump) => self.jump(jump, plain),
            Kind::Call(call) => self.call(id, call, plain)?,
            Kind::Neutral(neutral) => visits(&neutral.parts).chain(visits(plain)).collect(),
            Kind::Parentheses => visits(plain).collect(),
        };
        Ok(steps)
    }

    /// The element `id` names, which the walk hasn't reached before.
    fn reach(&mut self, id: ElementId) -> Result<&'o Element, MalformedOutline> {
        let element = self.peek(id)?;
        match self.reached.get_mut(id.index()) {
            Some(reached) if !*reached => {
                *reached = true;
                Ok(element)
            }
            _ => Err(MalformedOutline::ReachedTwice { id }),
        }
    }

    /// The element `id` names, without reaching it.
    fn peek(&self, id: ElementId) -> Result<&'o Element, MalformedOutline> {
        self.outline
            .element(id)
            .ok_or(MalformedOutline::MissingElement { id })
    }

    /// A function no function encloses is scored, reported under the named groupings around
    /// it, and owns everything it encloses. Any other function opens a level for its body.
    /// Either way, its header sits at the level around it.
    fn function(
        &mut self,
        f: FunctionId,
        function: &'o Function<ElementId, Mark>,
        plain: &'o [ElementId],
    ) -> Vec<Step<'o>> {
        let name = Name::of_function(&function.naming, &function.mark);
        let leave = Step::Leave {
            enclosing: self.enclosing.clone(),
            owner: self.owner,
        };
        let body = if self.owner.is_none() {
            self.walked.scored.push(Scored {
                id: f,
                name: ReportedName::new(self.groupings.clone(), name.text.clone()),
                location: name.at,
                start: function.mark.at.byte,
            });
            self.owner = Some(f);
            visits(&function.body).collect()
        } else {
            self.governed(level(Region::FunctionBody, &function.mark), &function.body)
        };
        self.walked.functions.insert(f, name);
        self.enclosing = self.enclosing.push(f);
        let header = visits(&function.header).chain(visits(plain));
        header.chain(body).chain([leave]).collect()
    }

    /// A grouping's code sits at its own level. Outside every function, a named grouping
    /// prefixes the names of the functions in it.
    fn grouping(&mut self, grouping: &Grouping<Mark>, plain: &'o [ElementId]) -> Vec<Step<'o>> {
        let named = Name::of_grouping(&grouping.naming).filter(|_| self.owner.is_none());
        let Some(name) = named else {
            return visits(plain).collect();
        };
        let around = self.groupings.clone();
        self.groupings = self.groupings.push(name.text);
        visits(plain).chain([Step::LeaveGrouping(around)]).collect()
    }

    fn ternary(
        &mut self,
        ternary: &'o Ternary<ElementId, Mark>,
        condition: &'o [ElementId],
    ) -> Vec<Step<'o>> {
        let branches = [
            (Region::TernaryThen, ternary.then_branch.as_slice()),
            (Region::TernaryElse, ternary.else_branch.as_slice()),
        ];
        self.structure(&ternary.operator, condition, &branches)
    }

    fn switch(
        &mut self,
        switch: &'o Switch<ElementId, Mark>,
        subject: &'o [ElementId],
    ) -> Vec<Step<'o>> {
        self.structure(
            &switch.keyword,
            subject,
            &[(Region::SwitchCases, &switch.cases)],
        )
    }

    fn loop_(
        &mut self,
        a_loop: &'o Loop<ElementId, Mark>,
        control: &'o [ElementId],
    ) -> Vec<Step<'o>> {
        let mut steps = self.structure(
            &a_loop.keyword,
            control,
            &[(Region::LoopBody, &a_loop.body)],
        );
        steps.extend(self.loop_or_try_else(a_loop.else_clause.as_ref()));
        steps
    }

    /// The protected block and `finally` are plain code. Each catch clause is a structure.
    fn try_(&mut self, a_try: &'o Try<ElementId, Mark>, plain: &'o [ElementId]) -> Vec<Step<'o>> {
        let mut steps: Vec<Step<'o>> = visits(plain).collect();
        for catch in &a_try.catches {
            steps.extend(self.structure(&catch.keyword, &[], &[(Region::CatchBody, &catch.body)]));
        }
        steps.extend(self.loop_or_try_else(a_try.else_clause.as_ref()));
        steps
    }

    /// The else of a loop or a `try` stands beside it, at its level.
    fn loop_or_try_else(
        &mut self,
        clause: Option<&'o ElseClause<ElementId, Mark>>,
    ) -> Vec<Step<'o>> {
        clause.map_or_else(Vec::new, |clause| {
            self.else_clause(&clause.keyword, &clause.body)
        })
    }

    /// An else clause, of a conditional, a loop or a `try`: one increment that pays nothing for
    /// its depth, and its branch one level deeper.
    fn else_clause(&mut self, at: &Mark, branch: &'o [ElementId]) -> Vec<Step<'o>> {
        self.entry(at, Increment::Else);
        self.governed(level(Region::ElseBranch, at), branch)
    }

    /// A jump to a label always costs one. A jump by a number of levels costs one from two
    /// levels up, since a `break 1` goes no further than a plain `break`. What the jump carries
    /// is plain code.
    fn jump(&mut self, jump: &Jump<Mark>, carried: &'o [ElementId]) -> Vec<Step<'o>> {
        let counts = match jump.target {
            Target::Named(_) => true,
            Target::Levels(levels) => levels >= 2,
        };
        if counts {
            self.entry(&jump.keyword, Increment::Jump(jump.target.clone()));
        }
        visits(carried).collect()
    }

    /// A call links when it may make one function run. With none, or several it can't tell
    /// apart, it links nothing.
    fn call(
        &mut self,
        id: ElementId,
        call: &Call<FunctionId, Mark>,
        callee_and_arguments: &'o [ElementId],
    ) -> Result<Vec<Step<'o>>, MalformedOutline> {
        for &candidate in &call.candidates {
            if !matches!(self.peek(candidate)?.kind, Kind::Function(_)) {
                return Err(MalformedOutline::CandidateNotAFunction {
                    call: id,
                    candidate,
                });
            }
        }
        if let (Some(target), Some(owner)) = (only_candidate(&call.candidates), self.owner) {
            self.walked.calls.push(CallMade {
                by: self.enclosing.clone(),
                owner,
                mark: call.mark.clone(),
                target,
            });
        }
        Ok(visits(callee_and_arguments).collect())
    }

    /// A structure's increment, its header at its own level, and each region it governs one
    /// level deeper.
    fn structure(
        &mut self,
        at: &Mark,
        header: &'o [ElementId],
        governed: &[(Region, &'o [ElementId])],
    ) -> Vec<Step<'o>> {
        self.structural(at);
        let mut steps: Vec<Step<'o>> = visits(header).collect();
        for &(region, code) in governed {
            steps.extend(self.governed(level(region, at), code));
        }
        steps
    }

    /// A region one level deeper. Outside every function, nothing nests.
    fn governed(&self, level: Level, region: &'o [ElementId]) -> Vec<Step<'o>> {
        if self.owner.is_none() {
            return visits(region).collect();
        }
        std::iter::once(Step::Enter(level))
            .chain(visits(region))
            .chain([Step::Restore(self.levels.clone())])
            .collect()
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
        if let Some(owner) = self.owner {
            self.walked.entries.push(Entry::at(owner, at, increment));
        }
    }
}

fn visits(region: &[ElementId]) -> impl Iterator<Item = Step<'_>> + use<'_> {
    region.iter().map(|&id| Step::Visit(id))
}

fn level(region: Region, opened_by: &Mark) -> Level {
    Level {
        region,
        label: opened_by.label.clone(),
    }
}

/// The one function a call may make run, however many times its candidates list it.
fn only_candidate(candidates: &[FunctionId]) -> Option<FunctionId> {
    let (&first, others) = candidates.split_first()?;
    others.iter().all(|&other| other == first).then_some(first)
}
