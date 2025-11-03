// This module serves to manage cli arguments and verify the correctness of those args
use crate::storage::save_tasks;
use crate::task::TaskList;
use std::env;

pub fn starter(mut task_list: TaskList, file_path: &str) {
    let args: Vec<String> = env::args().collect();

    if args.len() < 1 {
        println!("Too few arguments");
    }

    let task: &str = &args[1];

    match task {
        "add" => {
            if args.len() < 3 {
                println!("Usage: add <description>");
                return;
            }
            let argument: &String = &args[2];
            task_list.add_task(argument.to_string());
            save_tasks(&task_list, file_path);
        }
        "list" => task_list.list(),
        "done" => {
            if args.len() < 3 {
                println!("Usage: done <id>");
                return;
            }
            let task_id: usize = args[2].parse::<usize>().unwrap();
            task_list.done(task_id);
            save_tasks(&task_list, file_path);
        },
        "remove" => {if args.len() < 3 {
                println!("Usage: remove <id>");
                return;
            }
            let task_id: usize = args[2].parse::<usize>().unwrap();
            task_list.remove(task_id);
            save_tasks(&task_list, file_path);
        },
        "clear" => {
            task_list.clear();
            save_tasks(&task_list, file_path);
            },
        _ => println!("Error in arguments"),
    }
}
