use crate::Val;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::str::Chars;

pub type ID = String;

#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub enum TextEffect {
    /// No effects.
    #[default]
    None,
    /// {wvy} text in tags waves up and down.
    Wavy,
    /// {shk} text in tags shakes constantly.
    Shaky,
    /// {rbw} text in tags is rainbow colored.
    Rainbow,
    /// {clr} use a palette color for dialog text.
    Color(u8),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    /// Line break.
    Br,
    /// Page break.
    Pg,
    /// Apply style effect to text.
    Eff(TextEffect),
    /// End the game.
    End,
    /// Print the result of expression.
    Say(Expr),
    /// Say a random phrase from the list.
    Shuffle(Vec<Expr>),
    /// Cycle through phrases on each new interaction.
    ///
    /// The number is the expression hash that can be used to store the cycle state.
    Cycle(Vec<Expr>, u32),
    /// Go through phrases on each new interaction stopping at the last one.
    ///
    /// The number is the expression hash that can be used to store the sequence state.
    Sequence(Vec<Expr>, u32),
    /// Draw tile.
    DrwT(ID),
    /// Draw sprite.
    DrwS(ID),
    /// Draw item.
    DrwI(ID),
    /// Change room's current palette.
    Pal(ID),
    /// Make avatar look like the given sprite.
    Ava(ID),
    /// Move player to the given room.
    Exit(ID, u8, u8),
    /// Evaluate the expression and assign its result to the variable.
    Set(String, Expr),
    /// Unsupported tag.
    Unknown(String, String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    SimpleExpr(SimpleExpr),
    BinOp(BinOp, SimpleExpr, SimpleExpr),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BinOp {
    Mul,
    Div,
    Add,
    Sub,
    Lt,
    Gt,
    Lte,
    Gte,
    Eq,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SimpleExpr {
    Var(String),
    Item(String),
    Val(Val),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    OpenTag(Tag),
    CloseTag(Tag),
    Word(String),
}

pub struct Tokenizer<'a> {
    buffer: Chars<'a>,
    stash: Option<char>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            buffer: text.chars(),
            stash: None,
        }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let mut word = String::new();
        let mut found_letter = false;
        let mut open_tags: u8 = 0;
        loop {
            let ch = if let Some(stash) = self.stash.take() {
                stash
            } else if let Some(ch) = self.buffer.next() {
                ch
            } else {
                break;
            };
            word.push(ch);
            match ch {
                '\n' => {
                    if open_tags != 0 {
                        continue;
                    }
                    if found_letter {
                        self.stash = Some('\n');
                        break;
                    }
                    return Some(Token::OpenTag(Tag::Br));
                }
                '{' => {
                    if open_tags == 0 && found_letter {
                        self.stash = Some('{');
                        word.pop();
                        break;
                    }
                    open_tags += 1;
                }
                '}' => {
                    if open_tags != 0 {
                        open_tags -= 1;
                        if open_tags == 0 {
                            return Some(parse_tag(&word));
                        } else {
                            found_letter = true
                        }
                    }
                }
                '\t' | '\x0C' | '\r' | ' ' => {
                    if open_tags == 0 && found_letter {
                        break;
                    }
                }
                _ => found_letter = true,
            }
        }
        if word.is_empty() {
            return None;
        }
        Some(Token::Word(word))
    }
}

fn parse_tag(word: &str) -> Token {
    let word = word.trim_ascii();
    let word = &word[..word.len() - 1]; // remove "}" from the end.
    let mut word = &word[1..]; // remove "{" from the beginning.
    word = word.trim_ascii();
    let is_closing = word.starts_with('/');
    if is_closing {
        word = &word[1..];
        word = word.trim_ascii();
    }
    let tag = parse_tag_value(word);
    if is_closing {
        Token::CloseTag(tag)
    } else {
        Token::OpenTag(tag)
    }
}

fn parse_tag_value(word: &str) -> Tag {
    let (name, args) = word.split_once(' ').unwrap_or((word, ""));
    let args = args.trim_ascii();
    if args.is_empty() {
        parse_tag_without_args(name)
    } else {
        parse_tag_with_args(name, args)
    }
}

