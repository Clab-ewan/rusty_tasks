mod cli;
mod storage;
mod task;

use cli::starter;
use task::TaskList;
use storage::load_tasks;

fn main() {
    let file_path: &str = "task_list.json";

    // 1. Charger les tâches existantes depuis le JSON
    let task_list: TaskList = match load_tasks(file_path) {
        Ok(list) => list,
        Err(_) => {
            // Si le fichier n'existe pas ou est invalide, créer une nouvelle liste
            TaskList::new()
        }
    };
    // 2. Exécuter la commande CLI
    starter(task_list, file_path);
}
