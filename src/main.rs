use std::io::{self};
use std::process;
use graey_todo::*;

fn main() {
    let mut reminder = Reminder::new();

    loop {
        let mut user_input = String::new();

        let instructions = vec![
            "1: Add Task",
            "2: Filter Task",
            "3: Mark Task As Completed",
            "4: Get All Task",
            "0: Quit",
        ];

        for instruction in instructions {
            println!("{}", instruction)
        }

        io::stdin()
            .read_line(&mut user_input)
            .expect("No input collected");

        let input = user_input.trim().parse();

        match input {
            Ok(value) => match value {
                1 => {
                    let mut new_task_input = String::new();
                    println!(
                        "Enter task\n|NOTE| separated by comma: (author,title,description,priority(1-3),deadline(hours) \n"
                    );

                    io::stdin()
                        .read_line(&mut new_task_input)
                        .expect("Error processing new task input");

                    let mut task_vec = new_task_input.trim().split(",");

                    let author = task_vec.next().unwrap_or("");
                    let title = task_vec.next().unwrap_or("");
                    let description = task_vec.next().unwrap_or("");
                    let priority = task_vec.next().unwrap_or("1").parse::<u64>().unwrap_or(1);
                    let deadline = task_vec.next().unwrap_or("1").parse::<u64>().unwrap_or(1);

                    let id = reminder.todos.len() + 1;

                    let task = Task::build(
                        id,
                        author.to_string(),
                        title.to_string(),
                        description.to_string(),
                        priority,
                        deadline,
                    );

                    reminder.add_task(task);
                    println!("Task added successfully...")
                }
                2 => {
                    println!("Type in title snippet: ");

                    let mut snippet = String::new();

                    io::stdin()
                        .read_line(&mut snippet)
                        .expect("Error processing input");

                    let search_title = snippet.trim().to_lowercase();

                    reminder.filter_task(&search_title);
                }
                3 => {
                    println!("Enter task ID: ");
                    let mut input_id = String::new();

                    io::stdin()
                        .read_line(&mut input_id)
                        .expect("Input not valid");

                    let user_id = input_id.trim().parse::<usize>().unwrap_or(1);

                    reminder.mark_task(user_id);
                }
                4 => {
                    println!(
                        "*****************************************\n*(id)\t List of Pending Todo\t\t*\n*****************************************"
                    );

                    let pending_todos: Vec<&Task> = reminder
                        .todos
                        .iter()
                        .filter(|task| !task.completed)
                        .collect();

                    for task in pending_todos {
                        println!("* {}. ({}) {}\t\t\t*", task.id, task.author, task.title)
                    }
                    println!("*****************************************")
                }
                0 => {
                    eprintln!("Program shutting down...");
                    process::exit(1)
                }
                _ => continue,
            },
            Err(err) => println!("Error parsing input, {:?}", err),
        }
    }
}