fn parse_tag_with_args(name: &str, args: &str) -> Tag {
    if args.starts_with('=') {
        return parse_assign(name, args);
    }
    match name {
        "clr" => match args {
            "0" => Tag::Eff(TextEffect::Color(1)),
            "1" => Tag::Eff(TextEffect::Color(2)),
            "2" => Tag::Eff(TextEffect::Color(3)),
            _ => Tag::Eff(TextEffect::Color(1)),
        },
        "say" | "print" => Tag::Say(parse_expr(args)),
        "shuffle\n" => Tag::Shuffle(parse_list(args)),
        "cycle\n" => Tag::Cycle(parse_list(args), hash_string(args)),
        "sequence\n" => Tag::Sequence(parse_list(args), hash_string(args)),
        "drwt" | "printTile" => Tag::DrwT(unquote(args).to_string()),
        "drws" | "printSprite" => Tag::DrwS(unquote(args).to_string()),
        "drwi" | "printItem" => Tag::DrwI(unquote(args).to_string()),
        "ava" => Tag::Ava(unquote(args).to_string()),
        "pal" => Tag::Pal(unquote(args).to_string()),
        "exit" => {
            let (room, x, y) = parse_exit_args(args);
            let room = room.to_string();
            Tag::Exit(room, x, y)
        }
        _ => Tag::Unknown(name.to_string(), args.to_string()),
    }
}

fn parse_tag_without_args(name: &str) -> Tag {
    match name {
        "br" => Tag::Br,
        "pg" => Tag::Pg,
        "clr" => Tag::Eff(TextEffect::Color(0)),
        "clr1" => Tag::Eff(TextEffect::Color(1)),
        "clr2" => Tag::Eff(TextEffect::Color(2)),
        "clr3" => Tag::Eff(TextEffect::Color(3)),
        "wvy" => Tag::Eff(TextEffect::Wavy),
        "shk" => Tag::Eff(TextEffect::Shaky),
        "rbw" => Tag::Eff(TextEffect::Rainbow),
        "end" => Tag::End,
        _ => Tag::Unknown(name.to_string(), "".to_string()),
    }
}

fn parse_assign(name: &str, args: &str) -> Tag {
    let args = &args[1..];
    let expr = parse_expr(args);
    Tag::Set(name.to_string(), expr)
}

fn parse_list(raw: &str) -> Vec<Expr> {
    let mut res = Vec::new();
    for line in raw.lines() {
        let line = line.trim_ascii();
        if line.is_empty() {
            continue;
        }
        let Some(line) = line.strip_prefix("- ") else {
            continue;
        };

        // Remove quotes around the string.
        let mut line = line;
        if let Some(sub) = line.strip_prefix('"')
            && let Some(sub) = sub.strip_suffix('"')
        {
            line = sub;
        }

        if let Some(sub) = line.strip_prefix('{')
            && let Some(sub) = sub.strip_suffix('}')
        {
            res.push(parse_expr(sub));
        } else {
            // TODO(@orsinium): Recursively parse sub-tags inside the string.
            let expr = SimpleExpr::Val(Val::S(line.to_string()));
            res.push(Expr::SimpleExpr(expr));
        };
    }
    res
}

fn parse_expr(args: &str) -> Expr {
    let args = args.trim_ascii();
    if let Some(expr) = parse_bin_op(args) {
        expr
    } else {
        Expr::SimpleExpr(parse_simple_expr(args))
    }
}

/// Try parsing the expression as a binary operation.
fn parse_bin_op(args: &str) -> Option<Expr> {
    let (left, op, right) = split_bin_op(args)?;
    let left = parse_simple_expr(left);
    let right = parse_simple_expr(right);
    let op = op.trim_ascii();
    let Some(op) = parse_operator(op) else {
        let val = Val::S(args.to_string());
        return Some(Expr::SimpleExpr(SimpleExpr::Val(val)));
    };
    Some(Expr::BinOp(op, left, right))
}

fn parse_operator(op: &str) -> Option<BinOp> {
    match op {
        "*" => Some(BinOp::Mul),
        "/" => Some(BinOp::Div),
        "+" => Some(BinOp::Add),
        "-" => Some(BinOp::Sub),
        "<" => Some(BinOp::Lt),
        ">" => Some(BinOp::Gt),
        "<=" => Some(BinOp::Lte),
        ">=" => Some(BinOp::Gte),
        "==" => Some(BinOp::Eq),
        _ => None,
    }
}

