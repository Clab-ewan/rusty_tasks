# 🦀 Rusty Tasks
### A Command-Line Task Manager Built with Rust

---

## 🎯 Project Overview

Build a **CLI (Command Line Interface)** application in Rust to manage a persistent task list.  
This project will solidify your understanding of Rust fundamentals through practical implementation.

**Learning Goals:**
- Master **structs**, **enums**, and **impl blocks**
- Work with **serde** for JSON serialization
- Handle **errors** properly using `Result`, `Option`, and `?`
- Perform **file I/O** operations
- Organize a modular and idiomatic Rust project

---

## 📋 What You Need to Implement

### 1. **Task Model** (`task.rs`)
Design a data structure to represent a task. Consider:
- What unique identifier should each task have?
- What states can a task be in? (Think about using an enum)
- What information does a task need to store?
- How will you track when tasks were created or completed?

**Key Concepts:**
- Struct design and field visibility
- Deriving traits (Debug, Clone, Serialize, Deserialize)
- Implementing custom methods on structs
- Using enums for state management

### 2. **Storage Layer** (`storage.rs`)
Implement persistence to save and load tasks from disk.

**Challenges to Solve:**
- Where should the data file be stored? (Consider `~/.rusty_tasks/` or similar)
- How to handle the case when the file doesn't exist yet?
- How to safely read and write JSON data?
- What happens if the file is corrupted?

**Key Concepts:**
- Working with `std::fs` for file operations
- Path manipulation and directory creation
- JSON serialization/deserialization with serde_json
- Error propagation with the `?` operator
- Creating custom error types or using `Box<dyn Error>`

### 3. **Command-Line Interface** (`cli.rs`)
Parse user commands and arguments.

**Design Questions:**
- How will you represent different commands? (Enum pattern)
- How to handle commands with different numbers of arguments?
- What should happen with invalid input?

**Key Concepts:**
- Enum variants with associated data
- String parsing and validation
- `std::env::args()` for command-line arguments
- Pattern matching for command dispatch

### 4. **Main Application Logic** (`main.rs`)
Tie everything together and orchestrate the workflow.

**Flow to Implement:**
1. Parse command-line arguments
2. Load existing tasks from storage
3. Execute the requested command
4. Save updated tasks back to storage
5. Display appropriate output to the user

**Key Concepts:**
- Module system (`mod` and `use` statements)
- Ownership and borrowing when passing data between functions
- Result handling and error reporting
- Program exit codes

---

## ⚙️ Core Features to Build

### Required Commands

| Command | Behavior | Considerations |
|---------|----------|----------------|
| `add <description>` | Create a new task | How to generate unique IDs? |
| `list` | Display all tasks | How to format the output nicely? |
| `done <id>` | Mark task as complete | What if the ID doesn't exist? |
| `remove <id>` | Delete a task | Should you confirm deletion? |
| `clear` | Remove all tasks | Consider asking for confirmation |

### Optional Enhancements (Try After Core Features Work)

- **Filtering**: Show only completed or pending tasks
- **Editing**: Modify task descriptions
- **Priorities**: High, medium, low urgency levels
- **Due Dates**: Track deadlines
- **Categories/Tags**: Organize tasks by project
- **Search**: Find tasks by keywords
- **Undo**: Revert last operation
- **Colors**: Use `colored` crate for better UX

---

## � Critical Rust Concepts You'll Practice

### Ownership & Borrowing
- When to pass by value vs reference (`&` vs no `&`)
- Mutable vs immutable references (`&mut`)
- Understanding when values are moved or copied

### Error Handling
- `Result<T, E>` for operations that can fail
- `Option<T>` for values that might not exist
- The `?` operator for clean error propagation
- When to `unwrap()` vs handle errors properly (hint: almost never in production code)

### Pattern Matching
- Exhaustive matching with `match`
- Destructuring enum variants
- Using `if let` for single-pattern matches
- Matching on `Result` and `Option`

### Collections
- Working with `Vec<T>` for dynamic arrays
- Finding, filtering, and modifying elements
- Understanding iterators and their methods

### Traits
- What traits are and why they matter
- Using trait bounds (e.g., `T: Serialize`)
- Deriving standard traits automatically

---

## 🚀 Getting Started

### Project Structure
```
src/
├── main.rs       # Entry point and orchestration
├── cli.rs        # Command parsing logic
├── task.rs       # Task data model
└── storage.rs    # File I/O operations
```

### Dependencies You'll Need
Add to your `Cargo.toml`:
```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### Development Workflow
```bash
# Build and run
cargo run -- add "Learn Rust ownership"

# Run with error messages visible
RUST_BACKTRACE=1 cargo run -- list

# Build optimized release version
cargo build --release
./target/release/rusty_tasks list
```

---

## 💡 Implementation Tips (No Code, Just Guidance)

### For Beginners
1. **Start Simple**: Get `add` and `list` working first, even without persistence
2. **Test Incrementally**: After each feature, run `cargo check` and `cargo run`
3. **Read Compiler Messages**: Rust's compiler is your best teacher
4. **One Module at a Time**: Build `task.rs` first, then `storage.rs`, etc.

### Common Challenges & How to Approach Them

**"How do I generate unique IDs?"**  
Think about what happens when you add multiple tasks. What number should the first task get? The second? How do you ensure IDs don't repeat after deletion?

**"My borrows aren't working!"**  
Draw out where your data lives and who needs access. Do they need to modify it? Read it? Own it?

**"File operations are confusing!"**  
Break it down: create directory if needed → check if file exists → read or write → handle errors at each step.

**"Serde seems magical, how does it work?"**  
You just need to derive the traits. The serialization format (JSON) is handled by `serde_json::to_string()` and `from_str()`.

---

## 🎓 Learning Resources

When you get stuck, consult:
- [The Rust Book](https://doc.rust-lang.org/book/) - Chapters 6 (Enums), 9 (Error Handling), 10 (Traits)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Practical examples
- [serde documentation](https://serde.rs/) - For serialization patterns
- `cargo doc --open` - Generate and view documentation for your dependencies

---

## ✅ Milestones to Track Your Progress

- [ ] Project compiles without errors
- [ ] Can add a task and see it in list
- [ ] Tasks persist after program closes
- [ ] Can mark tasks as done
- [ ] Can remove tasks
- [ ] Proper error handling (no unwraps in main code)
- [ ] User-friendly output formatting
- [ ] All commands work correctly
- [ ] Edge cases handled (empty list, invalid IDs, etc.)
- [ ] At least one enhancement feature implemented

---

## 🚦 Next Steps After Completion

Once your core task manager works:
1. **Refactor**: Review your code for improvements
2. **Add Tests**: Learn Rust's testing with `#[test]`
3. **Better CLI**: Try the `clap` crate for argument parsing
4. **TUI Version**: Build a terminal UI with `ratatui`
5. **Share It**: Publish to crates.io or GitHub

---

**Happy coding! 🦀✨**  
*Remember: The compiler is strict but helpful. Every error message is a learning opportunity.*