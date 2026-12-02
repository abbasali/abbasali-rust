use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::content;

const LATEST_POSTS: usize = 3;
const LATEST_NEWS: usize = 6;

pub async fn show() -> laravel::Result<View> {
    let content = content::current()?;

    head::merge(Head::new().exact_title(&content.site.name));

    let posts = &content.posts[..content.posts.len().min(LATEST_POSTS)];
    let news = &content.news[..content.news.len().min(LATEST_NEWS)];

    Ok(view("home", data! { home => &content.home, posts, news }))
}
