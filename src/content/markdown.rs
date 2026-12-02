use std::sync::OnceLock;

use comrak::Options;
use comrak::options::Plugins;
use comrak::plugins::syntect::{SyntectAdapter, SyntectAdapterBuilder};

const WORDS_PER_MINUTE: usize = 200;

/// Renders trusted Markdown from the content directory, with code blocks highlighted by CSS classes...
pub fn render(markdown: &str) -> String {
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(highlighter());

    comrak::markdown_to_html_with_plugins(markdown, &options(), &plugins)
}

/// Splits `---` delimited YAML front matter from the Markdown body that follows it.
pub fn split_front_matter(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("---")?.trim_start_matches(['\r', ' ']);
    let rest = rest.strip_prefix('\n')?;

    let end = rest.find("\n---")?;
    let matter = &rest[..end];
    let body = rest[end + 4..]
        .trim_start_matches(['-', '\r', ' '])
        .trim_start_matches('\n');

    Some((matter, body))
}

pub fn reading_minutes(markdown: &str) -> usize {
    markdown.split_whitespace().count().div_ceil(WORDS_PER_MINUTE).max(1)
}

fn options() -> Options<'static> {
    let mut options = Options::default();

    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.header_id_prefix = Some(String::new());
    options.render.r#unsafe = true;

    options
}

fn highlighter() -> &'static SyntectAdapter {
    static ADAPTER: OnceLock<SyntectAdapter> = OnceLock::new();

    ADAPTER.get_or_init(|| SyntectAdapterBuilder::new().css_with_class_prefix("hl-").build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_splits_front_matter_from_the_body() {
        let (matter, body) = split_front_matter("---\ntitle: Hello\n---\n\nBody text").unwrap();

        assert_eq!(matter, "title: Hello");
        assert_eq!(body, "Body text");
    }

    #[test]
    fn files_without_front_matter_are_rejected() {
        assert!(split_front_matter("# Just a heading").is_none());
    }

    #[test]
    fn code_blocks_are_highlighted_with_classes() {
        let html = render("```rust\nfn main() {}\n```");

        assert!(html.contains("hl-"));
        assert!(!html.contains("style="));
    }

    #[test]
    fn reading_time_rounds_up_to_whole_minutes() {
        assert_eq!(reading_minutes("one two three"), 1);
        assert_eq!(reading_minutes(&"word ".repeat(401)), 3);
    }
}
