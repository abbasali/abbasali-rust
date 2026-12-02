use std::path::Path;

use app::content::Content;

#[test]
fn every_content_file_loads() {
    let content = Content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/content")).unwrap();

    assert!(!content.posts.is_empty());
    assert!(!content.news.is_empty());
    assert!(content.page("teaching").is_some());
    assert!(content.page("speaking").is_some());
    assert_eq!(content.resume["basics"]["name"], "Abbas Ali");
}

#[test]
fn posts_get_their_url_from_the_file_name_and_date() {
    let content = Content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/content")).unwrap();
    let post = content.post("2025", "php-laravel-journey").unwrap();

    assert_eq!(post.url, "/blog/2025/php-laravel-journey/");
    assert!(post.reading_minutes > 1);
}

#[test]
fn news_slugs_drop_the_date_so_old_links_keep_working() {
    let content = Content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/content")).unwrap();

    assert!(content.news.iter().any(|item| item.slug == "website-launch"));
}
