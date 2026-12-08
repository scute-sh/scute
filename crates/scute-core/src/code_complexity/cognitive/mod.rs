//! Cognitive Complexity, scored on an outline of a file's code.
//!
//! Cognitive Complexity measures how hard a function is to read. The scorer reads an outline:
//! the file's code as elements that say what each piece is (a function, a conditional, a loop,
//! a logical operator, a call), with the language's own words for display. It never learns
//! which language wrote the outline, so every language is scored the same way. An outline that
//! isn't a tree of its own elements, or whose call names something other than a function as
//! what it may make run, is reported, not scored.
//!
//! # What's scored
//!
//! Every function that no other function encloses gets a score, and owns everything inside
//! it, nested functions included. A function inside another one isn't reported on its own.
//! Code outside every function, such as a field initializer, is charged to nobody.
//!
//! # What earns an increment
//!
//! - Each `if`, ternary, switch, loop and catch clause: +1.
//! - Each else-if, and each else of a conditional, a loop or a `try`: +1.
//! - Each run of like logical operators, read in source order: `a && b && c` is +1 and
//!   `a && b || c` is +2. Parentheses that only group don't break a run. A negated group is one
//!   operand of the run around it, and its inside has runs of its own: `a && !(b && c) && d`
//!   is +2.
//! - Each jump to a label, or across two levels or more: +1.
//! - Each function on a recursion cycle: +1, once, however many cycles it's on.
//!
//! Everything else earns nothing: blocks, `try` and `finally`, plain jumps, null-safe operators
//! and the function structure itself.
//!
//! # Nesting
//!
//! An `if`, a ternary, a switch, a loop or a catch clause also pays one for each level around
//! it. A level is a region code is nested in: a branch, a loop's body, a switch's cases, a
//! catch's body, or the body of a function inside the scored one. A structure's header (its
//! condition, its loop control, its subject) sits at the structure's own level: only what it
//! governs is one level deeper. An else-if and an else open a level but pay nothing for their
//! own depth.
//!
//! So each increment is one of four types: structural (a structure's +1), nesting (what a
//! structure pays for its depth), hybrid (an else-if's or an else's +1, which opens a level but
//! pays nothing for its depth) and fundamental (a run's, a jump's or a recursion's +1, which
//! opens no level).
//!
//! # Groupings
//!
//! A class, a module, a namespace, or a function that only stands in for one, is a grouping. It's
//! never scored and opens no level. Outside every function, each function directly in it is
//! scored on its own, and the grouping's own code earns nothing. Inside a function, a grouping is
//! part of that function's code.
//!
//! # Recursion
//!
//! A call links to a function when that's the only function it may make run. A call inside a
//! nested function is also made by every function around it. A function is on a cycle when its
//! calls lead back to it, directly or through other functions of the file. It's charged at its
//! first call, in source order, that leads back to it, and the evidence names a shortest cycle
//! through that call, unless too many functions lead back to each other (see Limits). Between
//! cycles of the same length, the one whose calls come first in source order wins.
//!
//! # Names
//!
//! A scored function is named after what's written around it, taking the first that exists:
//!
//! 1. the name it's bound to;
//! 2. the name a call's result is bound to, when it's that call's first function argument;
//! 3. its declared name;
//! 4. the call it's passed to, when the callee is a name or a chain of names, followed by the
//!    call's first argument in quotes when that's a string;
//! 5. the language's word for it ('lambda', 'arrow').
//!
//! The named groupings around it come first: `describe 'cart' > it 'adds'`, `Cart > total`. It's
//! located where its name is written, or at its first token when nothing names it.
//!
//! # Limits
//!
//! Two limits keep the cost of scoring bounded on code no one writes by hand, such as generated
//! code.
//!
//! Functions may nest [`FUNCTION_NESTING_LIMIT`](score::FUNCTION_NESTING_LIMIT) levels deep
//! inside a scored function. A function whose functions nest deeper isn't scored: it's reported
//! as not scored, with the reason, named and located like a scored one. The calls made inside it
//! link nothing, so no recursion cycle runs through it or through any function in it. Every other
//! function of the file is scored as usual. Other code nests as deep as it's written: else-if
//! chains, logical expressions and blocks have no limit.
//!
//! A cycle is traced through at most [`CYCLE_TRACING_LIMIT`](score::CYCLE_TRACING_LIMIT)
//! functions that each lead to all the others through their calls. Past that, each of them is
//! still charged its +1, at the same call, and the evidence names only the cycle's ends: the
//! function and the one its call goes to. A call straight back to its own function is always
//! named in full.

pub mod kind;
pub mod outline;
pub mod score;
