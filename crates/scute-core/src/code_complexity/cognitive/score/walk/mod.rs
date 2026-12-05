//! One walk from the root, charging each increment to the scored function around it. It keeps
//! its own stack of steps instead of recursing, so an outline of any depth takes the same stack.

mod chain;
mod logical;

use chain::Clause;

use std::collections::{HashMap, HashSet};

use crate::code_complexity::cognitive::kind::{
    Call, ElseClause, ElsePart, Function, Grouping, Jump, Kind, Loop, Switch, Target, Ternary, Try,
};
use crate::code_complexity::cognitive::outline::{
    Element, ElementId, FunctionId, Mark, Outline, Position,
};
use crate::code_complexity::cognitive::score::FUNCTION_NESTING_LIMIT;
use crate::code_complexity::cognitive::score::entry::Entry;
use crate::code_complexity::cognitive::score::evidence::{
    Increment, Level, Levels, Region, ReportedName,
};
use crate::code_complexity::cognitive::score::malformed::{Holder, MalformedOutline};
use crate::code_complexity::cognitive::score::names::Name;
use crate::code_complexity::cognitive::score::stack::Stack;

/// A function no function encloses, with the name it's reported under.
pub struct Scored {
    pub id: FunctionId,
    pub name: ReportedName,
    /// Where its name is written.
    pub location: Position,
    /// Where the function itself starts.
    pub start: Position,
}

pub struct Walked {
    pub scored: Vec<Scored>,
    /// Every function's own name, for the recursion cycles they're on.
    pub functions: HashMap<FunctionId, Name>,
    pub entries: Vec<Entry>,
    /// Every call that links to a function.
    pub calls: Vec<CallMade>,
    /// The scored functions whose functions nest deeper than the limit.
    pub too_deep: HashSet<FunctionId>,
}

impl Walked {
    /// Without the calls made in a function that isn't scored. Nothing in it then has a call
    /// that links, so no cycle runs through it, and the call graph never holds a call made
    /// deeper than the limit.
    fn bounded(mut self) -> Self {
        self.calls
            .retain(|call| !self.too_deep.contains(&call.owner));
        self
    }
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
        reached: vec![None; outline.elements.len()],
        current: Holder::Root,
        pending: vec![Step::Visit {
            id: outline.root,
            holder: Holder::Root,
        }],
        scope: Scope::default(),
        walked: Walked {
            scored: vec![],
            functions: HashMap::new(),
            entries: vec![],
            calls: vec![],
            too_deep: HashSet::new(),
        },
    };
    while let Some(step) = walk.pending.pop() {
        walk.take(step)?;
    }
    walk.unreached()?;
    Ok(walk.walked.bounded())
}

/// What's left to do, in the order it's taken off the stack.
enum Step<'o> {
    /// Reaches an element, held by `holder`, and takes its steps.
    Visit { id: ElementId, holder: Holder },
    /// Puts the steps after it in a scope: a region, a function or a named grouping begins, or
    /// one ends and the walk is back in the scope around it.
    SetScope(Scope),
    /// Reads a conditional's else part, once its condition and branch are done.
    ElsePart {
        else_part: &'o ElsePart<ElementId, Mark>,
        keyword: &'o Mark,
        conditional: ElementId,
    },
}

struct Walk<'o> {
    outline: &'o Outline,
    /// What held each element the walk has reached, so none is reached twice.
    reached: Vec<Option<Holder>>,
    /// The element whose steps the walk is writing: what holds the elements they visit.
    current: Holder,
    pending: Vec<Step<'o>>,
    scope: Scope,
    walked: Walked,
}

/// What surrounds the current element. A handler that changes it returns the new scope as the
/// first of its steps and the scope around it as the last, so a change takes effect when the
/// steps it covers run, and ends with them.
#[derive(Clone, Default)]
struct Scope {
    /// The levels around the current element, inside its scored function.
    levels: Levels,
    /// The functions enclosing the current element, innermost on top.
    enclosing: Stack<FunctionId>,
    /// The scored function that owns what the walk charges: the outermost enclosing function.
    owner: Option<FunctionId>,
    /// The names of the named groupings around the current element, outside every function,
    /// innermost on top.
    groupings: Stack<String>,
}

