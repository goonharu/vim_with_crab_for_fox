// The functions JavaScript can call. extension/content.js uses them.

use wasm_bindgen::prelude::*;

mod keymap;
use keymap::{Action, Direction, action_for};

// Message shown when Crabfox starts on a page.
#[wasm_bindgen]
pub fn greeting(site: &str) -> String {
    format!("Crabfox is awake on {site}")
}

// How many pixels to scroll for this key: positive is down, negative is up.
// None (undefined in JavaScript) means the key doesn't scroll.
#[wasm_bindgen]
pub fn scroll_amount(key: &str) -> Option<i32> {
    match action_for(key) {
        Some(Action::Move(Direction::Down)) => Some(60),
        Some(Action::Move(Direction::Up)) => Some(-60),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_names_the_site() {
        assert_eq!(greeting("github.com"), "Crabfox is awake on github.com");
        assert_eq!(greeting("muic.io"), "Crabfox is awake on muic.io");
    }

    #[test]
    fn j_scrolls_down() {
        assert_eq!(scroll_amount("j"), Some(60));
    }

    #[test]
    fn k_scrolls_up() {
        assert_eq!(scroll_amount("k"), Some(-60));
    }

    #[test]
    fn other_keys_do_nothing() {
        assert_eq!(scroll_amount("x"), None);
    }

    // J is for switching tabs, so it must not scroll.
    #[test]
    fn capital_j_is_a_different_key() {
        assert_eq!(scroll_amount("J"), None);
    }
}
