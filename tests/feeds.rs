use laravel::testing::prelude::*;

#[laravel::test]
async fn the_rss_feed_lists_posts(app: Application) {
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/rss+xml; charset=utf-8")
        .assert_see_html("<title>My Programming Journey</title>")
        .assert_see_html("https://abbasali.net/blog/2025/php-laravel-journey/");
}

#[laravel::test]
async fn the_sitemap_lists_pages_and_posts(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see_html("https://abbasali.net/teaching/")
        .assert_see_html("https://abbasali.net/blog/2025/php-laravel-journey/");
}
