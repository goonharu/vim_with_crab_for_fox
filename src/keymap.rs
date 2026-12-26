// Decides what a key press means. No browser code in here, so it can be
// tested with plain `cargo test`. Carrying out the Action happens elsewhere.

// Ways to move inside a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// Everything Crabfox can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    Back,
    Forward,
    PreviousTab,
    NextTab,
}

// Lowercase moves inside the page, Shift moves between pages.
// None means the key isn't ours and should go to the website.
pub fn action_for(key: &str) -> Option<Action> {
    match key {
        "H" => Some(Action::Back),
        "J" => Some(Action::PreviousTab),
        "K" => Some(Action::NextTab),
        "L" => Some(Action::Forward),
        "h" => Some(Action::Move(Direction::Left)),
        "j" => Some(Action::Move(Direction::Down)),
        "k" => Some(Action::Move(Direction::Up)),
        "l" => Some(Action::Move(Direction::Right)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercase_moves_inside_the_page() {
        assert_eq!(action_for("h"), Some(Action::Move(Direction::Left)));
        assert_eq!(action_for("j"), Some(Action::Move(Direction::Down)));
        assert_eq!(action_for("k"), Some(Action::Move(Direction::Up)));
        assert_eq!(action_for("l"), Some(Action::Move(Direction::Right)));
    }

    #[test]
    fn shift_moves_between_pages() {
        assert_eq!(action_for("H"), Some(Action::Back));
        assert_eq!(action_for("J"), Some(Action::PreviousTab));
        assert_eq!(action_for("K"), Some(Action::NextTab));
        assert_eq!(action_for("L"), Some(Action::Forward));
    }

    #[test]
    fn other_keys_are_not_ours() {
        assert_eq!(action_for("x"), None);
        assert_eq!(action_for("Enter"), None);
    }
}
