# radix-guru

**Radix UI-style headless state primitives for Rust** — controlled/uncontrolled open-state holders (Dialog, Popover, Tooltip, DropdownMenu), roving tab index for Tabs and ToggleGroup with wrap-around and disabled skipping, tri-state checkboxes, and Select open/highlight navigation — with the `data-state`/`aria-*` attribute strings Radix renders. Zero dependencies.

## Install

```toml
[dependencies]
radix-guru = "0.1"
```

The crate has no dependencies.

## Open state

```rust
use radix_guru::{OpenState, OpenStateHolder};

let mut dialog = OpenStateHolder::uncontrolled();
dialog.toggle(&mut |_| true);
assert_eq!(dialog.data_state(), "open");

let mut popover = OpenStateHolder::controlled(OpenState::Closed);
popover.toggle(&mut |next| { /* notify the caller */ true });
assert_eq!(popover.data_state(), "closed"); // control stays external
```

A controlled holder never changes itself; it forwards intent to the callback, exactly like the Radix controlled/uncontrolled contract.

## Roving index

```rust
use radix_guru::RovingIndex;

let mut tabs = RovingIndex::new(&["home", "profile", "settings"]).with_disabled("profile");
tabs.move_next();
assert_eq!(tabs.active(), "settings"); // disabled skipped, wrap-around
assert_eq!(tabs.data_state_of("settings"), "active");
```

`select` ignores disabled values; `data_state_of`/`aria_selected_of` render the attribute strings.

## Checkbox and Select

`CheckState` cycles unchecked → checked with `indeterminate` resolving to checked and reporting `aria-checked="mixed"`. `Select` tracks open state plus a highlighted option with wrap-around and `aria-activedescendant` output.

## What is verified

Unit tests cover both holder modes, attribute shapes, wrap-around navigation, disabled skipping (including the all-disabled edge), the checkbox cycle and select navigation.
