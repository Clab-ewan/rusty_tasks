use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskState {
    Waiting = 1,
    Complete = 0,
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

    pub fn list(&self) {
        println!("{:#?}", self);
    }

    pub fn done(&mut self, task_id: usize) {
        let task: &mut Task = self.tasks.get_mut(task_id).unwrap();
        task.state = TaskState::Complete;
    }

    pub fn remove(&mut self, task_id: usize) {
        self.tasks.remove(task_id);
    }

    pub fn clear(&mut self) {
        self.tasks.clear();
        self.next_id = 0;
    }

}
