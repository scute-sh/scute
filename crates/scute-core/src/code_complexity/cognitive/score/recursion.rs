//! R12: recursion cycles in the file's call graph.

use std::collections::{HashMap, HashSet, VecDeque};

use super::evidence::{Detail, Evidence, FunctionRef, Rule};
use super::names::FunctionNames;
use super::walk::{CallMade, Entry, Walked};
use crate::code_complexity::cognitive::outline::FunctionId;

/// One fundamental entry for each function on a cycle, at its first call that leads back to
/// it, owned by its scored function.
pub fn entries(walked: &Walked, names: &FunctionNames) -> Vec<Entry> {
    let mut calls: Vec<&CallMade> = walked.calls.iter().collect();
    calls.sort_by_key(|call| call.mark.at.byte);
    let graph = Graph::new(&calls);
    let components = graph.components();
    let same_component = |a: FunctionId, b: FunctionId| components[&a] == components[&b];
    graph
        .nodes
        .iter()
        .filter_map(|&f| {
            let call = calls
                .iter()
                .find(|call| call.by.contains(&f) && same_component(call.target, f))?;
            let path = graph.shortest_path(call.target, f, |g| same_component(g, f));
            let cycle = std::iter::once(f).chain(path);
            Some(Entry {
                owner: walked.owners[&f],
                at: call.mark.at,
                evidence: Evidence {
                    rule: Rule::R12,
                    line: call.mark.at.line,
                    amount: 1,
                    label: call.mark.label.clone(),
                    detail: Detail::Recursion(cycle.map(|g| reference(g, names)).collect()),
                },
            })
        })
        .collect()
}

fn reference(f: FunctionId, names: &FunctionNames) -> FunctionRef {
    FunctionRef {
        name: names.own(f).to_owned(),
        line: names.location(f).at.line,
    }
}

/// C27: an edge F → G for each call made by F that resolves to G. Successors keep the source
/// order of their first call, so searches break ties by source order.
#[derive(Default)]
struct Graph {
    nodes: Vec<FunctionId>,
    successors: HashMap<FunctionId, Vec<FunctionId>>,
}

impl Graph {
    /// D12: a call is made by every function enclosing it.
    fn new(calls: &[&CallMade]) -> Self {
        let mut graph = Self::default();
        for call in calls {
            for &by in &call.by {
                graph.link(by, call.target);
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
        let mut parents = HashMap::new();
        let mut queue = VecDeque::from([from]);
        while let Some(f) = queue.pop_front().filter(|&f| f != to) {
            let unseen: Vec<FunctionId> = self
                .successors(f)
                .iter()
                .copied()
                .filter(|&g| within(g) && g != from && !parents.contains_key(&g))
                .collect();
            for g in unseen {
                parents.insert(g, f);
                queue.push_back(g);
            }
        }
        let mut path = vec![to];
        while let Some(&parent) = parents.get(path.last().expect("a path has an end")) {
            path.push(parent);
        }
        path.reverse();
        path
    }
}
