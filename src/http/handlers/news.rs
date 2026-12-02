use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::content;

pub async fn index() -> laravel::Result<View> {
    let content = content::current()?;

    head::merge(
        Head::new()
            .title("News")
            .description("Meetups, conferences and other things I've been up to."),
    );

    Ok(view("news.index", data! { news => &content.news }))
}
