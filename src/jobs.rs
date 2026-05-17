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

fn next_id() -> usize {
    let mut id = NEXT_ID.lock().unwrap();
    let current = *id;
    *id += 1;
    current
}

pub fn add(pid: pid_t, name: String) -> usize {
    let id = next_id();
    JOBS.lock().unwrap().insert(id, Job {
        id,
        pid,
        name,
        status: JobStatus::Running,
    });
    id
}

pub fn remove(id: usize) {
    JOBS.lock().unwrap().remove(&id);
}

pub fn set_status(id: usize, status: JobStatus) {
    if let Some(job) = JOBS.lock().unwrap().get_mut(&id) {
        job.status = status;
    }
}

pub fn get_by_id(id: usize) -> Option<Job> {
    JOBS.lock().unwrap().get(&id).cloned()
}

pub fn list() -> Vec<Job> {
    let mut jobs: Vec<Job> = JOBS.lock().unwrap().values().cloned().collect();
    jobs.sort_by_key(|j| j.id);
    jobs
}

pub fn find_by_pid(pid: pid_t) -> Option<usize> {
    JOBS.lock().unwrap()
        .iter()
        .find(|(_, j)| j.pid == pid)
        .map(|(id, _)| *id)
}



