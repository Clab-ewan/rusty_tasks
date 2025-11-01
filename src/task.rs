use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskState {
    Complete,
    Waiting,
    Removed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    id: u32,
    description: String,
    state: TaskState,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskList {
    next_id: u32,
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        TaskList {
            next_id: 0,
            tasks: Vec::new(),
        }
    }

    pub fn add_task(&mut self, description: String) {
        let task: Task = Task {
            id: self.next_id,
            description,
            state: TaskState::Waiting,
        };
        self.tasks.push(task);
        self.next_id += 1;
    }

    pub fn list(&self, file_path: &str) {
        let content: TaskList =
            serde_json::from_str(&fs::read_to_string(file_path).unwrap()).unwrap();
            println!("{:#?}", content);
    }

    pub fn done(&mut self) {}
    pub fn remove(&mut self) {}
    pub fn clear(&mut self) {}
}
