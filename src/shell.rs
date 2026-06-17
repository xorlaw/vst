use crate::{builtins, execute, input, parser, rc};
use std::env;
use std::path::PathBuf;
use std::collections::HashSet;
use std::time::Instant;
use libc;
use crate::jobs;

pub fn run() {
    unsafe {
        let pid = libc::getpid();
        libc::tcsetpgrp(libc::STDIN_FILENO, pid);
        libc::signal(libc::SIGINT, libc::SIG_IGN);
        libc::signal(libc::SIGTSTP, libc::SIG_IGN);
        libc::signal(libc::SIGTTOU, libc::SIG_IGN);
        libc::signal(libc::SIGTTIN, libc::SIG_IGN);
    }
    env::set_var("STARSHIP_SHELL", "bash");
    let mut exit_code: i32 = 0;
    let mut duration_ms: u64 = 0;


    rc::load(".rsh_profile");
    rc::load(".rshrc");
    loop {
        let prompt = build_prompt(exit_code, duration_ms);
        let line = match input::read_line(&prompt) {
            Ok(Some(line))  => line,
            Ok(None)        => { println!(); break; }
            Err(e)          => { eprintln!("{e}"); continue; }
        };


        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let pipeline = match parser::parse(trimmed) {
            Some(p) => p,
            None    => continue,
        };

        if pipeline.commands.len() > 1 {
            let start = Instant::now();
            exit_code = match execute::run_pipeline(&pipeline) {
                Ok(code)    => code,
                Err(e)      => { eprintln!("{e}"); 1 }
            };
            duration_ms = start.elapsed().as_millis() as u64;
    
            continue;
        }


        let cmd = &pipeline.commands[0].clone();
        let pipeline = if let Some(alias_val) = builtins::expand_alias(&cmd.name, &mut HashSet::new()) {
            match parser::parse(alias_val.trim()) {
                Some(mut p) => {
                    if let Some(last) = p.commands.last_mut() {
                        last.args.extend(cmd.args.clone());
                    }
                    p
                }
                None => continue,
            }
        } else {
            pipeline
        };

        if pipeline.commands.len() > 1 {
            let start = Instant::now();
            exit_code = match execute::run_pipeline(&pipeline) {
                Ok(code)    => code,
                Err(e)      => { eprintln!("{e}"); 1 }
            };
            duration_ms = start.elapsed().as_millis() as u64;
            continue;
        }

        let args: Vec<&str> = cmd.args.iter().map(|s| s.as_str()).collect();

        let start = Instant::now();
        exit_code = match builtins::run(&cmd.name, &args) {
            Some(Ok(()))    => 0,
            Some(Err(e))    => { eprintln!("{e}"); 1 }
            None => {
                match execute::run(&cmd.name, &args, &cmd.redirects) {
                    Ok(code)    => code,
                    Err(e)      => { eprintln!("{e}"); 1 }
                }
            }
        };
        duration_ms = start.elapsed().as_millis() as u64;

        for job in jobs::list() {
            if job.status == jobs::JobStatus::Stopped {
                println!("\n[{}] stopped\t{}", job.id, job.name);
            }
        }
    }
}

fn build_prompt(exit_code: i32, duration_ms: u64) -> String {
    std::process::Command::new("starship")
        .arg("prompt")
        .arg(format!("--status={exit_code}"))
        .arg(format!("--cmd-duration={duration_ms}"))
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.replace("\\[", "").replace("\\]", ""))
        .unwrap_or_else(|| {
            let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("?"));
            format!("{} ~# ", cwd.display())
        })


}
