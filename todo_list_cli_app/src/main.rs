// 🗂️ TODO List CLI App in Rust
// Features:
// 1. Add Task
// 2. View Tasks
// 3. Mark Task as Done
// 4. Quit Program

use std::io;

// Define a struct to represent each task
struct Todo {
    description: String,
    completed: bool,
}

fn main() {
    // Create a mutable vector to store tasks
    let mut tasks: Vec<Todo> = Vec::new();

    // Start the main menu loop
    loop {
        // Display the menu
        println!("\n******** TODO List ********");
        println!("1. ➕ Add Task");
        println!("2. 📋 View Tasks");
        println!("3. ✅ Mark Task as Done");
        println!("4. ❌ Quit");

        // Read user input
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        // Match user's choice and call respective function
        match choice.trim() {
            "1" => add_task(&mut tasks),
            "2" => view_tasks(&tasks),
            "3" => update_status(&mut tasks),
            "4" => {
                println!("👋 Exiting. Have a productive day!");
                break;
            }
            _ => println!("⚠️ Invalid choice. Please try again."),
        }
    }
}

// Function to add a task
fn add_task(tasks: &mut Vec<Todo>) {
    let mut description = String::new();

    println!("✍️ Enter your task:");
    io::stdin().read_line(&mut description).unwrap();

    // Create a new task and push to the list
    let todo = Todo {
        description: description.trim().to_string(),
        completed: false,
    };

    tasks.push(todo);
    println!("✅ Task added successfully!");
}

// Function to view all tasks
fn view_tasks(tasks: &Vec<Todo>) {
    if tasks.is_empty() {
        println!("⚠️ No tasks available!");
        return;
    }

    println!("\n📋 Your Tasks:");
    for (i, task) in tasks.iter().enumerate() {
        let status = if task.completed { "✅ Done" } else { "❌ Not Done" };
        println!("{}. {} [{}]", i + 1, task.description, status);
    }
}

// Function to update the completion status of a task
fn update_status(tasks: &mut Vec<Todo>) {
    let mut index_input = String::new();

    println!("🔢 Enter the task number to update:");
    io::stdin().read_line(&mut index_input).unwrap();

    // Try converting input to a valid index
    if let Ok(index) = index_input.trim().parse::<usize>() {
        if index == 0 || index > tasks.len() {
            println!("⚠️ Invalid task number.");
            return;
        }

        let mut status_input = String::new();
        println!("✅ Have you completed the task? (true/false):");
        io::stdin().read_line(&mut status_input).unwrap();

        // Try parsing the boolean value
        match status_input.trim().parse::<bool>() {
            Ok(status) => {
                tasks[index - 1].completed = status;
                println!("🔁 Task status updated successfully.");
            }
            Err(_) => {
                println!("⚠️ Invalid input. Please enter 'true' or 'false'.");
            }
        }
    } else {
        println!("⚠️ Please enter a valid number.");
    }
}
