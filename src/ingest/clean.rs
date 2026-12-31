use regex::Regex;
use std::sync::LazyLock;

static UI_TAGS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)</?(?:box|row|col|grid|grid-item|caption|text|title|card|divider|spacer|icon|badge|list|list-item|carousel|carousel-item|table-row|table-cell|AsyncImage|AsyncImageGroup|Entity|Cite|MemoryCite|FollowUp|Link|WritingBlock)\b(?:[^>"']|"[^"]*"|'[^']*')*>"#
    ).unwrap()
});

static EXCESS_NEWLINES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\n{3,}").unwrap()
});

pub fn clean_text(text: &str) -> String {
    let mut result = String::new();
    let mut in_code = false;

    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            result.push_str(line);
            continue;
        }

        if in_code {
            result.push_str(line);
        } else {
            result.push_str(&UI_TAGS.replace_all(line, ""));
        }
    }

    EXCESS_NEWLINES
        .replace_all(&result, "\n\n")
        .trim()
        .to_owned()
}
