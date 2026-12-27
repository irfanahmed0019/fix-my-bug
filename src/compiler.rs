use std::fmt::Write;
type CompileResult<T = ()> = Result<T, String>;
use crate::diagnostics::{Lines, Warning};

struct Variable<'a>
{
    name: &'a str,
    declaration: usize,
    read: bool,
    writes: usize,
    binding: Binding,
    allocation: Option<usize>,
    heap: bool,
    released: bool,
}

struct Compiler<'a>
{
    tokens: &'a [&'a str],
    current: usize,
    variables: Vec<Variable<'a>>,
    warnings: Vec<Warning>,
    file: &'a str,
    source: &'a str,
    lines: Lines,
    safe: bool,
    limit: u32,
    traps: String,
    owners: Vec<usize>,
    loops: Vec<(usize, usize, usize)>,
    stack_bytes: usize,
    code: String,
    data: String,
    id: usize,
}
// Writing into a String cannot fail.
macro_rules! emit
{
    ($compiler:ident, $($args:tt)*) =>
    {
        writeln!($compiler.code, $($args)*).unwrap()
    };
}
impl<'a> Compiler<'a>
{
    fn leave_scope(&mut self, base: usize)
    {
        self.cleanup(base);
        for variable in self.variables.drain(base..)
        {
            if !variable.read && !variable.name.starts_with('_')
            {
                let name = variable.name;
                if matches!(variable.binding, Binding::Loan { .. } | Binding::Pending)
                {
                    if variable.writes == 0
                    {
                        self.warnings.push(Warning
                        {
                            index: variable.declaration,
                            code: "W011",
                            message: format!("Unused view '{name}'."),
                            help: "Remove the view if you do not need it.".into(),
                        });
                    }
                    continue;
                }
                if variable.heap
                {
                    self.warnings.push(Warning
                    {
                        index: variable.declaration,
                        code: "W010",
                        message: format!("No value is read from buffer '{name}'."),
                        help: "Read an element or remove the allocation if it is unnecessary."
                            .into(),
                    });
                    continue;
                }
                self.warnings.push(Warning
                {
                    index: variable.declaration,
                    code: "W001",
                    message: format!("Unused variable '{name}'"),
                    help: format!("If you meant to leave it unused, rename it to '_{name}'."),
                });
            }
        }
    }

    // Embed a diagnostic in the executable. Linux write(2) works even
    // when a partial expression has left values on the stack.
    fn panic_label(&mut self, index: usize, reason: &str, help: &str) -> usize
    {
        let id = self.label();
        let excerpt = self
            .lines
            .location(self.file, self.source, self.tokens[index]);
        let message = format!("FMB panic: {reason} ({excerpt})\n  help: {help}\n");
        write!(self.data, ".msg{id}: .byte ").unwrap();
        for byte in message.bytes()
        {
            write!(self.data, "{byte},").unwrap();
        }
        self.data.push_str("0\n");
        writeln!(self.traps,".fail{id}:\nmov eax,1\nmov edi,2\nlea rsi,[rip+.msg{id}]\nmov edx,{}\nsyscall\nmov eax,101\njmp .done",message.len()).unwrap();
        id
    }

    fn peek(&self) -> &'a str
    {
        self.tokens[self.current]
    }

    fn consume(&mut self, t: &str) -> bool
    {
        if self.peek() == t
        {
            self.current += 1;
            true
        }
        else
        {
            false
        }
    }

    fn expect(&mut self, t: &str) -> CompileResult
    {
        if self.consume(t)
        {
            Ok(())
        }
        else if t == ";"
        {
            Err("Missing ';'. C statements expect a terminator. Add ';' after the previous expression.".into())
        }
        else
        {
            Err(format!(
                "Expected '{t}' here. Check the surrounding syntax and matching brackets."
            ))
        }
    }

    fn label(&mut self) -> usize
    {
        self.id += 1;
        self.id
    }

    fn variable_offset(&self) -> CompileResult<usize>
    {
        let n = self.peek();
        self.variables
            .iter()
            .rposition(|x| x.name == n)
            .map(|x| 4 * (x + 1))
            .ok_or_else(||
            {
                let mut matches = self.variables.iter().filter(|v| similar(n, v.name));
                if let Some(found) = matches.next()
                {
                    // Avoid choosing between equally plausible variable names.
                    if matches.all(|v| v.name == found.name)
                    {
                        let preview =
                            crate::diagnostics::corrected_line(self.source, n, found.name);
                        return format!(
                            "Unknown name '{n}'. Did you mean '{}'?\n              {preview}",
                            found.name
                        );
                    }
                }
                format!("Unknown name '{n}'. Check the spelling or declare '{n}' before using it.")
            })
    }
    // Precedence climbing. Each expression leaves its result in eax.

