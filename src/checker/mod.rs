//! Check each definition with a fresh virtual stack and resolve calls to earlier words.

mod assertions;
mod contracts;
#[cfg(test)]
mod coverage;
pub use assertions::{Assertion, Case, Law};
mod dictionary;
mod generic;
pub(crate) mod goals;
mod loans;
mod names;
pub(crate) mod navigation;
use names::Names;
mod quotation;
mod records;
mod stage;
mod workers;

#[cfg(target_arch = "wasm32")]
pub(crate) fn worker_target(id: usize, words: &[Word<'_>]) -> bool {
    let w = &words[id];
    w.quotable()
        && w.inputs.len() == 1
        && w.inputs[0].ty.transfer().is_some()
        && w.output.and_then(|v| v.ty.transfer()).is_some()
        && workers::validate_targets(std::iter::once(id), words, None).is_ok()
}
pub use dictionary::{Captured, Origin};
pub(crate) use stage::Captures;

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use crate::bindings::ui::{Control, Handler};
use crate::bindings::{self, Binding, ImageOp, Operation};
use crate::syntax::Element;
use crate::syntax::{
    Capture, Conditional, Declaration, Definition, Form, Loop, Resource, Spanned, Token, Type,
};
use crate::{Diagnostic, Span};

/// Only the checker constructs modules. Backends can inspect the words in source order.
#[derive(Debug)]
pub struct CheckedModule<'a> {
    user_count: usize,
    erased: Option<Box<CheckedModule<'a>>>,
    pub(crate) suite: assertions::Suite<'a>,
    words: Vec<Word<'a>>,
}

impl<'a> CheckedModule<'a> {
    /// Definitions from the user's file, in source order.
    pub fn words(&self) -> &[Word<'a>] {
        &self.words[..self.user_count]
    }

    /// Call indices address this table, including the bundled definitions.
    pub fn linked_words(&self) -> &[Word<'a>] {
        &self.words
    }

    pub(crate) fn erased(&self) -> &Self {
        self.erased.as_deref().unwrap_or(self)
    }

    /// Omit unused library code and its output ABI from standalone programs.
    pub(crate) fn compiled_words(&self) -> &[Word<'a>] {
        let program = &self.words[..self.words.len() - STANDARD.words.len()];
        if program
            .iter()
            .filter(|w| w.emitted())
            .flat_map(|w| &w.instructions)
            .any(|i| matches!(i.op, Op::Call(id) if id >= program.len()))
        {
            self.linked_words()
        } else {
            program
        }
    }
}

#[derive(Debug, Clone)]
pub struct Word<'a> {
    pub origin: Origin<'a>,
    pub declaration: Option<Declaration>,
    pub name: &'a str,
    /// The stable, qualified spelling used for lookup and inspection.
    pub path: String,
    pub exported: bool,
    pub inputs: Vec<Value>,
    pub instructions: Vec<Instruction<'a>>,
    pub output: Option<Value>,
    /// A direct or transitive depth query requires the caller's hidden stack height.
    pub needs_depth: bool,
}

impl Word<'_> {
    pub(crate) fn emitted(&self) -> bool {
        !matches!(
            self.origin,
            Origin::Template(_) | Origin::Compiler(_) | Origin::Generic(_) | Origin::Enum(_)
        )
    }

    fn quotable(&self) -> bool {
        self.declaration.is_none()
            && matches!(self.origin, Origin::Source | Origin::Generated { .. })
    }

    fn same_effect(&self, other: &Self) -> bool {
        self.inputs == other.inputs && self.output.map(|v| v.ty) == other.output.map(|v| v.ty)
    }
}

/// IDs are local to a definition. The inputs receive the first IDs, bottom to top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value {
    pub id: usize,
    pub ty: Type,
}

