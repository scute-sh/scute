//! Recursion: the cycles of the file's call graph, and the functions on them.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::code_complexity::cognitive::outline::FunctionId;
use crate::code_complexity::cognitive::score::evidence::{FunctionRef, Increment};
use crate::code_complexity::cognitive::score::names::FunctionNames;
use crate::code_complexity::cognitive::score::walk::{CallMade, Entry};

/// One entry for each function on a cycle, at its first call that leads back to it, owned by
/// its scored function.
pub fn entries(
    calls: &[CallMade],
    owners: &HashMap<FunctionId, FunctionId>,
    names: &FunctionNames,
) -> Vec<Entry> {
    let calls = CallsMade::by_function(calls);
    let graph = Graph::new(&calls);
    let components = graph.components();
    let same_component = |a: FunctionId, b: FunctionId| components[&a] == components[&b];
    calls
        .functions
        .iter()
        .filter_map(|&f| {
            let back = calls
                .of(f)
                .iter()
                .find(|call| same_component(call.target, f))?;
            let path = graph.shortest_path(back.target, f, |g| same_component(g, f));
            let cycle = std::iter::once(f).chain(path);
            let cycle = cycle.map(|g| reference(g, names)).collect();
            Some(Entry::at(
                *owners
                    .get(&f)
                    .expect("a function that makes a call is one the walk entered"),
                &back.mark,
                Increment::Recursion(cycle),
            ))
        })
        .collect()
}

/// Each function's calls, in source order. A call is made by every function enclosing it.
/// A function is on a cycle exactly when one of its calls leads back to it: when the call's
/// target shares its component.
struct CallsMade<'w> {
    /// The functions that make calls, in the order of their first call.
    functions: Vec<FunctionId>,
    made: HashMap<FunctionId, Vec<&'w CallMade>>,
}

impl<'w> CallsMade<'w> {
    fn by_function(calls: &'w [CallMade]) -> Self {
        let mut in_order: Vec<&CallMade> = calls.iter().collect();
        in_order.sort_by_key(|call| call.mark.at.byte);
        let mut by_function = Self {
            functions: vec![],
            made: HashMap::new(),
        };
        for call in in_order {
            for &f in &call.by {
                by_function.add(f, call);
            }
        }
        by_function
    }

    fn add(&mut self, f: FunctionId, call: &'w CallMade) {
        let made = self.made.entry(f).or_default();
        if made.is_empty() {
            self.functions.push(f);
        }
        made.push(call);
    }

    fn of(&self, f: FunctionId) -> &[&'w CallMade] {
        &self.made[&f]
    }
}
fn reference(f: FunctionId, names: &FunctionNames) -> FunctionRef {
    FunctionRef {
        name: names.own(f).to_owned(),
        line: names.location(f).at.line,
    }
}

/// The file's call graph: an edge from one function to another for each call it makes that
/// links to the other. Successors keep the source order of their first call, so searches break
/// ties by source order.
#[derive(Default)]
struct Graph {
    nodes: Vec<FunctionId>,
    successors: HashMap<FunctionId, Vec<FunctionId>>,
}

impl Graph {
    fn new(calls: &CallsMade) -> Self {
        let mut graph = Self::default();
        for &f in &calls.functions {
            for call in calls.of(f) {
                graph.link(f, call.target);
            }
        }
        graph
    }

    fn link(&mut self, from: FunctionId, to: FunctionId) {
        self.node(to);
        let successors = self.node(from);
        if !successors.contains(&to) {
            successors.push(to);
        }
    }

    fn node(&mut self, f: FunctionId) -> &mut Vec<FunctionId> {
        if !self.successors.contains_key(&f) {
            self.nodes.push(f);
        }
        self.successors.entry(f).or_default()
    }

    fn successors(&self, f: FunctionId) -> &[FunctionId] {
        &self.successors[&f]
    }

    fn reversed(&self) -> Self {
        let mut reversed = Self::default();
        for &from in &self.nodes {
            reversed.node(from);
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
        while let Some(&parent) = parents.get(path.last().expect("a path has an end")) {
            path.push(parent);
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
