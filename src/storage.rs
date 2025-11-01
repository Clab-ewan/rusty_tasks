use crate::task::TaskList;
use std::fs;

pub fn load_tasks(file_path: &str) -> Result<TaskList, &str> {
    let result: Result<TaskList, _> =
        match serde_json::from_str::<TaskList>(&fs::read_to_string(file_path).unwrap()) {
            Ok(task_list) => Ok(task_list),
            Err(_) => Err("Error loading the file"),
        };
    return result;
}

pub fn save_tasks(task_list: &TaskList, file_path: &str) {
    let json_string: String = serde_json::to_string_pretty(task_list).unwrap();
    fs::write(file_path, json_string).unwrap();
}