/// Try splitting the input expression at the first binary operator.
fn split_bin_op(args: &str) -> Option<(&str, &str, &str)> {
    let mut prev_op = false;
    let mut found_term = false;
    for (i, ch) in args.char_indices() {
        let cur_op = is_bin_op(ch);
        if found_term && prev_op {
            let (left, right) = args.split_at(i);
            let op_len = if cur_op { 2 } else { 1 };
            let (left, op) = left.split_at(i - op_len);
            return Some((left, op, right));
        }
        if i != 0 && ch != ' ' {
            found_term = true;
        }
        prev_op = cur_op;
    }
    None
}

/// Check if the given character is a binary operator.
///
/// Keep in mind that some operators require 2 characters,
/// so two consecutive characters should be checked to correctly
/// select the operator.
fn is_bin_op(ch: char) -> bool {
    matches!(ch, '*' | '/' | '+' | '-' | '<' | '>' | '=')
}

fn parse_simple_expr(part: &str) -> SimpleExpr {
    let part = part.trim_ascii();
    if let Some(name) = part.strip_prefix("{item ") {
        let name = name.strip_suffix('}').unwrap_or(name);
        let name = name.trim_ascii();
        let name = unquote(name);
        return SimpleExpr::Item(name.to_string());
    }
    if part == "true" {
        return SimpleExpr::Val(Val::I(1));
    }
    if part == "false" {
        return SimpleExpr::Val(Val::I(0));
    }
    if let Ok(i) = part.parse::<i16>() {
        return SimpleExpr::Val(Val::I(i));
    }
    if let Ok(f) = part.parse::<f32>() {
        return SimpleExpr::Val(Val::F(f));
    }
    if part.starts_with('"') {
        return SimpleExpr::Val(Val::S(unquote(part).to_string()));
    }
    if is_var(part) {
        return SimpleExpr::Var(part.to_string());
    }
    SimpleExpr::Val(Val::S(part.to_string()))
}

/// Check if the given string is a valid variable name.
fn is_var(part: &str) -> bool {
    let mut first = true;
    for ch in part.chars() {
        if !first && ch.is_ascii_digit() {
            return false;
        }
        first = false;
        if ch.is_ascii_alphanumeric() {
            continue;
        }
        if ch == '_' {
            continue;
        }
        return false;
    }
    true
}

/// Parse arguments of the `exit` function.
///
/// Old form: `{exit "id,2,3"}`. New form: `{exit "id",2,3}`.
fn parse_exit_args(args: &str) -> (&str, u8, u8) {
    let args = unquote(args);
    let (room, args) = args.split_once(',').unwrap_or((args, "0,0"));
    let room = unquote(room);
    let (x, y) = args.split_once(',').unwrap_or(("0", "0"));
    let x = x.trim_ascii();
    let y = y.trim_ascii();
    let x: u8 = x.parse().unwrap_or_default();
    let y: u8 = y.parse().unwrap_or_default();
    (room, x, y)
}

/// Remove double quotes around the text.
fn unquote(v: &str) -> &str {
    let n_quotes = v.chars().filter(|ch| *ch == '"').count();
    if n_quotes != 2 {
        return v;
    }
    if v.starts_with('"') && v.ends_with('"') {
        let v = &v[1..];
        &v[..v.len() - 1]
    } else {
        v
    }
}

/// Calculate fast non-cryptographic hash of the given string.
fn hash_string(s: &str) -> u32 {
    hash_bytes(s.as_bytes())
}

/// Calculate fast non-cryptographic hash of the given byte sequence.
///
/// Uses [joaat] algorithm under the hood.
///
/// [joaat]: https://en.wikipedia.org/wiki/Jenkins_hash_function
fn hash_bytes(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0;
    for byte in bytes {
        hash = hash.wrapping_add(u32::from(*byte));
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash = hash.wrapping_add(hash << 15);
    if hash == 0 {
        hash = 1
    }
    hash
}
