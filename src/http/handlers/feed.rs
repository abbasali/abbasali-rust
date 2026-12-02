use laravel::prelude::*;
use laravel::view::View;

use crate::content;

pub async fn show() -> laravel::Result<View> {
    let content = content::current()?;

    Ok(view("feed", data! { posts => &content.posts })
        .with_header("content-type", "application/rss+xml; charset=utf-8"))
}
