// src/error.rs

#[derive(Debug)]
pub enum RshError {
    CommandNotFound(String),
    SpawnFailed(String, std::io::Error),
    WaitFailed(String, std::io::Error),
    ReadFailed(std::io::Error),
    FlushFailed(std::io::Error),
    CdFailed(String, std::io::Error),
    RcNotFound(String),
    RcReadFailed(String, std::io::Error),
    JobNotFound(usize),
    JobControlFailed(String, std::io::Error),
    SignalFailed(String),
}

impl std::fmt::Display for RshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CommandNotFound(cmd)          => write!(f, "rsh: command not found: {cmd}"),
            Self::SpawnFailed(cmd, e)           => write!(f, "rsh: failed to run '{cmd}': {e}"),
            Self::WaitFailed(cmd, e)            => write!(f, "rsh: failed to wait on '{cmd}': {e}"),
            Self::ReadFailed(e)                 => write!(f, "rsh: failed to read input: {e}"),
            Self::FlushFailed(e)                => write!(f, "rsh: failed to flush stdout: {e}"),
            Self::CdFailed(path, e)             => write!(f, "cd: {path}: {e}"),
            Self::RcNotFound(path)              => write!(f, "rsh: could not find: {path}"),
            Self::RcReadFailed(path, e)         => write!(f, "rsh: failed to read {path} : {e}"),
            Self::JobNotFound(id)               => write!(f, "rsh: job {id} not found"),
            Self::JobControlFailed(cmd, e)      => write!(f, "rsh: job control error in '{cmd}': {e}"),
            Self::SignalFailed(msg)             => write!(f, "rsh: signal error: {msg}"),
        }
    }
}
