/// A small starter program showcasing the Rust patterns you will see most often
/// in real-world and AI-generated Rust code.

#[derive(Debug, PartialEq)]
struct Task {
    title: String,
    done: bool,
}

impl Task {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            done: false,
        }
    }

    // `&mut self` borrows the struct mutably so we can modify it in place.
    fn complete(&mut self) {
        self.done = true;
    }
}

// `Result<T, E>` is how Rust handles recoverable errors instead of exceptions.
fn parse_task_line(line: &str) -> Result<Task, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err("task line cannot be empty".to_string());
    }
    Ok(Task::new(trimmed))
}

// `&[Task]` borrows a slice of tasks without taking ownership or copying memory.
fn count_completed(tasks: &[Task]) -> usize {
    tasks.iter().filter(|t| t.done).count()
}

fn main() -> Result<(), String> {
    let raw_lines = ["Install Rust", "Learn ownership & borrowing", "Read AI code with confidence"];

    // The `?` operator unwraps `Ok(val)` or returns early with `Err(e)`.
    let mut tasks: Vec<Task> = raw_lines
        .iter()
        .map(|line| parse_task_line(line))
        .collect::<Result<Vec<_>, _>>()?;

    // `Option<T>` represents a value that may or may not exist (no `null` in Rust).
    if let Some(first) = tasks.first_mut() {
        first.complete();
    }

    println!("Rust is installed and compiling cleanly!");
    println!("Progress: {}/{} tasks done", count_completed(&tasks), tasks.len());

    for task in &tasks {
        let mark = if task.done { "[x]" } else { "[ ]" };
        println!("  {mark} {}", task.title);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_task() {
        let task = parse_task_line("  Learn traits  ").unwrap();
        assert_eq!(task, Task::new("Learn traits"));
    }

    #[test]
    fn rejects_empty_task() {
        assert!(parse_task_line("   ").is_err());
    }

    #[test]
    fn counts_completed_tasks() {
        let mut tasks = vec![Task::new("A"), Task::new("B")];
        tasks[0].complete();
        assert_eq!(count_completed(&tasks), 1);
    }
}