/// Operands and results name slots in the current frame, including saved values.
#[derive(Debug, Clone)]
pub struct Instruction<'a> {
    pub op: Op<'a>,
    /// Local values below the operands, excluding any caller prefix.
    pub prefix_len: usize,
    pub inputs: Vec<Value>,
    pub outputs: Vec<Value>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceOp {
    Push,
    Pop,
    At,
    Capacity,
    Put,
    Has,
    Find,
    Get,
    Remove,
    KeyAt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantOwner {
    Named(usize),
    Optional(crate::syntax::OptionType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op<'a> {
    /// Suspend the word's logical data stack until ContractCheck.
    ContractStart,
    /// A private read never puts the original owner on the data stack.
    ReadSlot {
        borrow: bool,
        snapshot: bool,
    },
    ContractCheck {
        post: bool,
    },
    NewSequence,
    SequenceLen,
    Sequence {
        constructor: usize,
        method: SequenceOp,
    },
    Variant {
        owner: VariantOwner,
        tag: usize,
    },
    VariantTag {
        owner: VariantOwner,
        tag: usize,
    },
    VariantPayload {
        owner: VariantOwner,
        tag: usize,
    },
    Pack,
    Field {
        record: usize,
        field: Option<usize>,
    },
    Cell(usize),
    BufferCell(usize),
    TakeBuffer,
    PutBuffer,
    Fetch,
    Buffer,
    BufferLen,
    ReadByte,
    WriteByte,
    CopyBytes,
    ByteSpan,
    Utf8Prefix,
    Utf8Byte,
    Utf8Bytes,
    Store,
    Parameter(usize),
    Splice(usize),
    Integer(i32),
    Text(&'a str),
    Binding(&'static Binding),
    Ui(Control),
    MakeString,
    Append,
    Clone,
    Borrow,
    BorrowMut,
    Push,
    Len,
    Dup,
    Swap,
    ToReturn,
    FromReturn,
    PeekReturn,
    Stack(StackWord),
    Depth,
    Emit,
    Cr,
    Print,
    Drop,
    Add,
    Multiply,
    Unary(Unary),
    Binary(Binary),
    Within,
    Divide {
        scaled: bool,
        result: Division,
    },
    /// On zero, continue immediately after the matching Else.
    If {
        otherwise: usize,
    },
    /// End of the true arm. Transfer inputs to join outputs and skip the false arm.
    Else {
        after: usize,
    },
    /// End of the false arm. Transfer inputs to the same join outputs.
    Then,
    /// The test instruction describes the results for the whole loop.
    Begin {
        test: usize,
    },
    /// The flag precedes the values to transfer on exit. UNTIL exits on true.
    LoopTest {
        until: bool,
        after: usize,
    },
    /// Simultaneously replace changing header slots, discarding iteration locals.
    Repeat {
        start: usize,
        first_local: usize,
    },
    /// Index into the module's word list.
    Call(usize),
    Quote(usize),
    Execute,
    Channel,
    Send,
    Recv,
    Close,
    Spawn,
    Join,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unary {
    Offset(i32),
    Negate,
    Abs,
    Double,
    Half,
    Invert,
    Zero(Comparison),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binary {
    Subtract,
    Min,
    Max,
    Compare(Comparison),
    UnsignedLess,
    UnsignedGreater,
    And,
    Or,
    Xor,
    LeftShift,
    RightShift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Division {
    Quotient,
    Remainder,
    Both,
}

/// Indices count from the bottom of the input suffix. Each input must
/// occur exactly once in keep or discard. Copies follow the retained IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackWord {
    pub keep: &'static [usize],
    pub copy: &'static [usize],
    pub discard: &'static [usize],
}

impl StackWord {
    fn arity(self) -> usize {
        self.keep.len() + self.discard.len()
    }

    fn apply(
        self,
        args: &[Value],
        loans: &mut loans::Loans,
        span: &Span,
        fresh: &mut impl FnMut(Type) -> Value,
    ) -> Result<Vec<Value>, Diagnostic> {
        let mut result: Vec<_> = self.keep.iter().map(|&i| args[i]).collect();
        for &i in self.copy {
            check_copy(args[i], "copy", span)?;
            result.push(fresh(args[i].ty));
        }
        for &i in self.discard {
            let dropped = &args[i..=i];
            loans.check_use(Op::Drop, dropped, span)?;
            loans.update(Op::Drop, dropped, &[], span);
        }
        Ok(result)
    }
}

const fn stack_word(
    keep: &'static [usize],
    copy: &'static [usize],
    discard: &'static [usize],
) -> Op<'static> {
    Op::Stack(StackWord {
        keep,
        copy,
        discard,
    })
}

// Name, stack effect and help text shared by resolution and both dictionaries.
type Builtin = (&'static str, &'static str, &'static str, Op<'static>);

const fn unary(name: &'static str, op: Unary, help: &'static str) -> Builtin {
    (name, "i32 -- i32", help, Op::Unary(op))
}

const fn binary(name: &'static str, op: Binary, help: &'static str) -> Builtin {
    (name, "i32 i32 -- i32", help, Op::Binary(op))
}

const fn predicate(name: &'static str, cmp: Comparison, help: &'static str) -> Builtin {
    binary(name, Binary::Compare(cmp), help)
}

const fn zero_test(name: &'static str, cmp: Comparison, help: &'static str) -> Builtin {
    unary(name, Unary::Zero(cmp), help)
}

pub(crate) const BUILTINS: &[Builtin] = &[
    (
        "ui-button",
        "-- Button",
        "Get the host button in this frame.",
        Op::Ui(Control::Get(Element::Button)),
    ),
    (
        "ui-label",
        "-- Label",
        "Get the host text label in this frame.",
        Op::Ui(Control::Get(Element::Label)),
    ),
    (
        "ui-canvas",
        "-- Canvas",
        "Get the host canvas in this frame.",
        Op::Ui(Control::Get(Element::Canvas)),
    ),
    (
        "marker!",
        "x y Canvas --",
        "Place a marker on the 24 by 12 grid, counting from zero.",
        Op::Ui(Control::Marker),
    ),
    (
        "text!",
        "text element --",
        "Write a literal, String or i32 as plain button or label text.",
        Op::Ui(Control::Text),
    ),
    (
        "on-click",
        "Button xt --",
        "Bind a handler ( i32 -- ) receiving 1 per activation.",
        Op::Ui(Control::Listen(Handler::Click)),
    ),
    (
        "on-point",
        "Canvas xt --",
        "Bind a handler ( i32 i32 -- ) receiving column then row.",
        Op::Ui(Control::Listen(Handler::Point)),
    ),
    (
        "channel",
        "T -- Receiver<T> Sender<T>",
        "Start a capacity-one channel with a message or task.",
        Op::Channel,
    ),
    (
        "send",
        "Sender<T> T -- Sending<T>",
        "Move a message or task, then join the send after space is available.",
        Op::Send,
    ),
    (
        "recv",
        "Receiver<T> -- Receiver<T> T",
        "Receive the oldest message and wake a waiting sender.",
        Op::Recv,
    ),
    (
        "close",
        "endpoint --",
        "Close this end of a channel.",
        Op::Close,
    ),
    (
        "spawn",
        "A xt -- Task<B>",
        "Move an input into a checked worker.",
        Op::Spawn,
    ),
    (
        "join",
        "Task<B> -- B",
        "Collect a task once in its spawning frame.",
        Op::Join,
    ),
    (
        "execute",
        "… xt -- …",
        "Invoke the quoted word with its checked stack effect.",
        Op::Execute,
    ),
    (
        "param",
        "-- i32",
        "Insert the captured integer inside a defining word.",
        Op::Parameter(0),
    ),
    (
        "splice",
        "syntax",
        "Call a named code capture in a defining word.",
        Op::Splice(0),
    ),
    (
        "take-buffer",
        "Cell<Buffer> -- Buffer",
        "Move the buffer out, leaving its cell empty.",
        Op::TakeBuffer,
    ),
    (
        "buffer",
        "i32 -- Buffer",
        "Allocate 0 to 1048576 zeroed bytes.",
        Op::Buffer,
    ),
    (
        "b@",
        "&Buffer i32 -- i32",
        "Read a byte at a zero-based index.",
        Op::ReadByte,
    ),
    (
        "b!",
        "&mut Buffer i32 i32 --",
        "Write a byte at index, then end the loan.",
        Op::WriteByte,
    ),
    (
        "bspan",
        "&Buffer &Buffer i32 -- i32",
        "Scan from an offset while the 256-byte class has a nonzero entry. Return the stopping offset.",
        Op::ByteSpan,
    ),
    (
        "bcopy",
        "&Buffer &mut Buffer i32 i32 i32 --",
        "Copy count bytes from source offset to destination offset. End both loans.",
        Op::CopyBytes,
    ),
    (
        "@",
        "Cell<i32> -- i32",
        "Read an integer variable.",
        Op::Fetch,
    ),
    (
        "!",
        "i32 Cell<i32> -- | Buffer Cell<Buffer> --",
        "Store an integer or move a buffer into its cell.",
        Op::Store,
    ),
    (
        "emit",
        "i32 --",
        "Write one Unicode scalar as UTF-8.",
        Op::Emit,
    ),
    ("cr", "--", "Write one line feed.", Op::Cr),
    (
        ".",
        "i32 --",
        "Write a signed decimal integer followed by a space.",
        Op::Print,
    ),
    (
        ">r",
        "T --",
        "Move the top value to this word's return stack.",
        Op::ToReturn,
    ),
    (
        "r>",
        "-- T",
        "Restore the top saved value to the data stack.",
        Op::FromReturn,
    ),
    (
        "r@",
        "-- T",
        "Copy a saved integer, token, location or static text without removing it.",
        Op::PeekReturn,
    ),
    (
        "dup",
        "T -- T T",
        "Copy an integer, token, location or static text.",
        Op::Dup,
    ),
    (
        "swap",
        "A B -- B A",
        "Exchange the top two values.",
        Op::Swap,
    ),
    ("drop", "T --", "Discard a value or end a borrow.", Op::Drop),
    (
        "over",
        "A B -- A B A",
        "Copy the second value. It must be an integer, token, location or static text.",
        stack_word(&[0, 1], &[0], &[]),
    ),
    (
        "rot",
        "A B C -- B C A",
        "Move the third value to the top.",
        stack_word(&[1, 2, 0], &[], &[]),
    ),
    (
        "-rot",
        "A B C -- C A B",
        "Move the top value below the next two.",
        stack_word(&[2, 0, 1], &[], &[]),
    ),
    (
        "nip",
        "A B -- B",
        "Discard the second value.",
        stack_word(&[1], &[], &[0]),
    ),
    (
        "tuck",
        "A B -- B A B",
        "Copy the top value under the second. Only integers, tokens, locations and static text can be copied.",
        stack_word(&[1, 0], &[1], &[]),
    ),
    (
        "2dup",
        "A B -- A B A B",
        "Copy the top pair of integers, tokens, locations or static text.",
        stack_word(&[0, 1], &[0, 1], &[]),
    ),
    (
        "2drop",
        "A B --",
        "Discard two values, top first.",
        stack_word(&[], &[], &[1, 0]),
    ),
    (
        "2swap",
        "A B C D -- C D A B",
        "Exchange the top two pairs.",
        stack_word(&[2, 3, 0, 1], &[], &[]),
    ),
    (
        "2over",
        "A B C D -- A B C D A B",
        "Copy the lower pair of integers, tokens, locations or static text.",
        stack_word(&[0, 1, 2, 3], &[0, 1], &[]),
    ),
    (
        "depth",
        "-- i32",
        "Count all data stack entries before pushing the count.",
        Op::Depth,
    ),
    (
        "+",
        "i32 i32 -- i32",
        "Add two integers with wrapping.",
        Op::Add,
    ),
    (
        "*",
        "i32 i32 -- i32",
        "Multiply two integers with wrapping.",
        Op::Multiply,
    ),
    binary(
        "-",
        Binary::Subtract,
        "Subtract the top value from the one below, wrapping in 32 bits.",
    ),
    unary("1+", Unary::Offset(1), "Add one with wrapping."),
    unary("1-", Unary::Offset(-1), "Subtract one with wrapping."),
    unary("2+", Unary::Offset(2), "Add two with wrapping."),
    unary("2-", Unary::Offset(-2), "Subtract two with wrapping."),
    unary("negate", Unary::Negate, "Reverse the sign with wrapping."),
    unary(
        "abs",
        Unary::Abs,
        "Absolute value with wrapping at the most negative integer.",
    ),
    unary("2*", Unary::Double, "Double with wrapping."),
    unary(
        "2/",
        Unary::Half,
        "Arithmetic right shift by one. Round down.",
    ),
    binary("min", Binary::Min, "Keep the smaller signed value."),
    binary("max", Binary::Max, "Keep the larger signed value."),
    (
        "/",
        "i32 i32 -- i32",
        "Divide by the top value, truncating toward zero.",
        Op::Divide {
            scaled: false,
            result: Division::Quotient,
        },
    ),
    (
        "mod",
        "i32 i32 -- i32",
        "Remainder after division toward zero. Takes the dividend's sign.",
        Op::Divide {
            scaled: false,
            result: Division::Remainder,
        },
    ),
    (
        "/mod",
        "i32 i32 -- i32 i32",
        "Push the remainder, then the quotient truncated toward zero.",
        Op::Divide {
            scaled: false,
            result: Division::Both,
        },
    ),
    (
        "*/",
        "i32 i32 i32 -- i32",
        "Multiply the first two in 64 bits, then divide by the top value.",
        Op::Divide {
            scaled: true,
            result: Division::Quotient,
        },
    ),
    (
        "*/mod",
        "i32 i32 i32 -- i32 i32",
        "Multiply in 64 bits and divide. Push remainder then quotient.",
        Op::Divide {
            scaled: true,
            result: Division::Both,
        },
    ),
    predicate(
        "=",
        Comparison::Equal,
        "Push -1 if a is equal to b, else 0.",
    ),
    zero_test(
        "0=",
        Comparison::Equal,
        "Push -1 if the top is equal to zero, else 0.",
    ),
    predicate(
        "<>",
        Comparison::NotEqual,
        "Push -1 if a is different from b, else 0.",
    ),
    zero_test(
        "0<>",
        Comparison::NotEqual,
        "Push -1 if the top is different from zero, else 0.",
    ),
    predicate(
        "<",
        Comparison::Less,
        "Push -1 if a is less than b, else 0.",
    ),
    zero_test(
        "0<",
        Comparison::Less,
        "Push -1 if the top is less than zero, else 0.",
    ),
    predicate(
        ">",
        Comparison::Greater,
        "Push -1 if a is greater than b, else 0.",
    ),
    zero_test(
        "0>",
        Comparison::Greater,
        "Push -1 if the top is greater than zero, else 0.",
    ),
    predicate(
        "<=",
        Comparison::LessEqual,
        "Push -1 if a is at most b, else 0.",
    ),
    zero_test(
        "0<=",
        Comparison::LessEqual,
        "Push -1 if the top is at most zero, else 0.",
    ),
    predicate(
        ">=",
        Comparison::GreaterEqual,
        "Push -1 if a is at least b, else 0.",
    ),
    zero_test(
        "0>=",
        Comparison::GreaterEqual,
        "Push -1 if the top is at least zero, else 0.",
    ),
    ("true", "-- i32", "All 32 bits set (-1).", Op::Integer(-1)),
    ("false", "-- i32", "All 32 bits clear (0).", Op::Integer(0)),
    binary(
        "u<",
        Binary::UnsignedLess,
        "Push -1 if unsigned a is below b, else 0.",
    ),
    binary(
        "u>",
        Binary::UnsignedGreater,
        "Push -1 if unsigned a is above b, else 0.",
    ),
    (
        "within",
        "i32 i32 i32 -- i32",
        "Test x low high. Push -1 from low inclusive to high exclusive, wrapping through zero, else 0.",
        Op::Within,
    ),
    binary("and", Binary::And, "Bitwise AND."),
    binary("or", Binary::Or, "Bitwise OR."),
    binary("xor", Binary::Xor, "Bitwise exclusive OR."),
    binary(
        "lshift",
        Binary::LeftShift,
        "Shift left by 0 to 31 bits, filling with zeros.",
    ),
    binary(
        "rshift",
        Binary::RightShift,
        "Shift right by 0 to 31 bits, filling with zeros.",
    ),
    (
        "string",
        "str -- String",
        "Create an owned string from static text.",
        Op::MakeString,
    ),
    (
        "clone",
        "T -- T T",
        "Copy a String, Image or Buffer into an independent owner.",
        Op::Clone,
    ),
    (
        "append",
        "String str -- String",
        "Append text and return the owner.",
        Op::Append,
    ),
    (
        "&",
        "T -- T &T",
        "Borrow a String, Image, Buffer or record for reading.",
        Op::Borrow,
    ),
    (
        "&mut",
        "T -- T &mut T",
        "Borrow a String, Image or Buffer exclusively.",
        Op::BorrowMut,
    ),
    (
        "push",
        "&mut String str --",
        "Append text through an exclusive borrow.",
        Op::Push,
    ),
    (
        "utf8@",
        "&String i32 -- i32",
        "Read one UTF-8 byte and end the loan.",
        Op::Utf8Byte,
    ),
    (
        "utf8-bytes",
        "&String -- Buffer",
        "Copy UTF-8 bytes into a fresh buffer and end the loan.",
        Op::Utf8Bytes,
    ),
    (
        "utf8-prefix",
        "&String i32 -- String",
        "Copy the first n bytes at a UTF-8 boundary and end the loan.",
        Op::Utf8Prefix,
    ),
    (
        "len",
        "&String -- i32 | &Buffer -- i32 | &Sequence -- i32 | &Map -- i32",
        "Count bytes in text or buffers, or entries in collections, and end this borrow.",
        Op::Len,
    ),
];

pub(crate) fn primitives() -> impl Iterator<Item = (&'static str, String, &'static str)> {
    BUILTINS
        .iter()
        .map(|&(name, effect, help, _)| (name, effect.to_owned(), help))
        .chain(bindings::all().map(|b| {
            let effect = if b.op == Operation::Image(ImageOp::Invert) {
                format!("i32 -- i32 | {}", b.effect())
            } else {
                b.effect()
            };
            (b.name, effect, b.help)
        }))
}

fn builtin(name: &str) -> Option<Op<'static>> {
    BUILTINS
        .iter()
        .find(|b| b.0.eq_ignore_ascii_case(name))
        .map(|b| b.3)
        .or_else(|| {
            bindings::all()
                .find(|b| b.name.eq_ignore_ascii_case(name))
                .map(Op::Binding)
        })
}

/// A checked prompt can leave any number of results. Its references must all end.
#[derive(Debug)]
pub(crate) struct Submission<'a> {
    #[cfg(target_arch = "wasm32")]
    pub dictionary: &'a str,
    pub module: CheckedModule<'a>,
    pub definition_ends: Vec<usize>,
    pub end: usize,
    pub scopes: crate::syntax::Namespaces,
    pub instructions: Vec<Instruction<'a>>,
    pub outputs: Vec<Value>,
}

#[cfg(test)]
pub(crate) fn submission<'a>(
    source: &'a str,
    types: &[Type],
) -> Result<Submission<'a>, Diagnostic> {
    check_submission(source, types, &mut Captures::default(), &[])
}

pub(crate) fn check_submission<'a>(
    source: &'a str,
    types: &[Type],
    captures: &mut Captures,
    tokens: &[(usize, usize)],
) -> Result<Submission<'a>, Diagnostic> {
    let input = crate::syntax::parse_input(source, true)?;
    input.require_closed()?;
    let definition_ends = input.definitions.iter().map(|d| d.end.end).collect();
    let mut budget = dictionary::Budget::default();
    let mut names = Names {
        scopes: input.names,
        ..Names::default()
    };
    let mut module = lower_with(input.definitions, captures, &mut budget, &mut names)?;
    budget.base = module.words.len();
    budget.tokens.extend_from_slice(tokens);
    let inputs: Vec<_> = types
        .iter()
        .enumerate()
        .map(|(id, &ty)| Value { id, ty })
        .collect();
    let end = source.len()..source.len();
    let (instructions, outputs) = check_body(
        "prompt",
        &inputs,
        &input.expression,
        &end,
        &names,
        module.linked_words(),
        Some(DefinitionContext {
            spec: None,
            template: None,
            budget: &mut budget,
            prompt: true,
        }),
    )?;
    module.words.append(&mut budget.instances);
    module.check_tests(input.tests, input.laws, &names)?;
    Ok(Submission {
        #[cfg(target_arch = "wasm32")]
        dictionary: &source[..input.end],
        module,
        definition_ends,
        end: input.end,
        scopes: names.scopes,
        instructions,
        outputs,
    })
}

