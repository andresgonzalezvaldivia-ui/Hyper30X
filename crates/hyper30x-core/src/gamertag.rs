//! The player's name as Hyper30X hands it to a title in place of a
//! gamertag: chosen in Big Picture's profile, passed to the Hyper engine in
//! `HYPER30X_GAMERTAG`.

/// The longest name, in characters (an Xbox gamertag's own limit).
pub const MAX_CHARS: usize = 15;

/// `text` without the spaces around it, if it is a valid name: 1 to
/// [`MAX_CHARS`] characters, each a letter, a digit or a space (accents and
/// ñ included).
pub fn valid(text: &str) -> Option<String> {
    let text = text.trim();
    let count = text.chars().count();
    ((1..=MAX_CHARS).contains(&count) && text.chars().all(|c| c.is_alphanumeric() || c == ' '))
        .then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_1_to_15_letters_digits_or_spaces() {
        assert_eq!(valid("  Jugador "), Some("Jugador".into()));
        assert_eq!(valid("Ñandú 2"), Some("Ñandú 2".into()));
        assert_eq!(valid(""), None);
        assert_eq!(valid("   "), None);
        assert_eq!(valid(&"a".repeat(16)), None);
        assert_eq!(valid(&"ñ".repeat(15)), Some("ñ".repeat(15)));
        assert_eq!(valid("x@y"), None);
    }
}
