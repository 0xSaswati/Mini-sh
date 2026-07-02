use crate::ast::Token;
pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();

    let mut current = String::new();

    let mut in_quote = false;
    let mut quote_char = '\0';

    for ch in input.chars() {

        if in_quote {

            if ch == quote_char {
                in_quote = false;

                tokens.push(Token::Word(current.clone()));
                current.clear();
            } else {
                current.push(ch);
            }

            continue;
        }

        match ch {

            '"' | '\'' => {

                if !current.is_empty() {
                    tokens.push(Token::Word(current.clone()));
                    current.clear();
                }

                in_quote = true;
                quote_char = ch;
            }

            '|' => {

                if !current.is_empty() {
                    tokens.push(Token::Word(current.clone()));
                    current.clear();
                }

                tokens.push(Token::Pipe);
            }

            '<' => {

                if !current.is_empty() {
                    tokens.push(Token::Word(current.clone()));
                    current.clear();
                }

                tokens.push(Token::Input);
            }

            '>' => {

                if !current.is_empty() {
                    tokens.push(Token::Word(current.clone()));
                    current.clear();
                }

                tokens.push(Token::Output);
            }

            ' ' | '\t' | '\n' => {

                if !current.is_empty() {
                    tokens.push(Token::Word(current.clone()));
                    current.clear();
                }
            }

            _ => {
                current.push(ch);
            }
        }
    }

    if in_quote {
        return Err("unterminated quote".to_string());
    }

    if !current.is_empty() {
        tokens.push(Token::Word(current));
    }

    Ok(tokens)
}