#[derive(Debug)]
struct Library<'a> {
    words: Vec<Word<'a>>,
    sources: Vec<&'a str>,
}

// This trusted input is part of the build. Its spans never refer to user source.
static STANDARD: LazyLock<Library<'static>> = LazyLock::new(|| {
    check_library(include_str!("standard.kf")).unwrap_or_else(|message| panic!("{message}"))
});

fn check_library(source: &str) -> Result<Library<'_>, String> {
    let render = |e: Diagnostic| e.render("standard.kf", source);
    let parsed = crate::syntax::parse_input(source, false).map_err(render)?;
    let definitions = parsed.definitions;
    let mut start = 0;
    let mut sources = Vec::new();
    for def in &definitions {
        if def.exported || def.name.value.eq_ignore_ascii_case("main") {
            return Err(render(Diagnostic::new(
                def.name.span.clone(),
                "library words must be private helpers",
            )));
        }
        sources.push(source[start..def.end.end].trim());
        start = def.end.end;
    }
    let mut words = check_definitions(
        definitions,
        Vec::new(),
        &mut Captures::default(),
        &mut dictionary::Budget::default(),
        &mut Names {
            scopes: parsed.names,
            ..Names::default()
        },
    )
    .map_err(render)?;
    for word in &mut words {
        word.origin = Origin::Library;
    }
    Ok(Library { words, sources })
}

pub(crate) fn library_words() -> impl Iterator<Item = (&'static Word<'static>, &'static str)> {
    STANDARD.words.iter().zip(STANDARD.sources.iter().copied())
}

pub(crate) fn lower(input: crate::syntax::Input<'_>) -> Result<CheckedModule<'_>, Diagnostic> {
    input.require_closed()?;
    let mut names = Names {
        scopes: input.names,
        ..Names::default()
    };
    // Erase before allocating IDs, private generic instances or loop targets.
    // The complete source is checked first, in every build mode.
    let erased = input
        .definitions
        .iter()
        .any(|d| !d.spec.clauses.is_empty())
        .then(|| input.definitions.clone());
    let mut captures = Captures::default();
    let mut module = lower_with(
        input.definitions,
        &mut captures,
        &mut dictionary::Budget::default(),
        &mut names,
    )?;
    module.check_tests(input.tests, input.laws, &names)?;
    if let Some(mut definitions) = erased {
        for d in &mut definitions {
            d.spec = Default::default();
        }
        names.ids.clear();
        module.erased = Some(Box::new(lower_with(
            definitions,
            &mut captures,
            &mut dictionary::Budget::default(),
            &mut names,
        )?));
    }
    Ok(module)
}

fn lower_with<'a>(
    definitions: Vec<Definition<'a>>,
    captures: &mut Captures,
    budget: &mut dictionary::Budget<'a>,
    names: &mut Names,
) -> Result<CheckedModule<'a>, Diagnostic> {
    let user_count = definitions.len();
    let mut words =
        check_definitions(definitions, STANDARD.words.clone(), captures, budget, names)?;

    // Public indices must survive an append even when it creates private helpers.
    let mut positions = vec![0; words.len()];
    let mut next = [0, user_count, words.len() - STANDARD.words.len()];
    let group = |w: &Word<'_>| match w.origin {
        Origin::Quotation | Origin::Instance => 1,
        Origin::Library => 2,
        _ => 0,
    };
    for (id, word) in words.iter().enumerate() {
        let cursor = &mut next[group(word)];
        positions[id] = *cursor;
        *cursor += 1;
    }
    words.sort_by_key(group);
    let relocate = |id: usize| positions[id];
    for inst in words.iter_mut().flat_map(|word| &mut word.instructions) {
        if let Op::Call(id)
        | Op::Quote(id)
        | Op::Variant {
            owner: VariantOwner::Named(id),
            ..
        }
        | Op::VariantTag {
            owner: VariantOwner::Named(id),
            ..
        }
        | Op::VariantPayload {
            owner: VariantOwner::Named(id),
            ..
        }
        | Op::Field { record: id, .. }
        | Op::Sequence {
            constructor: id, ..
        } = &mut inst.op
        {
            *id = relocate(*id);
        }
        for v in inst.inputs.iter_mut().chain(&mut inst.outputs) {
            if let Type::Xt(effect) = &mut v.ty {
                *effect = relocate(*effect);
            }
        }
    }
    let module = CheckedModule {
        words,
        user_count,
        erased: None,
        suite: assertions::Suite::default(),
    };
    // Prompt expressions and tests resolve names after private helpers move.
    names.ids = module
        .words
        .iter()
        .enumerate()
        .filter(|(_, w)| !matches!(w.origin, Origin::Quotation | Origin::Instance))
        .map(|(i, w)| (w.path.to_ascii_lowercase(), i))
        .collect();
    Ok(module)
}

