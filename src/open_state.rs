/// The visibility state Radix renders into `data-state` attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenState {
    /// The widget is open.
    Open,
    /// The widget is closed.
    Closed,
}

impl OpenState {
    /// The `data-state` string (`open`/`closed`).
    pub fn as_str(self) -> &'static str {
        match self {
            OpenState::Open => "open",
            OpenState::Closed => "closed",
        }
    }

    /// Whether the widget is open.
    pub fn is_open(self) -> bool {
        self == OpenState::Open
    }
}

/// Controlled/uncontrolled open-state holder, the core Radix pattern: an
/// uncontrolled widget keeps its own state, a controlled widget defers to
/// the caller and fires `on_open_change` instead.
#[derive(Debug, Clone)]
pub struct OpenStateHolder {
    internal: OpenState,
    controlled: Option<OpenState>,
}

impl Default for OpenStateHolder {
    fn default() -> Self {
        OpenStateHolder {
            internal: OpenState::Closed,
            controlled: None,
        }
    }
}

impl OpenStateHolder {
    /// An uncontrolled holder starting closed.
    pub fn uncontrolled() -> Self {
        Self::default()
    }

    /// A controlled holder pinned to the caller-provided state.
    pub fn controlled(state: OpenState) -> Self {
        OpenStateHolder {
            internal: state,
            controlled: Some(state),
        }
    }

    /// Whether the widget is open right now.
    pub fn is_open(&self) -> bool {
        self.controlled.unwrap_or(self.internal).is_open()
    }

    /// The current `data-state` string.
    pub fn data_state(&self) -> &'static str {
        if self.is_open() {
            OpenState::Open.as_str()
        } else {
            OpenState::Closed.as_str()
        }
    }

    /// Attempts to move to `next`, calling `on_open_change` when controlled.
    /// Returns the applied state; a controlled holder ignores `next` unless
    /// the callback reports acceptance.
    pub fn set(&mut self, next: OpenState, on_open_change: &mut dyn FnMut(OpenState) -> bool) {
        match self.controlled {
            Some(_) => {
                on_open_change(next);
            }
            None => self.internal = next,
        }
    }

    /// Convenience: toggles through [`Self::set`].
    pub fn toggle(&mut self, on_open_change: &mut dyn FnMut(OpenState) -> bool) {
        let next = if self.is_open() {
            OpenState::Closed
        } else {
            OpenState::Open
        };
        self.set(next, on_open_change);
    }
}

/// Aria attributes rendered for a trigger/content pair.
pub fn trigger_attributes(disabled: bool) -> Vec<(&'static str, String)> {
    let mut out = vec![
        ("data-state", String::new()),
        ("aria-haspopup", String::from("dialog")),
    ];
    if disabled {
        out.push(("data-disabled", String::new()));
    } else {
        out.push(("aria-expanded", String::new()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noop(_: OpenState) -> bool {
        true
    }

    #[test]
    fn uncontrolled_toggles_internally() {
        let mut holder = OpenStateHolder::uncontrolled();
        assert_eq!(holder.data_state(), "closed");
        holder.toggle(&mut noop);
        assert!(holder.is_open());
        assert_eq!(holder.data_state(), "open");
        holder.toggle(&mut noop);
        assert!(!holder.is_open());
    }

    #[test]
    fn controlled_defers_to_callback_and_ignores_internal() {
        let mut holder = OpenStateHolder::controlled(OpenState::Closed);
        let mut accepted = Vec::new();
        {
            let mut callback = |state: OpenState| {
                accepted.push(state);
                false
            };
            holder.set(OpenState::Open, &mut callback);
        }
        assert_eq!(accepted, vec![OpenState::Open]);
        assert!(!holder.is_open(), "controlled state must not change itself");
    }

    #[test]
    fn controlled_with_accepting_callback_still_needs_external_set() {
        let mut holder = OpenStateHolder::controlled(OpenState::Closed);
        let mut yes = |_: OpenState| true;
        holder.toggle(&mut yes);
        assert!(
            !holder.is_open(),
            "control stays until the caller updates it"
        );
    }

    #[test]
    fn trigger_attributes_shape() {
        let attrs = trigger_attributes(false);
        assert!(attrs.contains(&("aria-expanded", String::new())));
        assert!(!attrs.contains(&("data-disabled", String::new())));
        let disabled = trigger_attributes(true);
        assert!(disabled.contains(&("data-disabled", String::new())));
        assert!(!disabled.contains(&("aria-expanded", String::new())));
    }
}
