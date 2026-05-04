use color_eyre::eyre::{Ok, Result};
use ratatui::{DefaultTerminal, Frame, crossterm::{event::{self, Event}}, widgets::{Paragraph, Widget}};

// Data Structures
#[derive(Debug, Default)]
struct AppState {
    items: Vec<TodoItem>,
}

#[derive(Debug, Default)]
struct TodoItem {
    is_done: bool,
    description: String,
}

// Main Program
fn main() -> Result<()> {
    println!("Hello, world!");
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal);


    ratatui::restore();
    result
}

// Loop
fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        // Rendering
        terminal.draw(render)?;

        // Input Handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => {
                    break;
                },
                _ => {},
            }
        }
    }
    Ok(())
}

// Render
fn render(frame:&mut Frame) {
    Paragraph::new("Hello").render(frame.area(), frame.buffer_mut());
}