    fn expression(&mut self, min: u8, depth: usize) -> CompileResult
    {
        if depth > 128
        {
            return Err("Expression too deep. Split it into smaller statements.".into());
        }
        let t = self.peek();
        if self.consume("(")
        {
            self.expression(1, depth + 1)?;
            self.expect(")")?
        }
        else if self.consume("-") || self.consume("+") || self.consume("!")
        {
            self.expression(7, depth + 1)?;
            match t
            {
                "-" => emit!(self, "neg eax"),
                "!" => emit!(self, "test eax,eax\nsete al\nmovzx eax,al"),
                _ => (),
            }
        }
        else if t.starts_with(|c: char| c.is_ascii_digit())
        {
            let value = t
                .parse::<i32>()
                .map_err(|_| "Use a decimal integer up to 2147483647.")?;
            if t.len() > 1 && t.starts_with('0')
            {
                return Err("Remove leading zeros. Octal literals are unsupported.".into());
            }
            emit!(self, "mov eax,{value}");
            self.current += 1
        }
        else if t == "*" || name(t)
        {
            let single = self.consume("*");
            let offset = self.variable_offset()?;
            let i = offset / 4 - 1;
            self.check_access(i, false)?;
            if single || self.variables[i].heap
            {
                self.variables[i].read = true;
                self.element(i, depth, single)?;
                emit!(self, "mov eax,[rdx]");
            }
            else
            {
                self.variables[offset / 4 - 1].read = true;
                emit!(self, "mov eax,[rbp-{offset}]");
                self.current += 1
            }
        }
        else
        {
            return Err(
                "Missing expression. Supply an integer, variable or parenthesized expression."
                    .into(),
            );
        }
        loop
        {
            let op = self.peek();
            let precedence = match op
            {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => break,
            };
            if precedence < min
            {
                break;
            }
            let operator_index = self.current;
            self.current += 1;
            if precedence <= 2
            {
                let id = self.label();
                let branch = if op == "&&" { "jz" } else { "jnz" };
                emit!(self, "test eax,eax\n{branch} .L{id}");
                self.expression(precedence + 1, depth + 1)?;
                emit!(self, ".L{id}:\ntest eax,eax\nsetne al\nmovzx eax,al");
                continue;
            }
            // A literal on the right can go straight into the instruction
            // unless a tighter operator still needs to consume it.
            let literal = self.peek();
            let tighter = precedence == 5
                && matches!(self.tokens.get(self.current + 1), Some(&("*" | "/" | "%")));
            if precedence >= 5 && !tighter && (literal == "0" || !literal.starts_with('0'))
            {
                if let Ok(value) = literal.parse::<i32>()
                {
                    // Positive, nonzero constants cannot trigger either idiv trap.
                    if matches!(op, "/" | "%") && value > 0
                    {
                        emit!(self, "mov ecx,{value}\ncdq\nidiv ecx");
                        if op == "%"
                        {
                            emit!(self, "mov eax,edx");
                        }
                        self.current += 1;
                        continue;
                    }
                    let instruction = match op
                    {
                        "+" => "add",
                        "-" => "sub",
                        "*" => "imul",
                        _ => "",
                    };
                    if !instruction.is_empty()
                    {
                        emit!(self, "{instruction} eax,{value}");
                        self.current += 1;
                        continue;
                    }
                }
            }
            emit!(self, "push rax");
            self.expression(precedence + 1, depth + 1)?;
            emit!(self, "mov ecx,eax\npop rax");
            match op
            {
                "+" => emit!(self, "add eax,ecx"),
                "-" => emit!(self, "sub eax,ecx"),
                "*" => emit!(self, "imul eax,ecx"),
                "/" | "%" =>
                {
                    let zero = self.panic_label(
                        operator_index,
                        "Division or remainder by zero",
                        "Check that the divisor is nonzero before using / or %.",
                    );
                    let overflow = self.panic_label(
                        operator_index,
                        "Integer division overflow",
                        "The result of INT_MIN / -1 cannot fit in a signed int.",
                    );
                    emit!(self,"test ecx,ecx\njz .fail{zero}\ncmp ecx,-1\njne .safe{zero}\ncmp eax,0x80000000\nje .fail{overflow}\n.safe{zero}:");
                    emit!(self, "cdq\nidiv ecx");
                    if op == "%"
                    {
                        emit!(self, "mov eax,edx")
                    }
                }
                _ =>
                {
                    let cc = match op
                    {
                        "==" => "e",
                        "!=" => "ne",
                        "<" => "l",
                        ">" => "g",
                        "<=" => "le",
                        _ => "ge",
                    };
                    emit!(self, "cmp eax,ecx\nset{cc} al\nmovzx eax,al")
                }
            }
        }
        Ok(())
    }

