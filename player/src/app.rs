//! Interface state, independent from the terminal.

use ratatui::crossterm::event::KeyCode;

pub struct App {
    tracks: Vec<&'static str>,
    selected: usize,
    running: bool,
}

impl App {
    pub fn new(tracks: Vec<&'static str>) -> Self {
        Self {
            tracks,
            selected: 0,
            running: true,
        }
    }

    pub fn tracks(&self) -> &[&'static str] {
        &self.tracks
    }

    pub fn selected(&self) -> Option<usize> {
        (!self.tracks.is_empty()).then_some(self.selected)
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn on_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = (self.selected + 1).min(self.tracks.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_stays_inside_the_list() {
        let mut app = App::new(vec!["a", "b"]);
        app.on_key(KeyCode::Up);
        assert_eq!(app.selected(), Some(0));
        for _ in 0..3 {
            app.on_key(KeyCode::Down);
        }
        assert_eq!(app.selected(), Some(1));
    }

    #[test]
    fn empty_list_has_no_selection() {
        let mut app = App::new(vec![]);
        app.on_key(KeyCode::Down);
        assert_eq!(app.selected(), None);
    }

    #[test]
    fn q_and_esc_quit() {
        for key in [KeyCode::Char('q'), KeyCode::Esc] {
            let mut app = App::new(vec![]);
            assert!(app.is_running());
            app.on_key(key);
            assert!(!app.is_running());
        }
    }
}
