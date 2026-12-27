pub fn tokenizer(source: &str) -> Result<Vec<&str>, (usize, String)>
{
    let mut tokens = Vec::new();
    let bytes = source.as_bytes();
    let mut position = 0;
    while position < bytes.len()
    {
        let start = position;
        let rest = &source[position..];
        if rest.starts_with("//") || rest.starts_with('#')
        {
            position += rest.find('\n').unwrap_or(rest.len());
            if rest.starts_with('#')
                && !source[start..position]
                    .split_whitespace()
                    .collect::<String>()
                    .eq("#include<stdlib.h>")
                && source[start..position]
                    .split_whitespace()
                    .collect::<String>()
                    != "#include<stdio.h>"
            {
                return Err((
                    start,
                    "Use stdio.h or stdlib.h. Remove other directives.".into(),
                ));
            }
            continue;
        }
        if rest.starts_with("/*")
        {
            position += 4 + rest[2..]
                .find("*/")
                .ok_or_else(|| (start, "Unclosed comment. Add */.".into()))?;
            continue;
        }
        position += 1;
        match bytes[start]
        {
            c if c.is_ascii_whitespace() => continue,
            c if c.is_ascii_alphanumeric() || c == b'_' =>
            {
                while position < bytes.len()
                    && (bytes[position].is_ascii_alphanumeric() || bytes[position] == b'_')
                {
                    position += 1
                }
            }
            b'"' =>
            {
                while position < bytes.len() && bytes[position] != b'"' && bytes[position] != 10
                {
                    if bytes[position] == 92
                    {
                        position += 1
                    }
                    position += 1
                }
                if bytes.get(position) != Some(&34)
                {
                    return Err((
                        start,
                        "Unclosed string. Add the closing double quote.".into(),
                    ));
                }
                position += 1
            }
            _ if matches!(
                rest.get(..2),
                Some("==" | "!=" | "<=" | ">=" | "++" | "--" | "&&" | "||")
            ) =>
            {
                position += 1
            }
            c if b"(){}[];,&=+-*/%<>!".contains(&c) => (),
            _ =>
            {
                return Err((
                    start,
                    "Unsupported character. Use integer expressions and ASCII names.".into(),
                ))
            }
        }
        tokens.push(&source[start..position])
    }
    tokens.push(&source[source.len()..]);
    Ok(tokens)
}

pub fn show_tokens(tokens: &[&str])
{
    for &token in tokens
    {
        let kind = match token
        {
            "" => "EndOfFile",
            "int" | "void" | "return" | "if" | "else" | "for" | "while" | "break" | "continue" =>
            {
                "Keyword"
            }
            "[" => "OpenBracket",
            "]" => "CloseBracket",
            "const" | "sizeof" => "Keyword",
            "(" => "OpenParen",
            ")" => "CloseParen",
            "{" => "OpenBrace",
            "}" => "CloseBrace",
            ";" => "Semicolon",
            "," => "Comma",
            _ if token.starts_with('"') => "StringLiteral",
            _ if token.as_bytes()[0].is_ascii_digit() => "IntegerLiteral",
            _ if token.as_bytes()[0].is_ascii_alphabetic() || token.starts_with('_') =>
            {
                "Identifier"
            }
            _ => "Operator",
        };
        println!("{token:<20} => {kind}");
    }
}
