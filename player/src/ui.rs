//! Screen rendering.

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    widgets::{Block, List, ListState, Paragraph},
};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let [main, footer] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(frame.area());

    let list = List::new(app.tracks().iter().copied())
        .block(Block::bordered().title(" ONDA "))
        .highlight_symbol("▸ ")
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
    let mut state = ListState::default().with_selected(app.selected());
    frame.render_stateful_widget(list, main, &mut state);

    let help = Paragraph::new("↑/↓ navegar   q sair").block(Block::bordered());
    frame.render_widget(help, footer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_title_and_selected_track() {
        let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
        let app = App::new(vec!["Faixa A", "Faixa B"]);
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let screen = terminal.backend().to_string();
        assert!(screen.contains("ONDA"));
        assert!(screen.contains("▸ Faixa A"));
        assert!(screen.contains("Faixa B"));
    }
}
