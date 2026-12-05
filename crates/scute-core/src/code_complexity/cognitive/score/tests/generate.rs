//! Generated outlines for the property tests: files of top-level functions, some in groupings,
//! holding code made of every kind of the vocabulary. Marks sit at random lines, so outlines
//! come in every source order, and calls name functions of their own file.

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

use super::builder::*;
use super::paths::{for_each_node, marks_mut};
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::Mark;

/// Top-level functions keyed `{prefix}0`, `{prefix}1`…, some in a grouping, and code around
/// them. Every function of the file may be a call's candidate.
pub fn file_items(prefix: &'static str) -> impl Strategy<Value = Vec<Node>> {
    (vec(top_level_function(), 1..4), vec(statement(), 0..3)).prop_map(
        move |(functions, around)| {
            let mut items: Vec<Node> = functions
                .into_iter()
                .enumerate()
                .map(|(i, function)| function.keyed(&format!("{prefix}{i}")))
                .collect();
            items.extend(around);
            link_calls(&mut items, prefix);
            spread_positions(&mut items);
            items
        },
    )
}

/// A top-level function waiting for its key.
#[derive(Debug, Clone)]
struct TopLevel {
    line: u32,
    header: Vec<Node>,
    body: Vec<Node>,
    grouped: bool,
}

impl TopLevel {
    fn keyed(self, key: &str) -> Node {
        let function = function(self.line, key).header(self.header).body(self.body);
        if self.grouped {
            named_grouping(self.line, "Group").holds([function])
        } else {
            function
        }
    }
}

fn top_level_function() -> impl Strategy<Value = TopLevel> {
    (
        line(),
        vec(statement(), 0..2),
        vec(statement(), 0..5),
        any::<bool>(),
    )
        .prop_map(|(line, header, body, grouped)| TopLevel {
            line,
            header,
            body,
            grouped,
        })
}

/// Any code, made of every kind of the vocabulary. A call's candidates are slots, numbers that
/// `link_calls` turns into functions of the file.
fn statement() -> BoxedStrategy<Node> {
    let leaf = prop_oneof![
        Just(code()),
        line().prop_map(|line| jump_to_label(line, "break L", "L")),
        (line(), vec(0_usize..8, 0..3)).prop_map(|(line, slots)| {
            call(line, "f(…)").candidates(slots.iter().map(ToString::to_string))
        }),
    ];
    leaf.prop_recursive(4, 48, 4, |inner| {
        prop_oneof![
            many(&inner).prop_map(block),
            many(&inner).prop_map(neutral_claiming),
            many(&inner).prop_map(|nodes| grouping().holds(nodes)),
            nested_functions(&inner),
            conditionals(&inner),
            ternaries(&inner),
            switches(&inner),
            loops(&inner),
            tries(&inner),
            expressions(&inner),
            jumps(&inner),
            inner.prop_map(parens),
        ]
    })
    .boxed()
}

fn many(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Vec<Node>> + use<> {
    vec(inner.clone(), 0..4)
}

fn nested_functions(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let named_at = option::of(line());
    (line(), many(inner), many(inner), many(inner), named_at).prop_map(
        |(line, claimed, header, body, named_at)| {
            let function = lambda(line)
                .claimed_header(claimed)
                .header(header)
                .body(body);
            match named_at {
                Some(at) => function.bound(at, "bound"),
                None => function,
            }
        },
    )
}

fn conditionals(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner), else_shape(inner)).prop_map(
        |(line, header, then, otherwise)| otherwise.complete(if_(line).header(header).then(then)),
    )
}

fn ternaries(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner), many(inner)).prop_map(|(line, header, then, otherwise)| {
        ternary(line).header(header).then(then).otherwise(otherwise)
    })
}

fn switches(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner))
        .prop_map(|(line, header, cases)| switch(line).header(header).cases(cases))
}

fn loops(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let otherwise = option::of((line(), many(inner)));
    (line(), many(inner), many(inner), otherwise).prop_map(|(line, header, body, otherwise)| {
        let a_loop = loop_(line, "for").header(header).body(body);
        match otherwise {
            Some((line, branch)) => a_loop.else_clause(line, branch),
            None => a_loop,
        }
    })
}

