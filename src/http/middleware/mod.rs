use laravel::head::{self, Feed, Head, OgImage, OgType, TwitterCard};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::content;

/// Shares the site's settings with every view and sets the head metadata pages start from...
#[middleware]
pub async fn share_site(request: Request, next: Next) -> laravel::Result<Response> {
    let content = content::current()?;
    let site = &content.site;

    laravel::view::share("site", site);
    laravel::view::share("current_path", request.path());

    // The canonical URL always names abbasali.net, so the Laravel Cloud vanity domain isn't indexed as a copy...
    head::merge(
        Head::new()
            .description(&site.description)
            .canonical_url(format!("{}{}", site.url, request.path()))
            .og_type(OgType::Website)
            .og_site_name(&site.name)
            .og_image(OgImage::new(format!("{}{}", site.url, site.avatar)).alt(&site.name))
            .twitter_card(TwitterCard::Summary)
            .feed(Feed::rss("/feed.xml").title(format!("{} · Blog", site.name))),
    );

    let response = next.run(request).await;

    if response.status().is_success() && !laravel::config().app.debug {
        return Ok(response.with_header("cache-control", "public, max-age=300"));
    }

    Ok(response)
}
