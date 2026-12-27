// Advisory patterns for beginner exercises. Names are clues, never proof.
use crate::{diagnostics::Warning, Options};

pub fn analyze(tokens: &[&str], options: &Options, warnings: &mut Vec<Warning>)
{
    let mut depth = 0usize;
    let mut loops = Vec::new();
    let mut zero_minimum = None;
    for (index, &token) in tokens.iter().enumerate()
    {
        let tail = &tokens[index..];
        let mut warn = |code, message: String, help: String|
        {
            warnings.push(Warning
            {
                index,
                code,
                message,
                help,
            });
        };
        match token
        {
            "{" => depth += 1,
            "}" =>
            {
                if loops.last() == Some(&depth)
                {
                    loops.pop();
                }
                if zero_minimum.is_some_and(|(_, level)| level == depth)
                {
                    zero_minimum = None;
                }
                depth = depth.saturating_sub(1);
            }
            "for" | "while" =>
            {
                if let ["for", "(", "int", counter, "=", start, ";", test, op, end, ";", step, "++", ")", "{", ..] =
                    tail
                {
                    loops.push(depth + 1);
                    if counter == test && test == step && matches!(*op, "<" | "<=")
                    {
                        if let (Ok(a), Ok(b)) = (start.parse::<i64>(), end.parse::<i64>())
                        {
                            let trips = (b - a + i64::from(*op == "<=")).max(0);
                            if let Some(n) = options.count
                            {
                                if trips != i64::from(n)
                                {
                                    warn(
                                        "W006",
                                        format!(
                                            "Loop header gives {trips} iterations. Expected {n}."
                                        ),
                                        format!(
                                            "Check the bound. For {n} steps try {counter} < {}.",
                                            a + i64::from(n)
                                        ),
                                    );
                                }
                            }
                            else if a == 1 && *op == "<" && b > 1
                            {
                                warn(
                                    "W006",
                                    format!("This loop starts at 1 and skips {b}."),
                                    format!("If you need {b} steps, try {counter} <= {b}."),
                                );
                            }
                        }
                    }
                }
                else if let ["while", "(", ..] = tail
                {
                    // Simple while headers without nested parentheses.
                    if let Some(end) = tail.iter().take(32).position(|&s| s == ")")
                    {
                        if tail.get(end + 1) == Some(&"{")
                        {
                            loops.push(depth + 1);
                        }
                    }
                }
            }
            "int" =>
            {
                if let ["int", name, "=", "0", ";", ..] = tail
                {
                    if matches!(*name, "min" | "minimum" | "lowest")
                    {
                        zero_minimum = Some((*name, depth));
                    }
                }
            }
            "sum" | "total" | "accumulator" =>
            {
                if let [lhs, "=", rhs, ";", ..] = tail
                {
                    if !loops.is_empty()
                        && lhs != rhs
                        && tokens.get(index.wrapping_sub(1)) != Some(&"int")
                        && rhs.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                    {
                        warn(
                            "W003",
                            format!("This replaces '{lhs}' each time."),
                            format!("For a running total, try {lhs} = {lhs} + {rhs};"),
                        );
                    }
                }
            }
            "if" =>
            {
                if let ["if", "(", value, op, target, ")", rest @ ..] = tail
                {
                    let body = rest.strip_prefix(&["{"]).unwrap_or(rest);
                    if body.starts_with(&[target, "=", value, ";"])
                    {
                        let maximum = matches!(*target, "highest" | "max" | "maximum");
                        let minimum = matches!(*target, "lowest" | "min" | "minimum");
                        if (maximum && *op == "<") || (minimum && *op == ">")
                        {
                            let cmp = if maximum { ">" } else { "<" };
                            warn(
                                "W004",
                                format!("Check the comparison for '{target}'."),
                                format!("Did you mean if ({value} {cmp} {target})?"),
                            );
                        }
                        if minimum
                            && *op == "<"
                            && zero_minimum.is_some_and(|(name, _)| name == *target)
                        {
                            warn(
                                "W005",
                                format!("Only negative values can lower '{target}' from zero."),
                                "For positive data, start with the first value.".into(),
                            );
                        }
                    }
                    if let Some(pass) = options.pass_mark
                    {
                        if body.starts_with(&["passed", "++"])
                            && *op == ">"
                            && target.parse() == Ok(pass)
                        {
                            warn(
                                "W007",
                                format!("A score of {pass} is excluded."),
                                format!("Try if ({value} >= {pass})."),
                            );
                        }
                    }
                }
            }
            "printf" =>
            {
                if let ["printf", "(", label, ",", left, op, right, ")", ..] = tail
                {
                    let label = label.to_ascii_lowercase();
                    if label.contains("average") && *op == "/" && matches!(*left, "sum" | "total")
                    {
                        if let (Some(n), Ok(divisor)) = (options.count, right.parse::<i32>())
                        {
                            if n > 0 && n != divisor
                            {
                                warn(
                                    "W008",
                                    format!("Average uses {divisor} for {n} values."),
                                    format!("Try {left} / {n}."),
                                );
                            }
                        }
                    }
                    if label.contains("fail") && *op == "+" && *right == "passed"
                    {
                        warn(
                            "W009",
                            "Failed count adds the students who passed.".into(),
                            format!("Did you mean {left} - passed?"),
                        );
                    }
                }
            }
            _ => (),
        }
    }
    warnings.sort_by_key(|w| w.index);
}