// The editor may still have declarations when checking a body fails.
// Validate the dictionary before trusting any of those names.
fn index_definitions(
    definitions: &[Definition<'_>],
    words: &[Word<'_>],
    names: &mut Names,
) -> Result<usize, Diagnostic> {
    // Index names up front to distinguish unknown words from forbidden forward calls.
    for (id, word) in words.iter().enumerate() {
        names.ids.insert(word.name.to_ascii_lowercase(), id);
    }
    let mut index = words.len();
    for def in definitions {
        let name = def.name.value.to_ascii_lowercase();
        if builtin(&name).is_some()
            || matches!(
                name.as_str(),
                "export"
                    | "image"
                    | "str"
                    | "i32"
                    | "variable"
                    | "constant"
                    | "buffer:"
                    | "make"
                    | "'"
                    | "["
                    | "]"
                    | "{"
                    | "}"
            )
        {
            return Err(Diagnostic::new(def.name.span.clone(), "reserved word name"));
        }
        let key = names.scopes.path(&def.name).to_ascii_lowercase();
        if key != name && names.ids.get(&name).is_some_and(|id| *id < words.len()) {
            return Err(Diagnostic::new(
                def.name.span.clone(),
                "standard library word cannot be redefined",
            ));
        }
        if let Some(previous) = names.ids.insert(key, index) {
            let reason = if previous < words.len() {
                "standard library word cannot be redefined"
            } else {
                "duplicate word definition"
            };
            return Err(Diagnostic::new(def.name.span.clone(), reason));
        }
        index += 1 + quotation::count(def);
    }

    let constructors: HashMap<_, _> = definitions
        .iter()
        .filter_map(|d| {
            let member = match d.form {
                Form::Enum(_) => "variant constructor",
                Form::Record(_) => "record field",
                Form::Sequence(_) if d.output.as_ref().unwrap().value.is_map() => "map operation",
                Form::Sequence(_) => "sequence operation",
                _ => return None,
            };
            Some((names.scopes.path(&d.name).to_ascii_lowercase(), member))
        })
        .collect();
    for def in definitions {
        if let Some((prefix, _)) = names.scopes.path(&def.name).split_once('.')
            && let Some(kind) = constructors.get(&prefix.to_ascii_lowercase())
        {
            return Err(Diagnostic::new(
                def.name.span.clone(),
                format!("word name conflicts with a {kind}"),
            ));
        }
    }
    Ok(index)
}

fn check_definitions<'a>(
    definitions: Vec<Definition<'a>>,
    mut words: Vec<Word<'a>>,
    captures: &mut Captures,
    expansion: &mut dictionary::Budget<'a>,
    names: &mut Names,
) -> Result<Vec<Word<'a>>, Diagnostic> {
    let index = index_definitions(&definitions, &words, names)?;
    words.reserve(definitions.len());
    expansion.base = index;
    let mut cells = 0;
    let mut buffers = 0;
    let mut remaining = crate::runtime::storage::RETAINED;
    for mut def in definitions {
        if !matches!(def.form, Form::Plain) && def.name.value.eq_ignore_ascii_case("main") {
            return Err(Diagnostic::new(
                def.name.span,
                "main must be an ordinary word",
            ));
        }
        if matches!(def.form, Form::Generic) {
            words.push(generic::declare(def, names, &words)?);
            continue;
        }
        if matches!(
            def.form,
            Form::Enum(_) | Form::Record(_) | Form::Sequence(_)
        ) {
            words.push(records::constructor(def, names));
            continue;
        }
        if let Form::Computed(argument) = &def.form {
            let n = captures
                .resolve(argument, 1, names, &words)
                .map_err(|mut error| {
                    error.expansion_span = Some(def.name.span.clone());
                    error
                })?;
            def.declaration = Some(Spanned {
                value: Declaration::Constant(n[0]),
                span: argument.span.clone(),
            });
        }
        if let Form::Make { template, argument } = def.form {
            let site = def.name.span.clone();
            let (word, helpers) = expansion
                .make(def.name, template, argument, names, &words, captures)
                .map_err(|mut e| {
                    e.expansion_span = Some(site);
                    e
                })?;
            words.push(word);
            words.extend(helpers);
        } else if let Some(decl) = def.declaration {
            if def.name.value.eq_ignore_ascii_case("main") {
                return Err(Diagnostic::new(def.name.span, "main must be a word"));
            }
            let (op, ty) = match decl.value {
                Declaration::Constant(n) => (Op::Integer(n), Type::I32),
                Declaration::Buffer(n) => {
                    let bytes = crate::runtime::storage::byte_length(n)
                        .map_err(|reason| Diagnostic::new(decl.span.clone(), reason))?;
                    remaining = remaining.checked_sub(bytes).ok_or_else(|| {
                        Diagnostic::new(decl.span.clone(), "initial buffers exceed 2 MiB")
                    })?;
                    buffers += 1;
                    (Op::BufferCell(buffers - 1), Type::BufferCell)
                }
                Declaration::Variable(_) => {
                    cells += 1;
                    (Op::Cell(cells - 1), Type::Cell)
                }
            };
            let value = Value { id: 0, ty };
            words.push(Word {
                name: def.name.value,
                path: names.scopes.path(&def.name),
                origin: match (&def.form, decl.value) {
                    (Form::Computed(_), Declaration::Constant(n)) => Origin::Computed(n),
                    _ => Origin::Source,
                },
                declaration: Some(decl.value),
                exported: false,
                inputs: vec![],
                instructions: vec![Instruction {
                    op,
                    prefix_len: 0,
                    inputs: vec![],
                    outputs: vec![value],
                    span: decl.span,
                }],
                output: Some(value),
                needs_depth: false,
            });
        } else {
            words.push(check_word(def, names, &words, expansion)?);
        }
    }
    debug_assert_eq!(words.len(), expansion.base);
    words.append(&mut expansion.instances);
    Ok(words)
}

fn check_signature(def: &Definition<'_>) -> Result<(), Diagnostic> {
    if def.name.value.eq_ignore_ascii_case("main")
        && (def.exported
            || !def.inputs.is_empty()
            || def.output.as_ref().map(|t| t.value) != Some(Type::I32))
    {
        return Err(Diagnostic::new(
            def.name.span.clone(),
            "main must be private with effect ( -- i32 )",
        ));
    }
    for ty in def.inputs.iter().chain(&def.output) {
        if def.exported && !matches!(ty.value, Type::I32 | Type::String | Type::Buffer) {
            return Err(Diagnostic::new(
                ty.span.clone(),
                "only i32, String and Buffer values can cross an export boundary",
            ));
        }
    }
    Ok(())
}

fn require_type(value: Value, expected: Type, span: &Span) -> Result<(), Diagnostic> {
    if value.ty != expected {
        return Err(Diagnostic::new(
            span.clone(),
            format!("expected {expected}, found {}", value.ty),
        ));
    }
    Ok(())
}

// A pending specialization has a reserved index beyond the source dictionary.
fn callee<'c, 'a>(
    id: usize,
    earlier: &'c [Word<'a>],
    budget: Option<&'c dictionary::Budget<'a>>,
) -> &'c Word<'a> {
    earlier.get(id).unwrap_or_else(|| {
        let b = budget.expect("pending instance in definition");
        &b.instances[id - b.base]
    })
}

