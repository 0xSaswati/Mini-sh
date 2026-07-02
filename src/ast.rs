#[derive(Debug, Clone)]
pub enum Token {
    Word(String),
    Pipe,
    Input,
    Output,
}

#[derive(Debug, Clone)]
pub struct Cmd {
    pub argv: Vec<String>,
    pub stdin_from: Option<String>,
    pub stdout_to: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Pipeline {
    pub commands: Vec<Cmd>,
}