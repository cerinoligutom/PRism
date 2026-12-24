//! Checks for GitHub owner and repository names in links and tracking.

fn valid_length(value: &str) -> bool {
    (1..=100).contains(&value.chars().count())
}

/// Letters, digits, `-` and `_`, 1 to 100 characters.
pub fn valid_owner(value: &str) -> bool {
    valid_length(value)
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

/// Letters, digits, `-`, `_` and `.`, 1 to 100 characters, but not `.` or
/// `..`.
pub fn valid_repository_name(value: &str) -> bool {
    value != "."
        && value != ".."
        && valid_length(value)
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_owner_allows_letters_digits_hyphens_and_underscores() {
        for value in ["ada", "ada_acme", "-old-", "a--b", "A1_b-2"] {
            assert!(valid_owner(value), "{value}");
        }
        for value in ["", "a b", "a/b", "a.b", "caf\u{e9}", &"a".repeat(101)] {
            assert!(!valid_owner(value), "{value}");
        }
        assert!(valid_owner(&"a".repeat(100)));
    }

    #[test]
    fn a_repository_name_also_allows_dots_but_not_a_bare_dot() {
        for value in [
            "web",
            "web.js",
            ".github",
            "node-v0.x-archive",
            "my_repo-2",
            "..hidden",
            &"r".repeat(100),
        ] {
            assert!(valid_repository_name(value), "{value}");
        }
        for value in [
            "",
            ".",
            "..",
            "web app",
            "web/app",
            "caf\u{e9}",
            &"r".repeat(101),
        ] {
            assert!(!valid_repository_name(value), "{value}");
        }
    }
}
