use laravel::prelude::*;
use laravel::view::View;

use crate::content;

pub async fn show() -> laravel::Result<View> {
    let content = content::current()?;

    Ok(
        view("sitemap", data! { posts => &content.posts, pages => &content.pages })
            .with_header("content-type", "application/xml; charset=utf-8"),
    )
}
