use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_shows_the_bio_latest_post_and_news(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("home")
        .assert_see("Abbas Ali")
        .assert_see("This site is my first project with it.")
        .assert_see("My Programming Journey")
        .assert_see("New site, built with Laravel Rust");
}

#[laravel::test]
async fn the_blog_lists_posts(app: Application) {
    app.get("/blog/").await.assert_ok().assert_see("My Programming Journey");
}

#[laravel::test]
async fn a_post_renders_its_markdown_and_comments(app: Application) {
    app.get("/blog/2025/php-laravel-journey/")
        .await
        .assert_ok()
        .assert_view_is("posts.show")
        .assert_see_html("<h2")
        .assert_see_html("giscus.app/client.js");
}

#[laravel::test]
async fn a_post_from_the_wrong_year_is_not_found(app: Application) {
    app.get("/blog/2024/php-laravel-journey/").await.assert_not_found();
}

#[laravel::test]
async fn the_news_page_lists_items_newest_first(app: Application) {
    app.get("/news/").await.assert_ok().assert_see_in_order(&[
        "Laratix is live",
        "Laracon India 2026 in Ahmedabad",
        "Started Laravel Nagpur",
    ]);
}

#[laravel::test]
async fn the_cv_renders_from_the_resume(app: Application) {
    app.get("/cv/")
        .await
        .assert_ok()
        .assert_see("Adjunct Professor, School of Computer Science and Engineering")
        .assert_see("Laratix")
        .assert_see("78 meetups so far")
        .assert_see_html("data-print");
}

#[laravel::test]
async fn content_pages_render_from_markdown(app: Application) {
    app.get("/teaching/").await.assert_ok().assert_see("Evalyst");
    app.get("/speaking/")
        .await
        .assert_ok()
        .assert_see("Building an MCP Server Live");
}

#[laravel::test]
async fn unknown_pages_are_not_found(app: Application) {
    app.get("/publications/")
        .await
        .assert_not_found()
        .assert_see("That page isn't here.");
    app.get("/teaching/extra/").await.assert_not_found();
}

#[laravel::test]
async fn public_files_are_served_before_content_pages(app: Application) {
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_see("Sitemap: https://abbasali.net/sitemap.xml");
}

#[laravel::test]
async fn canonical_links_always_point_at_the_real_domain(app: Application) {
    app.get("/teaching/")
        .await
        .assert_see_html(r#"<link rel="canonical" href="https://abbasali.net/teaching/">"#);
}

#[laravel::test]
async fn the_laravel_rust_post_is_published(app: Application) {
    app.get("/blog/2026/rebuilt-with-laravel-rust/")
        .await
        .assert_ok()
        .assert_see("I rebuilt my website with Laravel Rust")
        .assert_see_html(r#"data-repo="abbasali/abbasali-rust""#);
}

#[laravel::test]
async fn the_forge_to_cloud_post_is_published(app: Application) {
    app.get("/blog/2026/forge-to-laravel-cloud/")
        .await
        .assert_ok()
        .assert_see("Migrating a live Laravel application from Forge to Laravel Cloud")
        .assert_see_html(r#"<a href="https://laravel.com/cloud/pricing" rel="sponsored">"#);
}