impl Scope {
    /// No function encloses the current element: nothing is charged and nothing nests.
    fn outside_functions(&self) -> bool {
        self.owner.is_none()
    }

    /// This scope, one level deeper.
    fn within(&self, level: Level) -> Self {
        Self {
            levels: self.levels.within(level),
            ..self.clone()
        }
    }
}

impl<'o> Walk<'o> {
    fn take(&mut self, step: Step<'o>) -> Result<(), MalformedOutline> {
        let steps = match step {
            Step::Visit { id, holder } => self.visit(id, holder)?,
            Step::SetScope(scope) => {
                self.scope = scope;
                vec![]
            }
            Step::ElsePart {
                else_part,
                keyword,
                conditional,
            } => {
                self.current = Holder::Element(conditional);
                self.continue_chain(else_part, keyword)?
            }
        };
        self.pending.extend(steps.into_iter().rev());
        Ok(())
    }

    /// The steps an element takes, in order.
    fn visit(&mut self, id: ElementId, holder: Holder) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let element = self.reach(id, holder)?;
        self.current = Holder::Element(id);
        let plain = element.rest.as_slice();
        let steps = match &element.kind {
            Kind::Function(function) => self.function(id, function, plain),
            Kind::Grouping(grouping) => self.grouping(grouping, plain),
            Kind::Conditional(conditional) => self.chain(Clause::new(id, conditional, plain)),
            Kind::Ternary(ternary) => self.ternary(ternary, plain),
            Kind::Switch(switch) => self.switch(switch, plain),
            Kind::Loop(a_loop) => self.loop_(a_loop, plain),
            Kind::Try(a_try) => self.try_(a_try, plain),
            Kind::Logical(logical) => self.logical(id, &logical.operators, plain)?,
            Kind::Jump(jump) => self.jump(jump, plain),
            Kind::Call(call) => self.call(id, call, plain)?,
            Kind::Neutral(neutral) => self
                .visits(&neutral.parts)
                .chain(self.visits(plain))
                .collect(),
            Kind::Parentheses => self.visits(plain).collect(),
        };
        Ok(steps)
    }

    /// The element `id` names, held by `holder`, which the walk hasn't reached before.
    fn reach(&mut self, id: ElementId, holder: Holder) -> Result<&'o Element, MalformedOutline> {
        let element = self.peek(id, holder)?;
        let Some(reached) = self.reached.get_mut(id.index()) else {
            return Err(MalformedOutline::MissingElement { id, holder });
        };
        if let Some(first) = *reached {
            return Err(MalformedOutline::HeldTwice {
                id,
                first,
                second: holder,
            });
        }
        *reached = Some(holder);
        Ok(element)
    }

    /// The first element the walk never reached, as an error.
    fn unreached(&self) -> Result<(), MalformedOutline> {
        let mut ids = self.outline.ids().zip(&self.reached);
        match ids.find(|(_, reached)| reached.is_none()) {
            Some((id, _)) => Err(MalformedOutline::Unreached { id }),
            None => Ok(()),
        }
    }

    /// Visits of each element of `region`, held by the current element.
    fn visits(&self, region: &'o [ElementId]) -> impl Iterator<Item = Step<'o>> + use<'o> {
        let holder = self.current;
        region.iter().map(move |&id| Step::Visit { id, holder })
    }

    /// What `take` makes of the element `id` names, reaching the element only when that's
    /// something. So a lookahead claims exactly the elements it takes in, and the rest are
    /// left for their own visit.
    fn claim_if<T>(
        &mut self,
        id: ElementId,
        holder: Holder,
        take: impl FnOnce(&'o Element) -> Option<T>,
    ) -> Result<Option<T>, MalformedOutline> {
        let Some(taken) = take(self.peek(id, holder)?) else {
            return Ok(None);
        };
        self.reach(id, holder)?;
        Ok(Some(taken))
    }

    /// The element `id` names, held by `holder`, without reaching it.
    fn peek(&self, id: ElementId, holder: Holder) -> Result<&'o Element, MalformedOutline> {
        self.outline
            .element(id)
            .ok_or(MalformedOutline::MissingElement { id, holder })
    }

    /// A function no function encloses is scored, reported under the named groupings around
    /// it, and owns everything it encloses. Any other function opens a level for its body.
    /// Either way, its header sits at the level around it, and the function makes the calls
    /// written in it, its header's included.
    fn function(
        &mut self,
        f: FunctionId,
        function: &'o Function<ElementId, Mark>,
        plain: &'o [ElementId],
    ) -> Vec<Step<'o>> {
        let name = Name::of_function(&function.naming, &function.mark);
        let around = self.scope.clone();
        let mut header = Scope {
            enclosing: around.enclosing.push(f),
            ..around.clone()
        };
        let body = if around.outside_functions() {
            self.walked.scored.push(Scored {
                id: f,
                name: ReportedName::new(around.groupings.clone(), name.text.clone()),
                location: name.at,
                start: function.mark.at,
            });
            header.owner = Some(f);
            header.clone()
        } else {
            header.within(level(Region::FunctionBody, &function.mark))
        };
        self.walked.functions.insert(f, name);
        self.nest(&around);
        std::iter::once(Step::SetScope(header))
            .chain(self.visits(&function.header))
            .chain(self.visits(plain))
            .chain([Step::SetScope(body)])
            .chain(self.visits(&function.body))
            .chain([Step::SetScope(around)])
            .collect()
    }

    /// A function in `around` nests as deep as the functions enclosing it. Past the limit, the
    /// scored function around it isn't scored.
    fn nest(&mut self, around: &Scope) {
        if let Some(owner) = around.owner
            && around.enclosing.len() > FUNCTION_NESTING_LIMIT
        {
            self.walked.too_deep.insert(owner);
        }
    }

    /// A grouping's code sits at its own level. Outside every function, a named grouping
    /// prefixes the names of the functions in it.
    fn grouping(&mut self, grouping: &Grouping<Mark>, plain: &'o [ElementId]) -> Vec<Step<'o>> {
        let named = Name::of_grouping(&grouping.naming).filter(|_| self.scope.outside_functions());
        let Some(name) = named else {
            return self.visits(plain).collect();
        };
        let inside = Scope {
            groupings: self.scope.groupings.push(name.text),
            ..self.scope.clone()
        };
        self.scoped(inside, plain)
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
        let mut steps: Vec<Step<'o>> = self.visits(plain).collect();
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
        self.visits(carried).collect()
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
            if !matches!(
                self.peek(candidate, Holder::Element(id))?.kind,
                Kind::Function(_)
            ) {
                return Err(MalformedOutline::CandidateNotAFunction {
                    call: id,
                    candidate,
                });
            }
        }
        let candidate = only_candidate(&call.candidates);
        if let (Some(target), Some(owner)) = (candidate, self.scope.owner) {
            self.walked.calls.push(CallMade {
                by: self.scope.enclosing.clone(),
                owner,
                mark: call.mark.clone(),
                target,
            });
        }
        Ok(self.visits(callee_and_arguments).collect())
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
        let mut steps: Vec<Step<'o>> = self.visits(header).collect();
        for &(region, code) in governed {
            steps.extend(self.governed(level(region, at), code));
        }
        steps
    }

    /// A region one level deeper. Outside every function, nothing nests.
    fn governed(&self, level: Level, region: &'o [ElementId]) -> Vec<Step<'o>> {
        if self.scope.outside_functions() {
            return self.visits(region).collect();
        }
        self.scoped(self.scope.within(level), region)
    }

    /// `region`, walked in `inside`, then back in the current scope.
    fn scoped(&self, inside: Scope, region: &'o [ElementId]) -> Vec<Step<'o>> {
        std::iter::once(Step::SetScope(inside))
            .chain(self.visits(region))
            .chain([Step::SetScope(self.scope.clone())])
            .collect()
    }

    /// One for the structure, and one for each level around it.
    fn structural(&mut self, at: &Mark) {
        self.entry(at, Increment::Structure);
        if !self.scope.levels.is_empty() {
            self.entry(at, Increment::Nesting(self.scope.levels.clone()));
        }
    }

    /// Charges `increment` to the scored function around the current element, if any.
    fn entry(&mut self, at: &Mark, increment: Increment) {
        if let Some(owner) = self.scope.owner {
            self.walked.entries.push(Entry::at(owner, at, increment));
        }
    }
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
