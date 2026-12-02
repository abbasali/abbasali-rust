use laravel::prelude::*;

use crate::http::handlers::{feed, home, news, pages, posts, resume, sitemap};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/blog/", posts::index);
    route.get("/blog/{year}/{slug}/", posts::show);
    route.get("/news/", news::index);
    route.get("/cv/", resume::show);
    route.get("/feed.xml", feed::show);
    route.get("/sitemap.xml", sitemap::show);

    old_site_redirects(route);

    route.fallback(pages::show);
}

/// Keeps links to the old Jekyll site working...
fn old_site_redirects(route: &mut Router) {
    route.permanent_redirect("/blog/{year}/", "/blog/");
    route.permanent_redirect("/blog/tag/{*rest}", "/blog/");
    route.permanent_redirect("/blog/category/{*rest}", "/blog/");
    route.permanent_redirect("/news/{slug}/", "/news/#{slug}");
    route.permanent_redirect("/books/", "/");
}