fn take_inputs(
    stack: &mut Vec<Value>,
    op: Op<'_>,
    earlier: &[Word<'_>],
    word: &str,
    span: &Span,
    slots: &[Capture<'_>],
    budget: Option<&dictionary::Budget<'_>>,
) -> Result<Vec<Value>, Diagnostic> {
    let top = stack.last().map(|v| v.ty);
    let mut take = |arity| {
        let Some(start) = stack.len().checked_sub(arity) else {
            return Err(Diagnostic::new(
                span.clone(),
                format!(
                    "stack underflow in `{word}`: need {arity}, found {}",
                    stack.len()
                ),
            ));
        };
        Ok(stack.split_off(start))
    };
    let expected: &[Type] = match op {
        Op::ContractStart | Op::ReadSlot { .. } | Op::ContractCheck { .. } => {
            unreachable!("private contract check")
        }
        Op::Pack => unreachable!("record constructor"),
        Op::NewSequence => unreachable!("sequence constructor"),
        Op::SequenceLen => {
            let args = take(1)?;
            if !matches!(args[0].ty, Type::Shared(Resource::Sequence(_))) {
                return Err(Diagnostic::new(
                    span.clone(),
                    "len requires a shared sequence loan",
                ));
            }
            return Ok(args);
        }
        Op::Sequence {
            constructor,
            method,
        } => {
            let word = &earlier[constructor];
            let Origin::Sequence(item) = word.origin else {
                unreachable!()
            };
            let expected = method.inputs(word.output.unwrap().ty, item);
            let args = take(expected.len())?;
            for (&v, ty) in args.iter().zip(expected) {
                require_type(v, ty, span)?;
            }
            return Ok(args);
        }
        Op::Variant { owner, tag } => {
            let payload = owner.payload(earlier, tag);
            let args = take(usize::from(payload.is_some()))?;
            if owner.ty(earlier).parameter().is_some() {
                return Err(Diagnostic::new(
                    span.clone(),
                    "option constructor needs a bound payload type",
                ));
            }
            if let Some(ty) = payload {
                require_type(args[0], ty, span)?;
            }
            return Ok(args);
        }
        Op::VariantPayload { owner, .. } | Op::VariantTag { owner, .. } => {
            let args = take(1)?;
            require_type(args[0], owner.ty(earlier), span)?;
            return Ok(args);
        }
        Op::Field { record, field } => {
            let args = take(1)?;
            records::check_field(&earlier[record], args[0], field, span)?;
            return Ok(args);
        }
        Op::Cell(_) | Op::BufferCell(_) => unreachable!("generated cell declaration"),
        Op::Fetch => &[Type::Cell],
        Op::TakeBuffer => &[Type::BufferCell],
        Op::PutBuffer => &[Type::Buffer, Type::BufferCell],
        Op::Buffer => &[Type::I32],
        Op::BufferLen => &[Type::Shared(Resource::Buffer)],
        Op::ReadByte => &[Type::Shared(Resource::Buffer), Type::I32],
        Op::ByteSpan => &[
            Type::Shared(Resource::Buffer),
            Type::Shared(Resource::Buffer),
            Type::I32,
        ],
        Op::CopyBytes => &[
            Type::Shared(Resource::Buffer),
            Type::Exclusive(Resource::Buffer),
            Type::I32,
            Type::I32,
            Type::I32,
        ],
        Op::Utf8Bytes => &[Type::Shared(Resource::String)],
        Op::Utf8Byte | Op::Utf8Prefix => &[Type::Shared(Resource::String), Type::I32],
        Op::WriteByte => &[Type::Exclusive(Resource::Buffer), Type::I32, Type::I32],
        Op::Store => &[Type::I32, Type::Cell],
        Op::Integer(_) | Op::Parameter(_) | Op::Text(_) | Op::Depth | Op::Cr => {
            return Ok(Vec::new());
        }
        Op::Stack(rule) => return take(rule.arity()),
        Op::Dup | Op::Drop | Op::ToReturn => return take(1),
        Op::FromReturn | Op::PeekReturn => return Ok(Vec::new()),
        Op::Swap => return take(2),
        Op::If { .. } | Op::LoopTest { .. } | Op::Unary(_) | Op::Print | Op::Emit => &[Type::I32],
        Op::Begin { .. } | Op::Repeat { .. } => unreachable!("generated loop markers"),
        Op::Else { .. } | Op::Then => unreachable!("generated branch exits"),
        Op::Add | Op::Multiply | Op::Binary(_) | Op::Divide { scaled: false, .. } => {
            &[Type::I32, Type::I32]
        }
        Op::Within | Op::Divide { scaled: true, .. } => &[Type::I32; 3],
        Op::MakeString => &[Type::Str],
        Op::Ui(Control::Get(_)) => return Ok(Vec::new()),
        Op::Ui(Control::Marker) => &[Type::I32, Type::I32, Type::Element(Element::Canvas)],
        Op::Ui(Control::Text) => {
            let args = take(2)?;
            if !matches!(args[0].ty, Type::I32 | Type::Str | Type::String)
                || !matches!(args[1].ty, Type::Element(Element::Button | Element::Label))
            {
                return Err(Diagnostic::new(
                    span.clone(),
                    "text! requires text or i32 followed by a Button or Label",
                ));
            }
            return Ok(args);
        }
        Op::Ui(Control::Listen(event)) => {
            let args = take(2)?;
            let (element, arity, effect) = match event {
                Handler::Click => (Element::Button, 1, "( i32 -- )"),
                Handler::Point => (Element::Canvas, 2, "( i32 i32 -- )"),
            };
            require_type(args[0], Type::Element(element), span)?;
            let Type::Xt(id) = args[1].ty else {
                return Err(Diagnostic::new(
                    span.clone(),
                    "handler requires an execution token",
                ));
            };
            let handler = &earlier[id];
            if handler.inputs.len() != arity
                || handler.inputs.iter().any(|v| v.ty != Type::I32)
                || handler.output.is_some()
            {
                return Err(Diagnostic::new(
                    span.clone(),
                    format!("handler requires {effect}"),
                ));
            }
            return Ok(args);
        }
        Op::Binding(binding) => binding.inputs,
        Op::Clone | Op::Borrow | Op::BorrowMut => {
            let args = take(1)?;
            if matches!(args[0].ty, Type::Sequence(_)) && op == Op::Clone {
                return Err(Diagnostic::new(
                    span.clone(),
                    if args[0].ty.is_map() {
                        "cannot clone a map, move it instead"
                    } else {
                        "cannot clone a sequence, move it instead"
                    },
                ));
            }
            if matches!(args[0].ty, Type::Optional(_)) && op != Op::Borrow {
                return Err(Diagnostic::new(
                    span.clone(),
                    "move an option or match its payload",
                ));
            }
            if matches!(args[0].ty, Type::Record(_)) && op != Op::Borrow {
                return Err(Diagnostic::new(
                    span.clone(),
                    "use & to read a record or move its fields with Type.*",
                ));
            }
            if args[0].ty.resource().is_none() {
                return Err(Diagnostic::new(
                    span.clone(),
                    format!("expected String, Image or Buffer, found {}", args[0].ty),
                ));
            }
            return Ok(args);
        }
        Op::Push => &[Type::Exclusive(Resource::String), Type::Str],
        Op::Len => &[Type::Shared(Resource::String)],
        Op::Append => &[Type::String, Type::Str],
        Op::Splice(index) => {
            let effect = slots[index].code.as_ref().unwrap();
            let args = take(effect.inputs.len())?;
            for (&arg, param) in args.iter().zip(&effect.inputs) {
                require_type(arg, param.value, span)?;
            }
            return Ok(args);
        }
        Op::Channel => {
            let args = take(1)?;
            if args[0].ty.message().is_none() {
                return Err(Diagnostic::new(
                    span.clone(),
                    "channel requires a transferable message",
                ));
            }
            return Ok(args);
        }
        Op::Send => {
            let args = take(2)?;
            let Type::Sender(t) = args[0].ty else {
                return Err(Diagnostic::new(
                    span.clone(),
                    "send requires a sender below its message",
                ));
            };
            if args[1].ty.message() != Some(t) {
                require_type(args[1], t.ty(), span)?;
            }
            return Ok(args);
        }
        Op::Recv | Op::Close => {
            let args = take(1)?;
            match (op, args[0].ty) {
                (_, Type::Receiver(_)) | (Op::Close, Type::Sender(_)) => return Ok(args),
                _ => {
                    return Err(Diagnostic::new(
                        span.clone(),
                        if op == Op::Recv {
                            "recv requires a receiver endpoint"
                        } else {
                            "close requires an endpoint"
                        },
                    ));
                }
            }
        }
        Op::Spawn => {
            let Some(Type::Xt(effect)) = top else {
                return Err(Diagnostic::new(
                    span.clone(),
                    "spawn requires an execution token",
                ));
            };
            let target = &earlier[effect];
            let ([input], Some(result)) = (target.inputs.as_slice(), target.output) else {
                return Err(Diagnostic::new(
                    span.clone(),
                    "worker requires one input and one result",
                ));
            };
            if input.ty.transfer().is_none() || result.ty.transfer().is_none() {
                return Err(Diagnostic::new(
                    span.clone(),
                    "worker input and result must be transferable",
                ));
            }
            let args = take(2)?;
            require_type(args[0], input.ty, span)?;
            return Ok(args);
        }
        Op::Join => {
            let args = take(1)?;
            if !matches!(args[0].ty, Type::Task(_) | Type::Sending(_)) {
                return Err(Diagnostic::new(span.clone(), "join requires a task"));
            }
            return Ok(args);
        }
        Op::Quote(_) => return Ok(Vec::new()),
        Op::Call(_) | Op::Execute => {
            let (index, extra) = match (op, top) {
                (Op::Call(id), _) => (id, 0),
                (Op::Execute, Some(Type::Xt(effect))) => (effect, 1),
                _ => {
                    return Err(Diagnostic::new(
                        span.clone(),
                        "execute requires an execution token",
                    ));
                }
            };
            let target = callee(index, earlier, budget);
            if matches!(target.origin, Origin::Template(_)) {
                return Err(Diagnostic::new(
                    span.clone(),
                    "use make to specialize a defining word",
                ));
            }
            let parameters = &target.inputs;
            let args = take(parameters.len() + extra)?;
            for (&arg, param) in args.iter().zip(parameters) {
                if param.ty.parameter().is_none() {
                    require_type(arg, param.ty, span)?;
                }
            }
            return Ok(args);
        }
    };
    let args = take(expected.len())?;
    for (&arg, &ty) in args.iter().zip(expected) {
        require_type(arg, ty, span)?;
    }
    Ok(args)
}

fn check_word<'a>(
    def: Definition<'a>,
    names: &Names,
    earlier: &[Word<'a>],
    budget: &mut dictionary::Budget<'a>,
) -> Result<Word<'a>, Diagnostic> {
    check_signature(&def)?;
    let inputs: Vec<_> = def
        .inputs
        .iter()
        .enumerate()
        .map(|(id, t)| Value { id, ty: t.value })
        .collect();
    let template = match &def.form {
        Form::Template(slots) => Some(slots.as_slice()),
        _ => None,
    };
    let (instructions, mut stack) = check_body(
        def.name.value,
        &inputs,
        &def.body,
        &def.end,
        names,
        earlier,
        Some(DefinitionContext {
            spec: Some(&def.spec),
            template,
            budget,
            prompt: false,
        }),
    )?;
    let path = names.scopes.path(&def.name);
    let origin = if let Form::Template(slots) = def.form {
        if slots.is_empty() && !instructions.iter().any(|i| i.op == Op::Parameter(0)) {
            return Err(Diagnostic::new(
                def.name.span,
                "defining word must use param",
            ));
        }
        for (id, slot) in slots.iter().enumerate() {
            if !instructions
                .iter()
                .any(|i| matches!(i.op, Op::Parameter(n) | Op::Splice(n) if n==id))
            {
                return Err(Diagnostic::new(slot.name.span.clone(), "unused capture"));
            }
        }
        Origin::Template(dictionary::Template {
            site: def.name.span,
            slots,
        })
    } else if matches!(def.form, Form::Compiler) {
        let mut depth = 1;
        for part in &def.body {
            if let Token::Word(name) = part.value
                && let Some(id) = names.get(name, &part.span)?
                && let Origin::Compiler(parent) = earlier[id].origin
            {
                depth = depth.max(parent + 1);
            }
        }
        if depth > 32 {
            return Err(Diagnostic::new(
                def.name.span,
                "compiler expansion depth exceeds 32",
            ));
        }
        Origin::Compiler(depth)
    } else {
        Origin::Source
    };
    let expected = usize::from(def.output.is_some());
    if stack.len() != expected {
        return Err(Diagnostic::new(
            def.end,
            format!(
                "stack effect mismatch in `{}`: expected {expected} {} at return, found {}",
                def.name.value,
                if expected == 1 { "value" } else { "values" },
                stack.len()
            ),
        ));
    }
    if let Some(result) = def.output {
        require_type(stack[0], result.value, &def.end)?;
    }
    let needs_depth = instructions.iter().any(|inst| match inst.op {
        Op::Depth | Op::Execute | Op::Splice(_) => true,
        Op::Call(index) => callee(index, earlier, Some(budget)).needs_depth,
        _ => false,
    });
    Ok(Word {
        origin,
        declaration: None,
        needs_depth,
        name: def.name.value,
        path,
        exported: def.exported,
        inputs,
        instructions,
        output: stack.pop(),
    })
}

fn check_copy(value: Value, action: &str, span: &Span) -> Result<(), Diagnostic> {
    if value.ty.is_copy() {
        return Ok(());
    }
    let reason = if value.ty.linear() {
        "cannot copy a task or endpoint".to_string()
    } else if matches!(value.ty, Type::Optional(_)) {
        format!(
            "cannot {action} an owned {}, use MATCH to move its payload",
            value.ty
        )
    } else if matches!(value.ty, Type::Sequence(_)) {
        format!(
            "cannot {action} an owned {}, move it or borrow it",
            value.ty
        )
    } else if matches!(value.ty, Type::Record(_)) {
        format!(
            "cannot {action} an owned {}, move it or read a copyable field with &",
            value.ty
        )
    } else if value.ty.resource().is_some() {
        format!(
            "cannot {action} an owned {}, use clone for an independent copy",
            value.ty
        )
    } else {
        format!("cannot {action} a reference")
    };
    Err(Diagnostic::new(span.clone(), reason))
}

struct DefinitionContext<'a, 'c> {
    spec: Option<&'c crate::syntax::Specification<'a>>,
    prompt: bool,
    template: Option<&'c [Capture<'c>]>,
    budget: &'c mut dictionary::Budget<'a>,
}