    fn print(&mut self) -> CompileResult
    {
        self.expect("(")?;
        let t = self.peek();
        if !t.starts_with('"')
        {
            return Err("printf needs a double-quoted format string.".into());
        }
        let mut bytes = Vec::new();
        let mut count = 0;
        let mut it = t[1..t.len() - 1].bytes();
        while let Some(c) = it.next()
        {
            match c
            {
                92 => bytes.push(match it.next()
                {
                    Some(b'n') => 10,
                    Some(b't') => 9,
                    Some(34) => 34,
                    Some(92) => 92,
                    _ =>
                    {
                        return Err(
                            "Unsupported string escape. Use newline, tab, quote or backslash."
                                .into(),
                        )
                    }
                }),
                37 =>
                {
                    bytes.push(37);
                    match it.next()
                    {
                        Some(b'd') =>
                        {
                            count += 1;
                            bytes.push(100)
                        }
                        Some(37) => bytes.push(37),
                        _ => return Err("Use %d for integers or %% for a literal percent.".into()),
                    }
                }
                0 => return Err("Remove the NUL byte.".into()),
                _ => bytes.push(c),
            }
        }
        if count > 5
        {
            return Err("Split printf into calls with at most five numbers.".into());
        }
        self.current += 1;
        for _ in 0..count
        {
            self.expect(",")?;
            self.expression(1, 0)?;
            emit!(self, "push rax")
        }
        self.expect(")")?;
        for reg in ["rsi", "rdx", "rcx", "r8", "r9"][..count].iter().rev()
        {
            emit!(self, "pop {reg}")
        }
        let id = self.label();
        write!(self.data, ".S{id}: .byte ").unwrap();
        for b in bytes
        {
            write!(self.data, "{b},").unwrap()
        }
        self.data.push_str("0\n");
        emit!(self, "lea rdi,[rip+.S{id}]\nxor eax,eax\ncall printf@PLT");
        Ok(())
    }

    fn update(&mut self) -> CompileResult
    {
        let single = self.consume("*");
        let offset = self.variable_offset()?;
        let i = offset / 4 - 1;
        self.check_access(i, true)?;
        if single || self.variables[i].heap
        {
            self.element(i, 0, single)?;
            self.variables[i].writes += 1;
            if let Binding::Loan { root, .. } = self.variables[i].binding
            {
                self.variables[root].writes += 1;
            }
            self.expect("=")?;
            emit!(self, "push rdx");
            self.expression(1, 0)?;
            emit!(self, "pop rdx\nmov [rdx],eax");
            return Ok(());
        }
        self.current += 1;
        self.variables[offset / 4 - 1].writes += 1;
        if self.consume("++")
        {
            emit!(self, "inc DWORD PTR [rbp-{offset}]")
        }
        else if self.consume("--")
        {
            emit!(self, "dec DWORD PTR [rbp-{offset}]")
        }
        else
        {
            self.expect("=")?;
            self.expression(1, 0)?;
            emit!(self, "mov [rbp-{offset}],eax")
        }
        Ok(())
    }

    fn declare(&mut self, base: usize) -> CompileResult
    {
        let n = self.peek();
        if !name(n)
        {
            return Err("Choose a variable name starting with a letter or underscore.".into());
        }
        if self.variables[base..].iter().any(|v| v.name == n)
        {
            return Err(format!(
                "'{n}' already exists in this block. Remove the second int or rename it."
            ));
        }
        self.current += 1;
        self.variables.push(Variable
        {
            name: n,
            declaration: self.current - 1,
            read: false,
            writes: 0,
            binding: Binding::Local,
            allocation: None,
            heap: false,
            released: false,
        });
        let offset = self.variables.len() * 4;
        self.stack_bytes = self.stack_bytes.max(offset);
        emit!(self, "mov DWORD PTR [rbp-{offset}],0");
        if self.consume("=")
        {
            self.expression(1, 0)?;
            emit!(self, "mov [rbp-{offset}],eax")
        }
        Ok(())
    }

