use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use libc::pid_t;

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Running,
    Stopped,
    Done,
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id:     usize,
    pub pid:    pid_t,
    pub name:   String,
    pub status: JobStatus,
}

static JOBS: LazyLock<Mutex<HashMap<usize, Job>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

static NEXT_ID: LazyLock<Mutex<usize>> = LazyLock::new(|| Mutex::new(1));


