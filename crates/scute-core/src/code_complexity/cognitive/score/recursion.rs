//! Recursion: the cycles of the file's call graph, and the functions on them.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::code_complexity::cognitive::outline::FunctionId;
use crate::code_complexity::cognitive::score::CYCLE_TRACING_LIMIT;
use crate::code_complexity::cognitive::score::entry::Entry;
use crate::code_complexity::cognitive::score::evidence::{Cycle, FunctionRef, Increment};
use crate::code_complexity::cognitive::score::malformed::MalformedOutline;
use crate::code_complexity::cognitive::score::names::Name;
use crate::code_complexity::cognitive::score::walk::CallMade;

/// One entry for each function on a cycle, at its first call, in source order, that leads back
/// to it. A call is made by every function enclosing it, and it leads back to one of them when
/// its target shares that function's component.
///
/// `functions` names every function the walk reached. A function on a cycle it doesn't name was
/// reached through an element the walk never reached, and is reported as one.
pub fn entries(
    calls: &[CallMade],
    functions: &HashMap<FunctionId, Name>,
) -> Result<Vec<Entry>, MalformedOutline> {
    let in_order = InSourceOrder::of(calls);
    let components = Components::of(&in_order);
    let mut charged = HashSet::new();
    let mut entries = vec![];
    for (call, f) in in_order.made() {
        if components.leads_back(call, f) && !charged.contains(&f) {
            entries.push(components.entry(call, f, functions)?);
            charged.insert(f);
        }
    }
    Ok(entries)
}

/// The calls in source order, the order every tie between them is broken by.
struct InSourceOrder<'c>(Vec<&'c CallMade>);

impl<'c> InSourceOrder<'c> {
    fn of(calls: &'c [CallMade]) -> Self {
        let mut in_order: Vec<&CallMade> = calls.iter().collect();
        in_order.sort_by_key(|call| call.mark.at.byte);
        Self(in_order)
    }

    /// Each call with each function that makes it, in source order.
    fn made(&self) -> impl Iterator<Item = (&'c CallMade, FunctionId)> {
        self.0
            .iter()
            .flat_map(|&call| call.by.iter().map(move |&f| (call, f)))
    }
}

/// The call graph with its strongly connected components: each function's component id, and
/// how many functions each component holds.
struct Components {
    graph: Graph,
    of: HashMap<FunctionId, usize>,
    sizes: HashMap<usize, usize>,
}

impl Components {
    fn of(calls: &InSourceOrder) -> Self {
        let graph = Graph::new(calls);
        let of = graph.components();
        let mut sizes = HashMap::new();
        for &component in of.values() {
            *sizes.entry(component).or_default() += 1;
        }
        Self { graph, of, sizes }
    }

    fn same_component(&self, a: FunctionId, b: FunctionId) -> bool {
        let component = self.of.get(&a);
        component.is_some() && component == self.of.get(&b)
    }

    /// How many functions share `f`'s component, `f` included, when it's in the graph.
    fn size(&self, f: FunctionId) -> Option<usize> {
        self.of
            .get(&f)
            .and_then(|component| self.sizes.get(component))
            .copied()
    }

    /// Whether `call`, made by `f`, leads back to `f`.
    fn leads_back(&self, call: &CallMade, f: FunctionId) -> bool {
        self.same_component(call.target, f)
    }

    /// The entry for `f`, at `call`: a shortest cycle through that call, unless the call goes to
    /// another function and `f`'s component holds more functions than the scorer traces a cycle
    /// through.
    fn entry(
        &self,
        call: &CallMade,
        f: FunctionId,
        functions: &HashMap<FunctionId, Name>,
    ) -> Result<Entry, MalformedOutline> {
        let cycle = match self.size(f) {
            Some(among) if among > CYCLE_TRACING_LIMIT && call.target != f => Cycle::Untraced {
                function: reference(f, functions)?,
                called: reference(call.target, functions)?,
            },
            _ => Cycle::Traced(self.shortest_cycle(call, f, functions)?),
        };
        Ok(Entry::at(
            call.owner,
            &call.mark,
            Increment::Recursion(cycle),
        ))
    }

    /// A shortest cycle through `call`, made by `f`, starting and ending at `f`.
    fn shortest_cycle(
        &self,
        call: &CallMade,
        f: FunctionId,
        functions: &HashMap<FunctionId, Name>,
    ) -> Result<Vec<FunctionRef>, MalformedOutline> {
        let path = self
            .graph
            .shortest_path(call.target, f, |g| self.same_component(g, f));
        std::iter::once(f)
            .chain(path)
            .map(|g| reference(g, functions))
            .collect()
    }
}

