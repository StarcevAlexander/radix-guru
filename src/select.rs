/// A Select primitive: open state plus a highlighted item moved by
/// ArrowUp/ArrowDown and committed by Enter.
#[derive(Debug, Clone)]
pub struct Select {
    options: Vec<String>,
    open: bool,
    highlighted: usize,
}

impl Select {
    /// Builds a select from option values (first highlighted, closed).
    pub fn new(options: &[&str]) -> Self {
        Select {
            options: options.iter().map(|s| (*s).to_string()).collect(),
            open: false,
            highlighted: 0,
        }
    }

    /// Whether the listbox is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the listbox.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Closes the listbox.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// The highlighted option.
    pub fn highlighted(&self) -> &str {
        &self.options[self.highlighted]
    }

    /// The `aria-activedescendant` value for the listbox.
    pub fn aria_active_descendant(&self) -> String {
        format!("radix-select-option-{}", self.highlighted)
    }

    /// The `data-highlighted` state of one option.
    pub fn data_highlighted(&self, option: &str) -> &'static str {
        if self.options[self.highlighted] == option {
            "true"
        } else {
            "false"
        }
    }

    /// ArrowDown: highlights the next option with wrap-around.
    pub fn move_down(&mut self) {
        if self.options.is_empty() {
            return;
        }
        self.highlighted = (self.highlighted + 1) % self.options.len();
    }

    /// ArrowUp: highlights the previous option with wrap-around.
    pub fn move_up(&mut self) {
        if self.options.is_empty() {
            return;
        }
        self.highlighted = (self.highlighted + self.options.len() - 1) % self.options.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_starts_closed_first_highlighted() {
        let select = Select::new(&["red", "green", "blue"]);
        assert!(!select.is_open());
        assert_eq!(select.highlighted(), "red");
    }

    #[test]
    fn arrows_move_with_wrap() {
        let mut select = Select::new(&["red", "green", "blue"]);
        select.move_down();
        assert_eq!(select.highlighted(), "green");
        select.move_up();
        assert_eq!(select.highlighted(), "red");
        select.move_up();
        assert_eq!(select.highlighted(), "blue");
        select.open();
        assert!(select.is_open());
        assert_eq!(select.aria_active_descendant(), "radix-select-option-2");
        assert_eq!(select.data_highlighted("red"), "false");
        assert_eq!(select.data_highlighted("blue"), "true");
        select.close();
        assert!(!select.is_open());
    }
}
