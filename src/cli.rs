// This module serves to manage cli arguments and verify the correctness of those args
use crate::storage::save_tasks;
use crate::task::TaskList;
use std::env;

pub fn starter(mut task_list: TaskList, file_path: &str) {
    let args: Vec<String> = env::args().collect();

    if args.len() > 3 {
        println!("Too many arguments");
    }

    let task: &str = &args[1];

    match task {
        "add" => {
            if args.len() < 3 {
                println!("Usage: add <description>");
                return;
            }
            let argument: &str = &args[2];
            task_list.add_task(argument.to_string());
            save_tasks(&task_list, file_path);
        }
        "list" => task_list.list(file_path),
        "done" => task_list.done(),
        "remove" => task_list.remove(),
        "clear" => task_list.clear(),
        _ => println!("Error in arguments"),
    }
}