    fn block(&mut self, depth: usize) -> CompileResult
    {
        self.expect("{")?;
        let base = self.variables.len();
        while !self.consume("}")
        {
            if self.peek().is_empty()
            {
                return Err("Unclosed block. Add a closing '}'.".into());
            }
            let pending = if self.safe && self.tokens.get(self.current + 1) == Some(&"=")
            {
                self.variables
                    .iter()
                    .rposition(|v| v.name == self.peek())
                    .filter(|&i| matches!(self.variables[i].binding, Binding::Pending))
            }
            else
            {
                None
            };
            if pending.is_some()
            {
                self.bind_pointer(base, true, pending)?;
                self.expect(";")?;
            }
            else if self.safe && self.consume("const")
            {
                self.expect("int")?;
                self.expect("*")?;
                self.bind_pointer(base, true, None)?;
                self.expect(";")?;
            }
            else if self.consume("free")
            {
                self.explicit_free(base)?;
            }
            else if self.consume("int")
            {
                if self.consume("*")
                {
                    if self.safe
                        && !matches!(
                            self.tokens.get(self.current + 2),
                            Some(&("calloc" | "malloc"))
                        )
                    {
                        self.bind_pointer(base, false, None)?;
                    }
                    else
                    {
                        self.allocate(base)?;
                    }
                }
                else
                {
                    self.declare(base)?;
                }
                self.expect(";")?
            }
            else
            {
                self.statement(depth + 1)?
            }
        }
        self.leave_scope(base);
        Ok(())
    }

