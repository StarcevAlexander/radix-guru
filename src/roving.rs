/// Roving tab index for Tabs and ToggleGroup: exactly one active item,
/// arrow-key navigation with wrap-around, disabled items skipped.
#[derive(Debug, Clone)]
pub struct RovingIndex {
    values: Vec<String>,
    active: usize,
    disabled: Vec<bool>,
}

impl RovingIndex {
    /// Builds a roving index from item values (all enabled, first active).
    pub fn new(values: &[&str]) -> Self {
        RovingIndex {
            values: values.iter().map(|s| (*s).to_string()).collect(),
            active: 0,
            disabled: vec![false; values.len()],
        }
    }

    /// Marks one item disabled (no-op for unknown values).
    pub fn with_disabled(mut self, value: &str) -> Self {
        if let Some(index) = self.values.iter().position(|v| v == value) {
            self.disabled[index] = true;
        }
        self
    }

    /// The active item value.
    pub fn active(&self) -> &str {
        &self.values[self.active]
    }

    /// All item values in order.
    pub fn values(&self) -> &[String] {
        &self.values
    }

    /// Whether a value is disabled.
    pub fn is_disabled(&self, value: &str) -> bool {
        self.values
            .iter()
            .position(|v| v == value)
            .map(|index| self.disabled[index])
            .unwrap_or(false)
    }

    fn next_enabled(&self, from: usize, step: i32) -> usize {
        let len = self.values.len();
        let mut cursor = from;
        for _ in 0..len {
            cursor = (cursor as i32 + step).rem_euclid(len as i32) as usize;
            if !self.disabled[cursor] {
                return cursor;
            }
        }
        from
    }

    /// Moves forward (ArrowRight) with wrap-around, skipping disabled items.
    pub fn move_next(&mut self) {
        self.active = self.next_enabled(self.active, 1);
    }

    /// Moves backward (ArrowLeft) with wrap-around, skipping disabled items.
    pub fn move_prev(&mut self) {
        self.active = self.next_enabled(self.active, -1);
    }

    /// Directly selects a value; disabled and unknown values are ignored.
    pub fn select(&mut self, value: &str) {
        if let Some(index) = self.values.iter().position(|v| v == value)
            && !self.disabled[index]
        {
            self.active = index;
        }
    }

    /// The `data-state` string of a value (`active`/`inactive`).
    pub fn data_state_of(&self, value: &str) -> &'static str {
        if self.active() == value {
            "active"
        } else {
            "inactive"
        }
    }

    /// The `aria-selected` value of a value.
    pub fn aria_selected_of(&self, value: &str) -> &'static str {
        if self.active() == value {
            "true"
        } else {
            "false"
        }
    }
}

/// A tri-state checkbox (unchecked / checked / indeterminate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    /// Off.
    Unchecked,
    /// On.
    Checked,
    /// Mixed, typically "some children selected".
    Indeterminate,
}

impl CheckState {
    /// The `data-state` string (`checked`/`unchecked`/`indeterminate`).
    pub fn as_str(self) -> &'static str {
        match self {
            CheckState::Unchecked => "unchecked",
            CheckState::Checked => "checked",
            CheckState::Indeterminate => "indeterminate",
        }
    }

    /// The `aria-checked` string.
    pub fn aria_checked(self) -> &'static str {
        match self {
            CheckState::Unchecked => "false",
            CheckState::Checked => "true",
            CheckState::Indeterminate => "mixed",
        }
    }

    /// Click advances unchecked → checked → unchecked; clicking an
    /// indeterminate box checks it.
    pub fn next_on_click(self) -> CheckState {
        match self {
            CheckState::Unchecked | CheckState::Indeterminate => CheckState::Checked,
            CheckState::Checked => CheckState::Unchecked,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roving_starts_on_first() {
        let tabs = RovingIndex::new(&["home", "profile", "settings"]);
        assert_eq!(tabs.active(), "home");
        assert_eq!(tabs.data_state_of("home"), "active");
        assert_eq!(tabs.aria_selected_of("profile"), "false");
    }

    #[test]
    fn arrows_wrap_around() {
        let mut tabs = RovingIndex::new(&["a", "b", "c"]);
        tabs.move_next();
        assert_eq!(tabs.active(), "b");
        tabs.move_next();
        assert_eq!(tabs.active(), "c");
        tabs.move_next();
        assert_eq!(tabs.active(), "a");
        tabs.move_prev();
        assert_eq!(tabs.active(), "c");
    }

    #[test]
    fn disabled_items_are_skipped() {
        let mut tabs = RovingIndex::new(&["a", "b", "c"]).with_disabled("b");
        assert!(tabs.is_disabled("b"));
        tabs.move_next();
        assert_eq!(tabs.active(), "c");
        tabs.select("b");
        assert_eq!(tabs.active(), "c", "disabled select is ignored");
        tabs.select("a");
        assert_eq!(tabs.active(), "a");
        tabs.move_next();
        assert_eq!(tabs.active(), "c", "disabled skipped during navigation");
    }

    #[test]
    fn all_disabled_keeps_active() {
        let mut tabs = RovingIndex::new(&["x", "y"])
            .with_disabled("x")
            .with_disabled("y");
        tabs.move_next();
        assert_eq!(tabs.active(), "x");
    }

    #[test]
    fn checkbox_tri_state_cycle() {
        let mut state = CheckState::Unchecked;
        assert_eq!(state.as_str(), "unchecked");
        assert_eq!(state.aria_checked(), "false");
        state = state.next_on_click();
        assert_eq!(state, CheckState::Checked);
        state = state.next_on_click();
        assert_eq!(state, CheckState::Unchecked);
        state = CheckState::Indeterminate;
        assert_eq!(state.aria_checked(), "mixed");
        assert_eq!(state.next_on_click(), CheckState::Checked);
    }
}
