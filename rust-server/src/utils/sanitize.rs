/// Sanitizes a filename to make it safe for storage.
/// Returns `None` if nothing usable is left.
pub fn sanitize_filename(filename: &str) -> Option<String> {
    let basename = filename.rsplit(['/', '\\']).next().unwrap_or_default();
    let clean = sanitize_filename::sanitize(basename);
    // Leading dots would hide the file
    let clean = clean.trim_start_matches('.');
    (!clean.is_empty()).then(|| clean.to_string())
}

#[cfg(test)]
mod tests {
    use super::sanitize_filename;

    #[test]
    fn rejects_empty_and_dot_names() {
        for name in ["", ".", "..", "a/.."] {
            assert_eq!(sanitize_filename(name), None, "{:?}", name);
        }
    }

    #[test]
    fn strips_folders_and_leading_dots() {
        assert_eq!(sanitize_filename("../../x.txt").as_deref(), Some("x.txt"));
        assert_eq!(sanitize_filename(".env").as_deref(), Some("env"));
    }
}
