use crate::ast::{Cmd, Pipeline};
use crate::builtins::run_builtin;

use std::process::{Command, Stdio};

pub fn execute_pipeline(pipeline: &Pipeline) {

    if pipeline.commands.len() == 1 {
        execute(&pipeline.commands[0]);
        return;
    }

    let first = &pipeline.commands[0];
    let second = &pipeline.commands[1];

    let mut child1 = Command::new(&first.argv[0]);

    if first.argv.len() > 1 {
        child1.args(&first.argv[1..]);
    }

    child1.stdout(Stdio::piped());

    let mut child1 = match child1.spawn() {
        Ok(c) => c,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let output = child1.stdout.take().unwrap();

    let mut child2 = Command::new(&second.argv[0]);

    if second.argv.len() > 1 {
        child2.args(&second.argv[1..]);
    }

    child2.stdin(output);

    let mut child2 = match child2.spawn() {
        Ok(c) => c,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    child2.wait().unwrap();
    child1.wait().unwrap();
}

fn execute(cmd: &Cmd) {

    if run_builtin(&cmd.argv) {
        return;
    }

    let mut child = Command::new(&cmd.argv[0]);

    if cmd.argv.len() > 1 {
        child.args(&cmd.argv[1..]);
    }

    match child.spawn() {
        Ok(mut process) => {
            process.wait().unwrap();
        }

        Err(e) => {
            println!("{}", e);
        }
    }
}