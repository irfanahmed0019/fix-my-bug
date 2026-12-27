fn bold(text: &str, color: u8) -> String
{
    use std::io::IsTerminal;
    if std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none()
    {
        format!("\x1b[1;{color}m{text}\x1b[0m")
    }
    else
    {
        text.to_owned()
    }
}

pub fn show_error(module: &str, message: &str, explanation: &str, suggestion: &str)
{
    eprintln!("\n  {}\n", bold("========== FMB ERROR ==========", 31));
    eprintln!("  {}      : {module}", bold("Module", 39));
    eprintln!("  {}     : {}\n", bold("Message", 39), bold(message, 31));
    eprintln!("  {} : {explanation}\n", bold("Explanation", 39));
    eprintln!(
        "  {}  : {}\n",
        bold("Suggestion", 32),
        bold(
            &suggestion.replace("\n              ", "\n\n                "),
            32
        )
    );
    eprintln!("  {}\n", bold("===============================", 31));
}

pub fn source_error(module: &str, file: &str, source: &str, position: usize, detail: &str)
{
    let before = &source[..position];
    let row = before.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let prefix = before.rsplit('\n').next().unwrap_or("");
    let column = prefix.chars().count() + 1;
    let line = source.split('\n').nth(row - 1).unwrap_or("");
    let padding: String = prefix
        .chars()
        .map(|ch| if ch == '\t' { '\t' } else { ' ' })
        .collect();

    let (message, hint) = detail.split_once(". ").unwrap_or((
        detail,
        "Check the highlighted code and the supported syntax in README.md.",
    ));
    let safety = match message.get(..4)
    {
        Some("O001") => Some(("Ownership", "The old name no longer owns the allocation.")),
        Some("O002") => Some((
            "Ownership",
            "FMB only moves ownership between declarations in the same block.",
        )),
        Some("O003") => Some((
            "Ownership",
            "A plain integer holds a value, not an address.",
        )),
        Some("B001") => Some(("Borrowing", "A shared view allows reads only.")),
        Some("B002") => Some((
            "Borrowing",
            "Shared views prevent writes. An exclusive view also prevents direct reads.",
        )),
        Some("B003") => Some(("Borrowing", "FMB only borrows directly from an owner.")),
        Some("B004") => Some((
            "Borrowing",
            "Taking the address of a pointer adds another level of indirection.",
        )),
        Some("B005") => Some(("Borrowing", "A view can access data but cannot release it.")),
        Some("L001") => Some((
            "Lifetime",
            "A reference must stay inside the lifetime of its target.",
        )),
        Some("L002") => Some(("Lifetime", "This pointer has no valid address yet.")),
        _ => None,
    };
    let (why, fix) = if let Some((_, reason)) = safety
    {
        (reason, hint)
    }
    else if message.starts_with("M00")
    {
        let reason = match message.get(..4)
        {
            Some("M001") => "Each heap buffer has one owner. A second pointer could outlive it.",
            Some("M002") => "Only an allocated buffer can be released with free().",
            Some("M003") => "The outer block owns this buffer and may still need it.",
            Some("M004") => "The first free() already released this buffer.",
            Some("M006") => "The memory was released earlier. Reading or writing it is unsafe.",
            _ => "An integer holds a number. A buffer holds a sequence of integers.",
        };
        (reason, hint)
    }
    else if message == "Missing ';'"
    {
        (
            "C needs a semicolon to mark the end of this statement.",
            "Add ';' at the caret below.",
        )
    }
    else if message == "Assignment in a condition"
    {
        ("A single = changes a value. FMB only supports assignments as statements or for-loop updates.", hint)
    }
    else if message.starts_with("Unknown function")
    {
        ("FMB recognizes printf for printing output.", hint)
    }
    else if message.starts_with("Unknown name")
    {
        ("No variable with that name is available here.", hint)
    }
    else if message.contains("already exists")
    {
        ("Two variables in the same block cannot share a name.", hint)
    }
    else if message.starts_with("Unclosed")
    {
        ("The lexer or parser reached the end of this section before finding the closing delimiter.",hint)
    }
    else
    {
        (
            "FMB couldn't match this part of the file to its supported C syntax.",
            hint,
        )
    };
    let width = if safety.is_some() || message.starts_with("Unknown ")
    {
        source[position..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .count()
            .max(1)
    }
    else
    {
        1
    };
    let caret = bold(&"^".repeat(width), 31);
    show_error(
        if let Some((section, _)) = safety
        {
            section
        }
        else if message.starts_with("M00")
        {
            "Memory"
        }
        else
        {
            module
        },
        message,
        why,
        fix,
    );
    eprintln!(
        "  --> {file}:{row}:{column}\n      |\n{row:>5} | {line}\n      | {padding}{caret}\n"
    );
}

pub struct Warning
{
    pub index: usize,
    pub code: &'static str,
    pub message: String,
    pub help: String,
}

// Index newlines once instead of rescanning the entire prefix for each warning.
#[derive(Default)]
pub struct Lines(std::cell::OnceCell<Vec<usize>>);

impl Lines
{
    pub fn location(&self, file: &str, source: &str, token: &str) -> String
    {
        let starts = self.0.get_or_init(||
        {
            std::iter::once(0)
                .chain(source.match_indices('\n').map(|(index, _)| index + 1))
                .collect()
        });
        let position = token.as_ptr() as usize - source.as_ptr() as usize;
        let row = starts.partition_point(|&offset| offset <= position);
        let column = source[starts[row - 1]..position].chars().count() + 1;
        format!("{file}:{row}:{column}")
    }
}

pub fn show_warnings(file: &str, source: &str, tokens: &[&str], warnings: &[Warning])
{
    use std::io::IsTerminal;
    let color = std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let label = if color
    {
        "\x1b[1;33mwarning\x1b[0m"
    }
    else
    {
        "warning"
    };
    let lines = Lines::default();
    for (index, warning) in warnings.iter().enumerate()
    {
        if color && index == 0
        {
            eprintln!();
        }
        let excerpt = lines.location(file, source, tokens[warning.index]);
        eprintln!(
            "{label}[{}]: {} ({excerpt})\n  help: {}",
            warning.code,
            warning.message,
            bold(&warning.help, 32)
        );
        if color
        {
            eprintln!();
        }
    }
}

// Only replace the token the parser flagged. The same text may appear
// in a string, another identifier or a comment on the same line.
pub fn corrected_line(source: &str, token: &str, replacement: &str) -> String
{
    let start = token.as_ptr() as usize - source.as_ptr() as usize;
    let end = start + token.len();
    let left = source[..start].rsplit('\n').next().unwrap_or("");
    let right = source[end..].split('\n').next().unwrap_or("");
    format!("{left}{replacement}{right}").trim().to_owned()
}
