//! Cognitive Complexity, scored on an outline of a file's code.
//!
//! Cognitive Complexity measures how hard a function is to read. The scorer reads an outline:
//! the file's code as elements that say what each piece is (a function, a conditional, a loop,
//! a logical operator, a call), with the language's own words for display. It never learns
//! which language wrote the outline, so every language is scored the same way.
//!
//! # What's scored
//!
//! Every function that no other function encloses gets a score, and owns everything inside
//! it, nested functions included. A function inside another one isn't reported on its own.
//! Code outside every function, such as a field initializer, is charged to nobody.
//!
//! # What earns an increment
//!
//! - Each conditional, ternary, switch, loop and catch clause: +1.
//! - Each else-if and each else, whether of a conditional, a loop or a `try`: +1.
//! - Each run of like logical operators, read in source order: `a && b && c` is +1 and
//!   `a && b || c` is +2. Parentheses that only group don't break a run; a negation does.
//! - Each jump to a label, or across two levels or more: +1.
//! - Each function on a recursion cycle: +1, once, however many cycles it's on.
//!
//! Everything else earns nothing: blocks, `try` and `finally`, plain jumps, null-safe operators
//! and the function structure itself.
//!
//! # Nesting
//!
//! A conditional, ternary, switch, loop or catch clause also pays one for each level around it.
//! A level is a region code is nested in: a branch, a loop's body, a switch's cases, a catch's
//! body, or the body of a function inside the scored one. A structure's header (its condition,
//! its loop control, its subject) sits at the structure's own level: only what it governs is one
//! level deeper. An else-if and an else open a level but pay nothing for their own depth.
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
//! calls lead back to it, directly or through other functions of the file, and its evidence
//! names one shortest such cycle.
//!
//! # Names
//!
//! A scored function is named after what's written around it, taking the first that exists: the
//! name it's bound to, the name a call's result is bound to when it's that call's first function
//! argument, its declared name, the call it's passed to with that call's first string argument,
//! then the language's word for it. The named groupings around it come first:
//! `describe 'cart' > it 'adds'`, `Cart > total`. It's located where that name is written.

pub mod kind;
pub mod outline;
pub mod score;
