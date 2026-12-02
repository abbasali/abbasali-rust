use laravel::testing::prelude::*;

#[laravel::test]
async fn old_jekyll_listing_pages_redirect_to_the_blog(app: Application) {
    app.get("/blog/2025/")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains("/blog/");
    app.get("/blog/tag/laravel/")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains("/blog/");
    app.get("/blog/category/career/")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains("/blog/");
}

#[laravel::test]
async fn old_news_pages_redirect_to_their_item(app: Application) {
    app.get("/news/website-launch/")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains("/news/#website-launch");
}

#[laravel::test]
async fn the_dropped_bookshelf_redirects_home(app: Application) {
    app.get("/books/").await.assert_moved_permanently();
}