fn check_body<'a>(
    name: &str,
    inputs: &[Value],
    body: &[Spanned<Token<'a>>],
    end: &Span,
    names: &Names,
    earlier: &[Word<'a>],
    context: Option<DefinitionContext<'a, '_>>,
) -> Result<(Vec<Instruction<'a>>, Vec<Value>), Diagnostic> {
    let mut state = State {
        stack: inputs.to_vec(),
        saved: Vec::new(),
        loans: loans::Loans::default(),
    };
    let spec = context.as_ref().and_then(|c| c.spec);
    let mut checker = Body {
        slots: vec![],
        template: context.as_ref().and_then(|c| c.template),
        prompt: context.as_ref().is_some_and(|c| c.prompt),
        budget: context.map(|c| c.budget),
        name,
        names,
        earlier,
        next_id: inputs.len(),
        instructions: Vec::with_capacity(body.len()),
    };
    if let Some(spec) = spec {
        checker.contracted(spec, body, &mut state)?;
    } else {
        checker.block(body, &mut state)?;
    }
    if !state.saved.is_empty() {
        return Err(Diagnostic::new(
            end.clone(),
            format!(
                "unbalanced return stack in `{name}`: {} saved, restore with R>",
                state.saved.len()
            ),
        ));
    }
    state.loans.finish(end)?;
    if state.stack.iter().any(|v| matches!(v.ty, Type::Element(_))) {
        return Err(Diagnostic::new(
            end.clone(),
            "element handle cannot escape this frame",
        ));
    }
    if state.stack.iter().any(|v| v.ty.linear()) {
        return Err(Diagnostic::new(
            end.clone(),
            "task or endpoint cannot escape, use join or close before returning",
        ));
    }
    workers::validate(
        &checker.instructions,
        earlier,
        checker.budget.as_deref(),
        checker.prompt,
    )?;
    Ok((checker.instructions, state.stack))
}

#[derive(Clone)]
struct State {
    stack: Vec<Value>,
    saved: Vec<Value>,
    loans: loans::Loans,
}

impl State {
    fn values(&self) -> impl Iterator<Item = Value> + '_ {
        self.stack.iter().chain(&self.saved).copied()
    }

    fn values_mut(&mut self) -> impl Iterator<Item = &mut Value> {
        self.stack.iter_mut().chain(&mut self.saved)
    }

    fn check_join(&self, other: &Self, end: &Span, context: &str) -> Result<(), Diagnostic> {
        let pairs = self
            .stack
            .iter()
            .zip(&other.stack)
            .chain(self.saved.iter().zip(&other.saved));
        self.loans.check_join(&other.loans, pairs, end, context)?;
        for (name, a, b) in [
            ("data", &self.stack, &other.stack),
            ("return", &self.saved, &other.saved),
        ] {
            if a.len() != b.len() {
                return Err(Diagnostic::new(
                    end.clone(),
                    format!(
                        "{context}: {name} stack height mismatch ({} vs {})",
                        a.len(),
                        b.len()
                    ),
                ));
            }
            for (i, (left, right)) in a.iter().zip(b).enumerate() {
                if left.ty != right.ty {
                    if matches!((left.ty, right.ty), (Type::Xt(_), Type::Xt(_))) {
                        return Err(Diagnostic::new(
                            end.clone(),
                            format!("{context}: execution token effects differ on {name} stack"),
                        ));
                    }
                    return Err(Diagnostic::new(
                        end.clone(),
                        format!(
                            "{context}: {name} stack type mismatch at position {} ({} vs {})",
                            i + 1,
                            left.ty,
                            right.ty
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

struct Body<'a, 'ctx> {
    slots: Vec<contracts::Slot<'a>>,
    template: Option<&'ctx [Capture<'ctx>]>,
    name: &'ctx str,
    names: &'ctx Names,
    earlier: &'ctx [Word<'a>],
    prompt: bool,
    budget: Option<&'ctx mut dictionary::Budget<'a>>,
    next_id: usize,
    instructions: Vec<Instruction<'a>>,
}

impl<'a> Body<'a, '_> {
    fn conditional(
        &mut self,
        start: &Span,
        branch: &Conditional<'a>,
        state: &mut State,
    ) -> Result<(), Diagnostic> {
        let head = self.branch_start(start, state)?;
        let mut taken = state.clone();
        self.nested(start, &branch.when_true, &mut taken)?;
        let split = self.branch_else(
            head,
            branch.otherwise.as_ref().unwrap_or(&branch.end),
            &taken,
        );
        self.nested(start, &branch.when_false, state)?;
        self.branch_join(split, taken, state, &branch.end, "IF arms")
    }

    fn branch_start(&mut self, start: &Span, state: &mut State) -> Result<usize, Diagnostic> {
        let op = Op::If { otherwise: 0 };
        let flag = take_inputs(
            &mut state.stack,
            op,
            self.earlier,
            self.name,
            start,
            &[],
            None,
        )?;
        let head = self.instructions.len();
        self.instructions.push(Instruction {
            op,
            inputs: flag,
            outputs: vec![],
            prefix_len: state.stack.len(),
            span: start.clone(),
        });

        Ok(head)
    }

    fn branch_else(&mut self, head: usize, span: &Span, taken: &State) -> usize {
        let split = self.instructions.len();
        self.instructions[head].op = Op::If {
            otherwise: split + 1,
        };
        self.instructions.push(Instruction {
            op: Op::Else { after: 0 },
            inputs: vec![],
            outputs: vec![],
            prefix_len: taken.stack.len(),
            span: span.clone(),
        });
        split
    }

    fn branch_join(
        &mut self,
        split: usize,
        taken: State,
        state: &mut State,
        end: &Span,
        context: &str,
    ) -> Result<(), Diagnostic> {
        taken.check_join(state, end, context)?;
        let after = self.instructions.len() + 1;
        let yes = &mut self.instructions[split];
        yes.op = Op::Else { after };
        let mut no = Instruction {
            op: Op::Then,
            inputs: vec![],
            outputs: vec![],
            prefix_len: state.stack.len(),
            span: end.clone(),
        };
        for (left, right) in taken.values().zip(state.values_mut()) {
            if left != *right {
                yes.inputs.push(left);
                no.inputs.push(*right);
                *right = Value {
                    id: self.next_id,
                    ty: left.ty,
                };
                self.next_id += 1;
                yes.outputs.push(*right);
                no.outputs.push(*right);
            }
        }
        self.instructions.push(no);
        Ok(())
    }

    fn loop_block(
        &mut self,
        start: &Span,
        block: &Loop<'a>,
        state: &mut State,
    ) -> Result<(), Diagnostic> {
        let header = state.clone();
        let first_local = self.next_id;
        let head = self.instructions.len();
        self.instructions.push(Instruction {
            op: Op::Begin { test: 0 },
            inputs: Vec::new(),
            outputs: Vec::new(),
            prefix_len: state.stack.len(),
            span: start.clone(),
        });
        self.nested(start, &block.test, state)?;
        let until = block.while_body.is_none();
        let marker = block
            .while_body
            .as_ref()
            .map_or(&block.end, |body| &body.span);
        let op = Op::LoopTest { until, after: 0 };
        let flag = take_inputs(
            &mut state.stack,
            op,
            self.earlier,
            self.name,
            marker,
            &[],
            None,
        )?;
        let test = self.instructions.len();
        self.instructions[head].op = Op::Begin { test };
        self.instructions.push(Instruction {
            op,
            inputs: flag,
            outputs: Vec::new(),
            prefix_len: state.stack.len(),
            span: marker.clone(),
        });

        // WHILE exits with the post-test state even on the first test. Only
        // the continuing path runs the body. UNTIL has no further body.
        let mut back = state.clone();
        if let Some(body) = &block.while_body {
            state.loans.check_exit(&header.loans, marker)?;
            self.nested(start, &body.value, &mut back)?;
        }
        header.check_join(&back, &block.end, "loop entry and repeat")?;

        let mut repeat = Instruction {
            op: Op::Repeat {
                start: head + 1,
                first_local,
            },
            inputs: Vec::new(),
            outputs: Vec::new(),
            prefix_len: back.stack.len(),
            span: block.end.clone(),
        };
        let mut changing = HashSet::new();
        for (input, output) in header.values().zip(back.values()) {
            if input != output {
                changing.insert(input.id);
                repeat.inputs.push(output);
                repeat.outputs.push(input);
            }
        }
        self.instructions.push(repeat);
        let after = self.instructions.len();
        let exit = &mut self.instructions[test];
        exit.op = Op::LoopTest { until, after };
        // A changed slot needs a fresh identity outside the loop. In
        // particular, an enclosing IF must distinguish it from its old value.
        for value in state.values_mut() {
            if value.id >= first_local || changing.contains(&value.id) {
                exit.inputs.push(*value);
                value.id = self.next_id;
                self.next_id += 1;
                exit.outputs.push(*value);
            }
        }
        Ok(())
    }

    fn nested(
        &mut self,
        start: &Span,
        body: &[Spanned<Token<'a>>],
        state: &mut State,
    ) -> Result<(), Diagnostic> {
        if let Some(budget) = &mut self.budget {
            budget.enter(start)?;
        }
        let result = self.block(body, state);
        if let Some(budget) = &mut self.budget {
            budget.leave();
        }
        result
    }

    fn block(&mut self, body: &[Spanned<Token<'a>>], state: &mut State) -> Result<(), Diagnostic> {
        let mut tokens = body.iter();
        while let Some(token) = tokens.next() {
            if let Token::Match { arms, end } = &token.value {
                self.match_arms(arms, end, state)?;
                continue;
            }
            if let Token::Loop(block) = &token.value {
                self.loop_block(&token.span, block, state)?;
                continue;
            }
            if let Token::If(branch) = &token.value {
                self.conditional(&token.span, branch, state)?;
                continue;
            }
            if self.read_slot(token, state)? {
                continue;
            }
            let mut op = resolve(
                token,
                self.names,
                self.earlier,
                state.stack.last().map(|v| v.ty),
                self.budget.as_deref().map_or(&[None; 3], |b| &b.bindings),
            )?;
            if matches!(op, Op::Parameter(_) | Op::Splice(_)) {
                let slots = self.template.ok_or_else(|| {
                    Diagnostic::new(
                        token.span.clone(),
                        "param or splice requires a defining word",
                    )
                })?;
                if !slots.is_empty() {
                    let Some(Spanned {
                        value: Token::Word(name),
                        span,
                    }) = tokens.next()
                    else {
                        return Err(Diagnostic::new(
                            token.span.clone(),
                            "expected capture name after param or splice",
                        ));
                    };
                    let index = slots
                        .iter()
                        .position(|c| c.name.value.eq_ignore_ascii_case(name))
                        .ok_or_else(|| Diagnostic::new(span.clone(), "unknown capture"))?;
                    op = match (op, slots[index].code.is_some()) {
                        (Op::Parameter(_), false) => Op::Parameter(index),
                        (Op::Splice(_), true) => Op::Splice(index),
                        (_, true) => {
                            return Err(Diagnostic::new(
                                span.clone(),
                                "use splice with a code capture",
                            ));
                        }
                        _ => {
                            return Err(Diagnostic::new(
                                span.clone(),
                                "splice requires a code capture",
                            ));
                        }
                    };
                } else if matches!(op, Op::Splice(_)) {
                    return Err(Diagnostic::new(
                        token.span.clone(),
                        "splice requires a named code capture",
                    ));
                }
            }
            self.apply(op, &token.span, state)?;
        }
        Ok(())
    }

    fn apply(&mut self, mut op: Op<'a>, span: &Span, state: &mut State) -> Result<(), Diagnostic> {
        let State {
            stack,
            saved,
            loans,
        } = state;
        let mut args = take_inputs(
            stack,
            op,
            self.earlier,
            self.name,
            span,
            self.template.unwrap_or_default(),
            self.budget.as_deref(),
        )?;
        if matches!(op, Op::FromReturn | Op::PeekReturn) {
            let value = saved.last().copied().ok_or_else(|| {
                Diagnostic::new(span.clone(), "return stack underflow in this frame")
            })?;
            if op == Op::PeekReturn {
                check_copy(value, "copy", span)?;
            } else {
                saved.pop();
            }
            args.push(value);
        }
        let prefix_len = stack.len();
        // Multi-value words check only their actual copies and drops.
        if !matches!(op, Op::Stack(_)) {
            loans.check_use(op, &args, span)?;
        }
        if let Op::Call(id) = op
            && let Some(Word {
                origin: Origin::Generic(def),
                ..
            }) = self.earlier.get(id)
        {
            let budget = self.budget.as_deref_mut().ok_or_else(|| {
                Diagnostic::new(
                    span.clone(),
                    "generic calls are not allowed at compile time",
                )
            })?;
            op = Op::Call(budget.specialize(def, &args, span, self.names, self.earlier)?);
        }
        if let Op::Call(id) = op
            && self
                .earlier
                .get(id)
                .is_some_and(|w| matches!(w.origin, Origin::Compiler(_)))
        {
            if self.prompt {
                return Err(Diagnostic::new(
                    span.clone(),
                    "compiler word requires a definition",
                ));
            }
            let recipe = &self.earlier[id].instructions;
            let budget = self.budget.as_deref_mut().ok_or_else(|| {
                Diagnostic::new(span.clone(), "compiler word requires a definition")
            })?;
            budget.charge_instructions(recipe.len(), span)?;
            // The boundary consumes the declared arguments. Recheck each
            // pre-resolved operation on those slots to allocate fresh IDs.
            stack.extend(args);
            for part in recipe {
                self.apply(part.op, span, state)?;
            }
            return Ok(());
        }
        if op == Op::Dup {
            check_copy(args[0], "dup", span)?;
        }
        let mut fresh = |ty| {
            let id = self.next_id;
            self.next_id += 1;
            Value { id, ty }
        };
        let outputs = match op {
            Op::If { .. }
            | Op::Else { .. }
            | Op::Then
            | Op::Begin { .. }
            | Op::LoopTest { .. }
            | Op::Repeat { .. } => unreachable!("handled as a block"),
            Op::ContractStart | Op::ReadSlot { .. } | Op::ContractCheck { .. } => {
                unreachable!("private contract check")
            }
            Op::Pack => unreachable!("record constructor"),
            Op::NewSequence => unreachable!("sequence constructor"),
            Op::SequenceLen => vec![fresh(Type::I32)],
            Op::Sequence {
                constructor,
                method,
            } => {
                let Origin::Sequence(item) = self.earlier[constructor].origin else {
                    unreachable!()
                };
                method.output(item).into_iter().map(fresh).collect()
            }
            Op::Variant { owner, .. } => vec![fresh(owner.ty(self.earlier))],
            Op::VariantTag { .. } => vec![args[0], fresh(Type::I32)],
            Op::VariantPayload { owner, tag } => owner
                .payload(self.earlier, tag)
                .into_iter()
                .map(fresh)
                .collect(),
            Op::Field { record, field } => {
                let fields = &self.earlier[record].inputs;
                if let Some(i) = field {
                    vec![fresh(fields[i].ty)]
                } else {
                    fields.iter().map(|v| fresh(v.ty)).collect()
                }
            }
            Op::Stack(rule) => rule.apply(&args, loans, span, &mut fresh)?,
            Op::Divide {
                result: Division::Both,
                ..
            } => vec![fresh(Type::I32), fresh(Type::I32)],
            Op::Splice(id) => self.template.unwrap()[id]
                .code
                .as_ref()
                .unwrap()
                .output
                .as_ref()
                .map(|ty| fresh(ty.value))
                .into_iter()
                .collect(),
            Op::Parameter(_)
            | Op::Integer(_)
            | Op::Depth
            | Op::Add
            | Op::Multiply
            | Op::Unary(_)
            | Op::Binary(_)
            | Op::Within
            | Op::Divide { .. } => vec![fresh(Type::I32)],
            Op::Ui(Control::Get(element)) => vec![fresh(Type::Element(element))],
            Op::Ui(_) => vec![],
            Op::Binding(binding) => binding.output.map(&mut fresh).into_iter().collect(),
            Op::Text(_) => vec![fresh(Type::Str)],
            Op::MakeString | Op::Append | Op::Utf8Prefix => vec![fresh(Type::String)],
            Op::Dup | Op::Clone => vec![args[0], fresh(args[0].ty)],
            Op::ToReturn => {
                if saved.len() == 1024 {
                    return Err(Diagnostic::new(
                        span.clone(),
                        "return stack exceeds 1024 values",
                    ));
                }
                saved.push(args[0]);
                vec![]
            }
            Op::FromReturn => vec![args[0]],
            Op::PeekReturn => vec![fresh(args[0].ty)],
            Op::Swap => vec![args[1], args[0]],
            Op::Borrow => vec![args[0], fresh(Type::Shared(args[0].ty.resource().unwrap()))],
            Op::BorrowMut => vec![
                args[0],
                fresh(Type::Exclusive(args[0].ty.resource().unwrap())),
            ],
            Op::Cell(_) | Op::BufferCell(_) => unreachable!("generated cell declaration"),
            Op::Utf8Bytes | Op::Buffer | Op::TakeBuffer => vec![fresh(Type::Buffer)],
            Op::WriteByte | Op::CopyBytes => vec![],
            Op::Utf8Byte | Op::BufferLen | Op::ReadByte | Op::ByteSpan | Op::Fetch | Op::Len => {
                vec![fresh(Type::I32)]
            }
            Op::Store | Op::PutBuffer => vec![],
            Op::Drop | Op::Push | Op::Cr | Op::Emit | Op::Print => vec![],
            Op::Channel => {
                let t = args[0].ty.message().unwrap();
                vec![fresh(Type::Receiver(t)), fresh(Type::Sender(t))]
            }
            Op::Send => vec![fresh(Type::Sending(args[1].ty.message().unwrap()))],
            Op::Recv => {
                let Type::Receiver(t) = args[0].ty else {
                    unreachable!()
                };
                vec![args[0], fresh(t.ty())]
            }
            Op::Close => vec![],
            Op::Spawn => {
                let Type::Xt(effect) = args[1].ty else {
                    unreachable!()
                };
                let result = self.earlier[effect].output.unwrap().ty.transfer().unwrap();
                vec![fresh(Type::Task(result))]
            }
            Op::Join => {
                vec![fresh(match args[0].ty {
                    Type::Task(t) => t.ty(),
                    Type::Sending(t) => Type::Sender(t),
                    _ => unreachable!(),
                })]
            }
            Op::Quote(target) => {
                let effect = self
                    .earlier
                    .iter()
                    .position(|w| w.quotable() && w.same_effect(&self.earlier[target]))
                    .unwrap();
                vec![fresh(Type::Xt(effect))]
            }
            Op::Execute => {
                let Type::Xt(effect) = args.last().unwrap().ty else {
                    unreachable!()
                };
                self.earlier[effect]
                    .output
                    .map(|v| fresh(v.ty))
                    .into_iter()
                    .collect()
            }
            Op::Call(index) => callee(index, self.earlier, self.budget.as_deref())
                .output
                .map(|v| fresh(v.ty))
                .into_iter()
                .collect(),
        };
        loans.update(op, &args, &outputs, span);
        stack.extend_from_slice(&outputs);
        self.instructions.push(Instruction {
            op,
            prefix_len,
            inputs: args,
            outputs,
            span: span.clone(),
        });
        Ok(())
    }
}

fn resolve<'a>(
    token: &Spanned<Token<'a>>,
    names: &Names,
    earlier: &[Word<'_>],
    top: Option<Type>,
    bindings: &[Option<Type>; 3],
) -> Result<Op<'a>, Diagnostic> {
    let error = |reason: &str| Diagnostic::new(token.span.clone(), reason);
    let name = match token.value {
        Token::Integer(n) => return Ok(Op::Integer(n)),
        Token::Text(text) => return Ok(Op::Text(text)),
        Token::Quote(name) => {
            let Some(id) = names.get(name, &token.span)? else {
                return Err(error("unknown target, quote an earlier user word"));
            };
            if id == earlier.len() {
                return Err(error("recursive quotation is not supported"));
            }
            let word = earlier
                .get(id)
                .ok_or_else(|| error("forward quotation, define this word first"))?;
            if !word.quotable() {
                return Err(error("quote an earlier user word"));
            }
            return Ok(Op::Quote(id));
        }
        Token::Match { .. } => unreachable!("handled as a block"),
        Token::Fragment(_) => return Err(error("quotation requires a code capture")),
        Token::Word(name) => name,
        Token::Loop(_) | Token::If(_) => unreachable!("handled as a block"),
    };
    if let Some(op) = builtin(name) {
        if op == Op::Store && top == Some(Type::BufferCell) {
            return Ok(Op::PutBuffer);
        }
        if op == Op::Len
            && matches!(
                top,
                Some(Type::Shared(Resource::Sequence(_)) | Type::Exclusive(Resource::Sequence(_)))
            )
        {
            return Ok(Op::SequenceLen);
        }
        if op == Op::Len
            && matches!(
                top,
                Some(Type::Shared(Resource::Buffer) | Type::Exclusive(Resource::Buffer))
            )
        {
            return Ok(Op::BufferLen);
        }
        // Only an integer selects the numeric overload. The image path still
        // requires an exclusive reference and consumes exactly that loan.
        if let Op::Binding(binding) = op
            && binding.op == Operation::Image(ImageOp::Invert)
            && top == Some(Type::I32)
        {
            return Ok(Op::Unary(Unary::Invert));
        }
        return Ok(op);
    }
    // In ?Module::Type.None the question mark qualifies the type, not the module.
    let qualified_option = name.starts_with('?') && name.contains("::") && name.contains('.');
    let word = if qualified_option {
        None
    } else {
        names.get(name, &token.span)?
    };
    match word {
        None if name.eq_ignore_ascii_case("some") => {
            let payload = top.unwrap_or(Type::Parameter(0));
            let ty = crate::syntax::OptionType::wrap(payload)
                .ok_or_else(|| error("unsupported option payload or layout exceeds 64 values"))?;
            Ok(Op::Variant {
                owner: VariantOwner::Optional(ty),
                tag: 1,
            })
        }
        None => records::projection(name, names, earlier, &token.span, bindings)?
            .ok_or_else(|| error("unknown word")),
        Some(index) if index == earlier.len() => Err(error("recursive calls are not supported")),
        Some(index) if index > earlier.len() => {
            Err(error("forward call, define this word before using it"))
        }
        Some(index) if matches!(earlier[index].origin, Origin::Enum(_)) => {
            Err(error("use a qualified enum variant constructor"))
        }
        Some(index) => Ok(Op::Call(index)),
    }
}

#[cfg(test)]
mod tests;
