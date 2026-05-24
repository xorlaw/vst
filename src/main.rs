mod builtins;
mod error;
mod execute;
mod input;
mod parser;
mod rc;
mod shell;
mod jobs;

fn main() {
    shell::run()
}

