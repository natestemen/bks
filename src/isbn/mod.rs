pub mod google_books;
pub mod open_library;

#[derive(Debug, Clone, Default)]
pub struct BookMetadata {
    pub title: Option<String>,
    pub authors: Option<String>,
    pub cover_image_url: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,
    pub page_count: Option<i64>,
    pub published_year: Option<i64>,
}

/// Tries Open Library first (no API key, decent coverage), then falls back
/// to Google Books for ISBNs Open Library doesn't have.
pub async fn lookup(client: &reqwest::Client, isbn: &str) -> Option<BookMetadata> {
    if let Some(metadata) = open_library::lookup(client, isbn).await {
        return Some(metadata);
    }
    google_books::lookup(client, isbn).await
}

/// Normalizes any reasonable ISBN-10 or ISBN-13 input (with hyphens, spaces,
/// or a lowercase 'x' check digit) into a canonical 13-digit form, converting
/// ISBN-10 to ISBN-13 so the same book can't be stored twice under two
/// different formats. Returns `None` if the input isn't shaped like an ISBN.
pub fn normalize(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    match cleaned.len() {
        13 if cleaned.chars().all(|c| c.is_ascii_digit()) => Some(cleaned),
        10 if is_isbn10_shaped(&cleaned) => Some(isbn10_to_isbn13(&cleaned)),
        _ => None,
    }
}

fn is_isbn10_shaped(s: &str) -> bool {
    s[..9].chars().all(|c| c.is_ascii_digit())
        && matches!(s.chars().last(), Some(c) if c.is_ascii_digit() || c == 'X')
}

fn isbn10_to_isbn13(isbn10: &str) -> String {
    let base = format!("978{}", &isbn10[..9]);
    let check = isbn13_check_digit(&base);
    format!("{base}{check}")
}

fn isbn13_check_digit(base12: &str) -> u32 {
    let sum: u32 = base12
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let d = c.to_digit(10).unwrap_or(0);
            if i % 2 == 0 { d } else { d * 3 }
        })
        .sum();
    (10 - (sum % 10)) % 10
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn strips_hyphens_from_isbn13() {
        assert_eq!(normalize("978-0-13-235088-4"), Some("9780132350884".to_string()));
    }

    #[test]
    fn strips_spaces_and_uppercases() {
        assert_eq!(normalize(" 978 0132350884 "), Some("9780132350884".to_string()));
    }

    #[test]
    fn converts_isbn10_to_isbn13() {
        // Wikipedia's canonical ISBN-10/ISBN-13 example pair.
        assert_eq!(normalize("0-306-40615-2"), Some("9780306406157".to_string()));
    }

    #[test]
    fn accepts_lowercase_x_check_digit() {
        let normalized = normalize("080442957x").expect("should normalize");
        assert_eq!(normalized.len(), 13);
        assert!(normalized.starts_with("978"));
    }

    #[test]
    fn rejects_garbage_input() {
        assert_eq!(normalize("not-an-isbn"), None);
    }
}
