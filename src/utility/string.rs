pub fn is_lower(s: &str) -> bool {
    s.chars().all(|c| c.is_lowercase())
}

pub fn is_upper(s: &str) -> bool {
    s.chars().all(|c| c.is_uppercase())
}

pub fn is_unique(s: &str) -> bool {
    for (i, c) in s.char_indices() {
        let rest = &s[i + c.len_utf8()..];
        if rest.contains(c) {
            return false;
        }
    }

    true
}
