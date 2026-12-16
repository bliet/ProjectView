/// Whether a project name matches the filter text: a case-insensitive
/// substring match. Surrounding whitespace in the filter is ignored, and an
/// empty filter matches everything.
pub fn matches_filter(name: &str, filter: &str) -> bool {
    let filter = filter.trim();
    filter.is_empty() || name.to_lowercase().contains(&filter.to_lowercase())
}
