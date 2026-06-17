use crate::error::RshError;
use crate::parser::Pipeline;
use std::io;
use std::fs::OpenOptions;
use std::process::{Command, Stdio};
use libc::{pid_t, setpgid, tcsetpgrp};
use crate::jobs;

pub fn run(name: &str, args: &[&str], redirects: &[crate::parser::Redirect]) -> Result<i32, RshError> {
    use crate::parser::Redirect;
    let mut cmd_builder = Command::new(name);
    cmd_builder.args(args);

    for redirect in redirects {
        match redirect {
            Redirect::Overwrite(path) => {
                let file = OpenOptions::new().write(true).create(true).truncate(true).open(path)
                    .map_err(|e| RshError::SpawnFailed(name.to_string(), e))?;
                cmd_builder.stdout(file);
            }
            Redirect::Append(path) => {
                let file = OpenOptions::new().write(true).create(true).append(true).open(path)
                    .map_err(|e| RshError::SpawnFailed(name.to_string(), e))?;
                cmd_builder.stdout(file);
            }
            Redirect::Input(path) => {
                let file = OpenOptions::new().read(true).open(path)
                    .map_err(|e| RshError::SpawnFailed(name.to_string(), e))?;
                cmd_builder.stdin(file);
            }
        }
    }

    let mut child = cmd_builder.spawn()
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                RshError::CommandNotFound(name.to_string())
            } else {
                RshError::SpawnFailed(name.to_string(), e)
            }
        })?;

    let pid = child.id() as pid_t;
    unsafe {
        setpgid(pid, pid);
        tcsetpgrp(libc::STDIN_FILENO, pid);
    }
    jobs::add(pid, name.to_string());

    let mut wstatus: i32 = 0;
    loop {
        let result = unsafe { libc::waitpid(pid, &mut wstatus, libc::WUNTRACED) };
        if result < 0 { break; }
        if libc::WIFSTOPPED(wstatus) {
            unsafe { tcsetpgrp(libc::STDIN_FILENO, libc::getpgrp()); }
            if let Some(id) = jobs::find_by_pid(pid) {
                jobs::set_status(id, jobs::JobStatus::Stopped);
                println!("[{}] stopped\t{}", id, name);
            }
            return Ok(128 + libc::SIGTSTP);
        }
        if libc::WIFEXITED(wstatus) || libc::WIFSIGNALED(wstatus) { break; }
    }
    let code = if libc::WIFEXITED(wstatus) { libc::WEXITSTATUS(wstatus) } else { 1 };
    unsafe { tcsetpgrp(libc::STDIN_FILENO, libc::getpgrp()); }
    if let Some(id) = jobs::find_by_pid(pid) {
        jobs::remove(id);
    }
    Ok(code)
}

pub fn run_pipeline(pipeline: &Pipeline) -> Result<i32, RshError> {
    let cmds = &pipeline.commands;
    let count = cmds.len();

    let mut children = Vec::new();

    let mut previous_stdout: Option<std::process::ChildStdout> = None;

    for (i, cmd) in cmds.iter().enumerate() {
        let is_last = i == count -1;

        let stdin = match previous_stdout.take() {
            Some(stdout)    => Stdio::from(stdout),
            None            => Stdio::inherit(),
        };

        let stdout = if is_last {
            Stdio::inherit()
        } else {
            Stdio::piped()
        };

        let mut child = Command::new(&cmd.name)
            .args(&cmd.args)
            .stdin(stdin)
            .stdout(stdout)
            .spawn()
            .map_err(|e| {
                if e.kind() == io::ErrorKind::NotFound {
                    RshError::CommandNotFound(cmd.name.clone())
                 } else {
                    RshError::SpawnFailed(cmd.name.clone(), e)
                }
            })?;

        let pid = child.id() as pid_t;
        unsafe { setpgid(pid, pid); }
        if !is_last {
            previous_stdout = child.stdout.take();
        }

        children.push((cmd.name.clone(), child));
    }

    let mut last_code = 0i32;
    for (name, mut child) in children {
        let status = child.wait()
            .map_err(|e| RshError::WaitFailed(name.clone(), e))?;
        last_code = status.code().unwrap_or(1);
    }


    unsafe { tcsetpgrp(libc::STDIN_FILENO, libc::getpgrp()); }
    Ok(last_code)
}
