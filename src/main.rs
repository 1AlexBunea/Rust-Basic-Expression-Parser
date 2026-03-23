use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
struct Node {
    value: Option<u8>,
    operator: Option<Operator>,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

#[derive(Debug, PartialEq, Eq)]
enum Operator {
    PLUS,
    MINUS,
    TIMES,
    DIVIDE,
}

fn convert_string_to_operator(char: char) -> Operator {
    if char == '+' {
        return Operator::PLUS;
    } else if char == '-' {
        return Operator::MINUS;
    } else if char == '*' {
        return Operator::TIMES;
    }
    Operator::DIVIDE
}

fn strip_outer_parens(input: &str) -> Result<&str, String> {
    let mut s = input.trim();
    if s.is_empty() {
        return Err("Expression is empty".to_string());
    }

    loop {
        let bytes = s.as_bytes();
        if bytes.first() != Some(&b'(') || bytes.last() != Some(&b')') {
            break;
        }

        let mut depth = 0i32;
        let mut wraps_entire_expression = true;
        for (i, ch) in s.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth < 0 {
                        return Err("Mismatched parentheses".to_string());
                    }
                    if depth == 0 && i != s.len() - 1 {
                        wraps_entire_expression = false;
                        break;
                    }
                }
                _ => {}
            }
        }

        if depth != 0 {
            return Err("Mismatched parentheses".to_string());
        }

        if wraps_entire_expression {
            s = s[1..s.len() - 1].trim();
            if s.is_empty() {
                return Err("Expression is empty".to_string());
            }
        } else {
            break;
        }
    }

    Ok(s)
}

fn parse_expression(input: &str) -> Result<Node, String> {
    let s = strip_outer_parens(input)?;

    let mut depth = 0i32;
    let mut root_operators: Vec<(usize, char)> = Vec::new();

    for (idx, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("Mismatched parentheses".to_string());
                }
            }
            '+' | '-' | '*' | '/' if depth == 0 => root_operators.push((idx, ch)),
            _ => {}
        }
    }

    if depth != 0 {
        return Err("Mismatched parentheses".to_string());
    }

    if root_operators.len() > 1 {
        return Err(format!(
            "Invalid expression: multiple operators at same level in '{s}'"
        ));
    }

    if let Some((idx, operator)) = root_operators.first().copied() {
        let left_part = s[..idx].trim();
        let right_part = s[idx + 1..].trim();

        if left_part.is_empty() || right_part.is_empty() {
            return Err("Invalid expression: missing operand".to_string());
        }

        let left_node = parse_expression(left_part)?;
        let right_node = parse_expression(right_part)?;

        Ok(Node {
            value: None,
            operator: Some(convert_string_to_operator(operator)),
            left: Some(Box::new(left_node)),
            right: Some(Box::new(right_node)),
        })
    } else {
        let value = s
            .parse::<u8>()
            .map_err(|_| format!("Invalid number literal: '{s}'"))?;
        Ok(Node {
            value: Some(value),
            operator: None,
            left: None,
            right: None,
        })
    }
}

fn print_tree(node: &Option<Box<Node>>, depth: i32) {
    if let Some(n) = node.as_ref() {
        print_tree(&n.left, depth + 1);
        let indent = (depth * 4) as usize;

        if let Some(op) = &n.operator {
            println!("{:indent$}{:?}", "", op, indent = indent);
        } else if let Some(val) = n.value {
            println!("{:indent$}{}", "", val, indent = indent);
        }

        print_tree(&n.right, depth + 1);
    }
}

// The objective is to create a tree that evaluates the input string and outputs the tree
// Then we can compute downwards with operators and the like
fn main() {
    let mut expression = String::new();

    print!("Enter a math expression (e.g., (3+4)*2): ");

    // Rust buffers stdout, so we "flush" it to make sure the prompt appears immediately
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut expression)
        .expect("Failed to read line");

    let trimmed_expression = expression.trim();
    match parse_expression(trimmed_expression) {
        Ok(tree) => print_tree(&Some(Box::new(tree)), 0),
        Err(err) => eprintln!("Parse error: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_expression_with_multiplication() {
        let tree = parse_expression("(3+4)*2").expect("expression should parse");
        assert_eq!(tree.operator, Some(Operator::TIMES));

        let left = tree.left.expect("left node should exist");
        assert_eq!(left.operator, Some(Operator::PLUS));
        assert_eq!(left.left.as_ref().and_then(|n| n.value), Some(3));
        assert_eq!(left.right.as_ref().and_then(|n| n.value), Some(4));

        let right = tree.right.expect("right node should exist");
        assert_eq!(right.value, Some(2));
    }

    #[test]
    fn parses_nested_recursive_expression() {
        let tree = parse_expression("(3+(2*2))+3").expect("expression should parse");
        assert_eq!(tree.operator, Some(Operator::PLUS));
    }

    #[test]
    fn rejects_multiple_operators_same_level() {
        let err = parse_expression("3+2+4").expect_err("expression should be rejected");
        assert!(err.contains("multiple operators"));
    }
}