fn tries(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let catches = vec((line(), many(inner)), 0..3);
    let otherwise = option::of((line(), many(inner)));
    (many(inner), catches, many(inner), otherwise).prop_map(
        |(protected, catches, finally, otherwise)| {
            let caught = catches
                .into_iter()
                .fold(try_(protected), |a_try, (line, body)| {
                    a_try.catch(line, body)
                })
                .finally(finally);
            match otherwise {
                Some((line, branch)) => caught.else_clause(line, branch),
                None => caught,
            }
        },
    )
}

/// Logical expressions whose operands are often expressions themselves, as precedence
/// writes them.
fn expressions(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let operand = prop_oneof![inner.clone(), short_expressions()];
    (vec(connective(), 1..3), vec(operand, 1..4))
        .prop_map(|(operators, operands)| logical(operators, operands))
}

fn short_expressions() -> impl Strategy<Value = Node> {
    (vec(connective(), 1..3), 1_usize..3)
        .prop_map(|(operators, count)| logical(operators, (0..=count).map(|_| code())))
}

fn jumps(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    prop_oneof![
        (line(), many(inner))
            .prop_map(|(line, carried)| jump_to_label(line, "break L", "L").carrying(carried)),
        (line(), 0_u32..4, many(inner)).prop_map(|(line, levels, carried)| {
            jump_by_levels(line, "break k", levels).carrying(carried)
        }),
    ]
}

/// The else part a generated conditional ends with.
#[derive(Debug, Clone)]
enum ElseShape {
    None,
    Block(u32, Vec<Node>),
    BlockHolding(u32, Box<Node>),
    Bare(u32, Vec<Node>),
    Elif(Box<Node>),
}

impl ElseShape {
    fn complete(self, conditional: Node) -> Node {
        match self {
            ElseShape::None => conditional,
            ElseShape::Block(line, nodes) => conditional.else_block(line, nodes),
            ElseShape::BlockHolding(line, node) => conditional.else_block_holding(line, *node),
            ElseShape::Bare(line, nodes) => conditional.else_(line, nodes),
            ElseShape::Elif(node) => conditional.elif(*node),
        }
    }
}

fn else_shape(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = ElseShape> + use<> {
    prop_oneof![
        Just(ElseShape::None),
        (line(), vec(inner.clone(), 0..3)).prop_map(|(line, nodes)| ElseShape::Block(line, nodes)),
        (line(), inner.clone())
            .prop_map(|(line, node)| ElseShape::BlockHolding(line, Box::new(node))),
        (line(), vec(inner.clone(), 1..3)).prop_map(|(line, nodes)| ElseShape::Bare(line, nodes)),
        inner
            .clone()
            .prop_map(|node| ElseShape::Elif(Box::new(node))),
    ]
}

fn connective() -> impl Strategy<Value = Operator<Mark>> {
    prop_oneof![
        line().prop_map(and),
        line().prop_map(or),
        line().prop_map(xor),
    ]
}

pub fn line() -> impl Strategy<Value = u32> {
    1_u32..200
}

/// Gives every mark of the file a position of its own, keeping its line, as no two tokens of a
/// source share a position.
pub fn spread_positions(items: &mut [Node]) {
    let mut next = 0;
    for_each_node(items, &mut |node| {
        for mark in marks_mut(node) {
            mark.at = position(mark.at.line, next);
            next += 1;
        }
    });
}

/// Keys every nested function, then turns each call's candidate slots into the keys of the
/// file's functions.
fn link_calls(items: &mut [Node], prefix: &str) {
    let mut keys = vec![];
    for_each_node(items, &mut |node| {
        if matches!(node.kind, Kind::Function(_)) {
            let nested = format!("{prefix}n{}", keys.len());
            keys.push(node.key.get_or_insert(nested).clone());
        }
    });
    for_each_node(items, &mut |node| {
        if let Kind::Call(call) = &mut node.kind {
            call.candidates
                .iter_mut()
                .for_each(|slot| resolve_slot(slot, &keys));
        }
    });
}

fn resolve_slot(slot: &mut String, keys: &[String]) {
    let index: usize = slot.parse().expect("a generated candidate is a slot");
    slot.clone_from(&keys[index % keys.len()]);
}
