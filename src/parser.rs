use crate::ast::{Cmd, Pipeline, Token};

pub fn parse(tokens: Vec<Token>) -> Result<Pipeline, String> {
    let mut commands = Vec::new();

    let mut current = Cmd {
        argv: Vec::new(),
        stdin_from: None,
        stdout_to: None,
    };

    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {

            Token::Word(word) => {
                current.argv.push(word.clone());
            }

            Token::Pipe => {
                commands.push(current);

                current = Cmd {
                    argv: Vec::new(),
                    stdin_from: None,
                    stdout_to: None,
                };
            }

            Token::Input => {
                i += 1;

                if let Token::Word(file) = &tokens[i] {
                    current.stdin_from = Some(file.clone());
                }
            }

            Token::Output => {
                i += 1;

                if let Token::Word(file) = &tokens[i] {
                    current.stdout_to = Some(file.clone());
                }
            }
        }

        i += 1;
    }

    commands.push(current);

    Ok(Pipeline { commands })
}