    fn statement(&mut self, depth: usize) -> CompileResult
    {
        if depth > 128
        {
            return Err("Too many nested statements. Simplify the blocks.".into());
        }
        let t = self.peek();
        if t == "{"
        {
            return self.block(depth);
        }
        if self.consume(";")
        {
            return Ok(());
        }
        if self.consume("if") || self.consume("while") || self.consume("for")
        {
            let base = self.variables.len();
            let keyword = self.current - 1;
            let start = self.label();
            let end = self.label();
            self.expect("(")?;
            if t == "for"
            {
                if self.consume("int")
                {
                    self.declare(base)?
                }
                else if self.peek() != ";"
                {
                    self.update()?
                }
                self.expect(";")?
            }
            let counter = self.label();
            let next = self.label();
            let guarded = t != "if" && self.limit != 0;
            if guarded
            {
                writeln!(
                    self.data,
                    ".section .bss\n.balign 4\n.count{counter}: .zero 4\n.section .rodata"
                )
                .unwrap();
                emit!(self, "mov DWORD PTR [rip+.count{counter}],{}", self.limit);
            }
            let condition = self.current;
            emit!(self, ".L{start}:");
            if t == "for" && self.peek() == ";"
            {
                emit!(self, "mov eax,1")
            }
            else
            {
                self.expression(1, 0)?
            }
            emit!(self, "test eax,eax\njz .L{end}");
            if self.peek() == "="
            {
                return Err("Assignment in a condition. Use == to compare values, or move the assignment before the condition.".into());
            }
            let condition_end = self.current;
            let watched = if t != "if"
            {
                self.variables
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| self.tokens[condition..condition_end].contains(&v.name))
                    .map(|(i, v)| (i, v.writes))
                    .collect::<Vec<_>>()
            }
            else
            {
                Vec::new()
            };
            if guarded
            {
                let fail = self.panic_label(
                    keyword,
                    &format!("Loop exceeded {} iterations", self.limit),
                    "Check the loop or raise --loop-limit.",
                );
                emit!(self,"cmp DWORD PTR [rip+.count{counter}],0\nje .fail{fail}\ndec DWORD PTR [rip+.count{counter}]");
            }
            let mut step = String::new();
            if t == "for"
            {
                self.expect(";")?;
                let mark = self.code.len();
                if self.peek() != ")"
                {
                    self.update()?
                }
                step = self.code.split_off(mark)
            }
            self.expect(")")?;
            let body = self.current;
            if t != "if"
            {
                self.loops.push((next, end, self.variables.len()));
            }
            self.statement(depth + 1)?;
            if t != "if"
            {
                self.loops.pop();
                let exits = self.tokens[body..self.current]
                    .iter()
                    .any(|x| matches!(*x, "break" | "return"));
                let test = &self.tokens[condition..condition_end];
                let always = test.is_empty()
                    || (test.len() == 1 && test[0].parse::<i32>().is_ok_and(|n| n != 0));
                let unchanged = !watched.is_empty()
                    && watched
                        .iter()
                        .all(|&(i, writes)| self.variables[i].writes == writes);
                if !exits && (always || unchanged)
                {
                    let help = if always
                    {
                        "Add a stopping condition or use break.".to_owned()
                    }
                    else
                    {
                        format!(
                            "Update '{}' inside the loop or add a break.",
                            self.variables[watched[0].0].name
                        )
                    };
                    self.warnings.push(Warning
                    {
                        index: keyword,
                        code: "W002",
                        message: "This loop may run forever".into(),
                        help,
                    });
                }
                emit!(self, ".L{next}:");
                self.code.push_str(&step);
                emit!(self, "jmp .L{start}")
            }
            else if self.consume("else")
            {
                let done = self.label();
                emit!(self, "jmp .L{done}\n.L{end}:");
                self.statement(depth + 1)?;
                emit!(self, ".L{done}:");
                return Ok(());
            }
            emit!(self, ".L{end}:");
            self.leave_scope(base);
            return Ok(());
        }
        if t == "break" || t == "continue"
        {
            let Some(&(next, end, loop_base)) = self.loops.last() else
            {
                return Err(format!("'{t}' outside a loop. Use it inside while or for."));
            };
            self.current += 1;
            self.cleanup(loop_base);
            let target = if t == "break" { end } else { next };
            emit!(self, "jmp .L{target}");
            return self.expect(";");
        }
        if self.consume("return")
        {
            self.expression(1, 0)?;
            emit!(self, "jmp .done")
        }
        else if self.consume("printf")
        {
            self.print()?
        } else if name(t) && self.tokens.get(self.current + 1) == Some(&"(") && similar(t, "printf")
        {
            let preview = crate::diagnostics::corrected_line(self.source, t, "printf");
            return Err(format!(
                "Unknown function '{t}'. Did you mean 'printf'?\n              {preview}"
            ));
        }
        else if t == "*" || name(t)
        {
            self.update()?
        }
        else
        {
            return Err(
                "Expected a statement. Try an assignment, printf, if, loop or return.".into(),
            );
        }
        self.expect(";")
    }

    fn program(&mut self) -> CompileResult<String>
    {
        self.expect("int")?;
        self.expect("main")?;
        self.expect("(")?;
        self.consume("void");
        self.expect(")")?;
        self.block(0)?;
        if self.peek() != ""
        {
            return Err("Only one int main function is supported. Remove trailing code.".into());
        }
        let mut cleanup = String::new();
        if !self.owners.is_empty()
        {
            let body = std::mem::take(&mut self.code);
            emit!(self, "mov rsp,rbp\nsub rsp,16\nmov [rsp],eax");
            for i in (0..self.owners.len()).rev()
            {
                self.release_slot(self.owners[i]);
            }
            emit!(self, "mov eax,[rsp]");
            cleanup = std::mem::replace(&mut self.code, body);
        }
        Ok(format!(
            ".intel_syntax noprefix
.text
.globl main
main:
push rbp
mov rbp,rsp
sub rsp,{}
{}xor eax,eax
.done:
{cleanup}leave
ret
{}
.section .rodata
{}.section .note.GNU-stack,\"\",@progbits
",
            (self.stack_bytes + 15) & !15,
            self.code,
            self.traps,
            self.data
        ))
    }
}
fn name(t: &str) -> bool
{
    t.starts_with(|c:char|c.is_ascii_alphabetic()||c=='_')&&!"auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static struct switch typedef union unsigned void volatile while printf".split_whitespace().any(|k|k==t)
}
// Recognize one missing, extra, substituted or swapped ASCII letter.
pub(crate) fn similar(a: &str, b: &str) -> bool
{
    if a.len().abs_diff(b.len()) > 1 || a.len().max(b.len()) < 2
    {
        return false;
    }
    let common = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[common..], &b[common..]);
    if a.len() != b.len()
    {
        return a.get(1..) == Some(b) || b.get(1..) == Some(a);
    }
    a.get(1..) == b.get(1..)
        || (a.len() >= 2
            && a[2..] == b[2..]
            && a.as_bytes()[0] == b.as_bytes()[1]
            && a.as_bytes()[1] == b.as_bytes()[0])
}

pub fn compile(
    tokens: &[&str],
    file: &str,
    source: &str,
    safe: bool,
    limit: u32,
) -> Result<(String, Vec<Warning>), (usize, String)>
{
    let mut c = Compiler
    {
        tokens,
        current: 0,
        variables: vec![],
        warnings: vec![],
        traps: String::new(),
        owners: vec![],
        loops: vec![],
        file,
        source,
        lines: Lines::default(),
        safe,
        limit,
        stack_bytes: 0,
        code: String::new(),
        data: String::new(),
        id: 0,
    };
    let assembly = c.program().map_err(|e| (c.current, e))?;
    c.warnings.sort_by_key(|warning| warning.index);
    Ok((assembly, c.warnings))
}

include!("memory.rs");
include!("safety.rs");
