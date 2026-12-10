use std::time::Duration;

pub struct Reminder {
    pub todos: Vec<Task>,
}

impl Reminder {
    pub fn new() -> Self {
        Self { todos: Vec::new() }
    }

    pub fn add_task(&mut self, task: Task) {
        self.todos.push(task)
    }

    pub fn mark_task(&mut self, user_id: usize) {
        let task = self.todos.iter_mut().find(|t| t.id == user_id);

        match task {
            Some(t) => {
                t.completed = true;
            }
            None => (),
        }
    }

    pub fn filter_task(&self, snippet: &str) {
        let tasks = self
            .todos
            .iter()
            .filter(|task| !task.completed)
            .filter(|task| task.title.to_lowercase().contains(snippet));

        println!(
            "*****************************************\n*(id)\t List of Pending Todo\t\t*\n*****************************************"
        );
        for task in tasks {
            println!("* {}. ({}) {}\t\t\t*", task.id, task.author, task.title)
        }
        println!("*****************************************")
    }
}

#[derive(Debug)]
pub enum Priority {
    URGENT,
    IMPORTANT,
    NORMAL,
}

#[derive(Debug)]
pub struct Task {
    pub id: usize,
    pub author: String,
    pub title: String,
    pub description: String,
    pub priority: Priority,
    pub deadline: Duration,
    pub completed: bool,
}

impl Task {
    pub fn build(
        id: usize,
        author: String,
        title: String,
        description: String,
        priority: u64,
        deadline: u64,
    ) -> Self {
        let hour_deadline = Duration::from_hours(deadline);

        let priority = match priority {
            1 => Priority::URGENT,
            2 => Priority::IMPORTANT,
            3 => Priority::NORMAL,
            _ => Priority::NORMAL,
        };

        Task {
            id,
            author,
            title,
            description,
            priority,
            deadline: hour_deadline,
            completed: false,
        }
    }
}