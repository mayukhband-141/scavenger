use regex::Regex;
use std::sync::OnceLock;

static SEPARATOR_REGEX: OnceLock<Regex> = OnceLock::new();

fn get_separator_regex() -> &'static Regex {
    SEPARATOR_REGEX.get_or_init(|| Regex::new(r"[\s\-_]+").unwrap())
}

pub fn normalize_code(raw: &str, policy: &str) -> String {
    let trimmed = raw.trim();

    match policy {
        "PRESERVE" => trimmed.to_string(),
        _ => {
            // Default: UPPER_ONLY
            let upper = trimmed.to_uppercase();
            let no_separators = get_separator_regex().replace_all(&upper, "");
            no_separators.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize() {
        assert_eq!(
            normalize_code("  GENSHIN-GIFT-123  ", "UPPER_ONLY"),
            "GENSHINGIFT123"
        );
        assert_eq!(
            normalize_code("honkai_star_rail", "UPPER_ONLY"),
            "HONKAISTARRAIL"
        );
        assert_eq!(
            normalize_code("Code With Spaces", "UPPER_ONLY"),
            "CODEWITHSPACES"
        );
        assert_eq!(normalize_code("WuWa_Code_123", "PRESERVE"), "WuWa_Code_123");
    }
}
