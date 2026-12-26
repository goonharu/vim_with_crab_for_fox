// lib.rs = the front door of our Rust code.
//
// Everything JavaScript is allowed to call lives here.

// Bring in the wasm-bindgen tools, the translator between Rust and JavaScript.
use wasm_bindgen::prelude::*;

// #[wasm_bindgen] = put this function on the menu for JavaScript.
// Without it, JavaScript can't see the function at all.
//
// site: &str    -> the website's name, like "github.com". We only read it.
// String        -> we build brand new text and hand it over, so we return
//                  an owned String instead of a borrowed &str.
#[wasm_bindgen]
pub fn greeting(site: &str) -> String {
    // YOUR TURN (1 of 3): build the text "Crabfox is awake on github.com",
    // using whatever `site` is instead of always github.com.
    format!("Crabfox is awake on {site}")
}

// This answers one question:
// "The user pressed this key. How far should the page scroll?"

// key: &str     -> we only LOOK at the key's name, so we borrow it.
// Option<i32>   -> the answer is either Some(pixels) or None.
//                  None means "not our key, let the website have it".
//
// Browsers measure scrolling from the top of the page, so:
//   a positive number moves DOWN, a negative number moves UP.
//
// The rules:
//   "j"           -> scroll down 60 pixels
//   "k"           -> scroll up 60 pixels
//   anything else -> not our key
//
// YOUR TURN (2 of 3): JavaScript can't see this function yet.
// Add one line right above `pub fn` to put it on the menu.
// Example: look at the line right above `pub fn greeting`.
#[wasm_bindgen]
pub fn scroll_amount(key: &str) -> Option<i32> {
    match key {
        "j" => Some(60),
        "k" => Some(-60),
        _ => None,
    }
}

// #[cfg(test)] = only compile this part when running `cargo test`.
// It never ends up inside the real extension.
#[cfg(test)]
mod tests {
    // Bring scroll_amount in from the code above.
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

    // Shift+j arrives as a capital "J". Later we want J to switch tabs,
    // so it must NOT scroll.
    #[test]
    fn capital_j_is_a_different_key() {
        assert_eq!(scroll_amount("J"), None);
    }
}
