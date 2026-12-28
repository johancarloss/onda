mod app;
mod ui;

use app::App;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

fn main() -> std::io::Result<()> {
    // Placeholder data until the music source is decided (docs/open-questions.md).
    let mut app = App::new(vec!["Faixa de exemplo A", "Faixa de exemplo B"]);

    ratatui::run(|terminal| {
        while app.is_running() {
            terminal.draw(|frame| ui::draw(frame, &app))?;
            if let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
            {
                app.on_key(key.code);
            }
        }
        Ok(())
    })
}