/// `f` as a member of a recursion cycle, or the error of a function the walk never reached.
fn reference(
    f: FunctionId,
    functions: &HashMap<FunctionId, Name>,
) -> Result<FunctionRef, MalformedOutline> {
    functions
        .get(&f)
        .map(Name::reference)
        .ok_or(MalformedOutline::Unreached { id: f })
}

/// The file's call graph: an edge from one function to another for each call it makes that
/// links to the other. Successors keep the source order of their first call, so searches break
/// ties by source order.
#[derive(Default)]
struct Graph {
    nodes: Vec<FunctionId>,
    successors: HashMap<FunctionId, Vec<FunctionId>>,
    edges: HashSet<(FunctionId, FunctionId)>,
}

impl Graph {
    fn new(calls: &InSourceOrder) -> Self {
        let mut graph = Self::default();
        for (call, f) in calls.made() {
            graph.link(f, call.target);
        }
        graph
    }

    /// An edge from `from` to `to`, once however many calls make it.
    fn link(&mut self, from: FunctionId, to: FunctionId) {
        self.register(from);
        self.register(to);
        if self.edges.insert((from, to)) {
            self.successors.entry(from).or_default().push(to);
        }
    }

    /// `f` as a node of the graph, in the order functions first come up.
    fn register(&mut self, f: FunctionId) {
        if !self.successors.contains_key(&f) {
            self.nodes.push(f);
            self.successors.insert(f, vec![]);
        }
    }

    fn successors(&self, f: FunctionId) -> &[FunctionId] {
        self.successors.get(&f).map_or(&[], Vec::as_slice)
    }

    fn reversed(&self) -> Self {
        let mut reversed = Self::default();
        for &from in &self.nodes {
            reversed.register(from);
            for &to in self.successors(from) {
                reversed.link(to, from);
            }
        }
        reversed
    }

    /// Strongly connected components (Kosaraju): each function's component id.
    fn components(&self) -> HashMap<FunctionId, usize> {
        let reversed = self.reversed();
        let mut components = HashMap::new();
        for (id, start) in self.finishing_order().into_iter().rev().enumerate() {
            reversed.flood(start, id, &mut components);
        }
        components
    }

    /// Every function, after everything reachable from it.
    fn finishing_order(&self) -> Vec<FunctionId> {
        let mut visited = HashSet::new();
        let mut order = vec![];
        for &start in &self.nodes {
            if visited.insert(start) {
                self.post_order(start, &mut visited, &mut order);
            }
        }
        order
    }

    fn post_order(
        &self,
        start: FunctionId,
        visited: &mut HashSet<FunctionId>,
        order: &mut Vec<FunctionId>,
    ) {
        let mut stack = vec![(start, 0)];
        while let Some((f, next)) = stack.pop() {
            let Some(&successor) = self.successors(f).get(next) else {
                order.push(f);
                continue;
            };
            stack.push((f, next + 1));
            if visited.insert(successor) {
                stack.push((successor, 0));
            }
        }
    }

    /// Marks everything reachable from `start` that has no component yet as component `id`.
    fn flood(&self, start: FunctionId, id: usize, components: &mut HashMap<FunctionId, usize>) {
        let mut stack = vec![start];
        while let Some(f) = stack.pop() {
            if components.contains_key(&f) {
                continue;
            }
            components.insert(f, id);
            stack.extend(self.successors(f));
        }
    }

    /// A shortest path from `from` to `to` through functions `within` allows, both ends
    /// included. Ties go to the earliest call in source order.
    fn shortest_path(
        &self,
        from: FunctionId,
        to: FunctionId,
        within: impl Fn(FunctionId) -> bool,
    ) -> Vec<FunctionId> {
        let parents = self.search(from, to, within);
        let mut path = vec![to];
        let mut reached = to;
        while let Some(&parent) = parents.get(&reached) {
            path.push(parent);
            reached = parent;
        }
        path.reverse();
        path
    }

    /// Breadth first from `from` until `to`, through functions `within` allows: each function
    /// reached, with the one it was first reached from.
    fn search(
        &self,
        from: FunctionId,
        to: FunctionId,
        within: impl Fn(FunctionId) -> bool,
    ) -> HashMap<FunctionId, FunctionId> {
        let mut parents = HashMap::new();
        let mut queue = VecDeque::from([from]);
        while let Some(f) = queue.pop_front() {
            if f == to {
                break;
            }
            let unseen: Vec<FunctionId> = self
                .successors(f)
                .iter()
                .copied()
                .filter(|&g| within(g) && g != from && !parents.contains_key(&g))
                .collect();
            parents.extend(unseen.iter().map(|&g| (g, f)));
            queue.extend(unseen);
        }
        parents
    }
}
