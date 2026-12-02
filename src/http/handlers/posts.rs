use laravel::head::{self, Head, OgType};
use laravel::prelude::*;
use laravel::view::View;

use crate::content;

pub async fn index() -> laravel::Result<View> {
    let content = content::current()?;

    head::merge(
        Head::new()
            .title("Blog")
            .description("Notes on Laravel, Rust, running a company and the community."),
    );

    Ok(view("posts.index", data! { posts => &content.posts }))
}

pub async fn show(Params((year, slug)): Params<(String, String)>) -> laravel::Result<View> {
    let content = content::current()?;

    let Some(post) = content.post(&year, &slug) else {
        laravel::abort!(404);
    };

    head::merge(
        Head::new()
            .title(&post.title)
            .description(&post.description)
            .og_type(OgType::Article),
    );

    Ok(view("posts.show", data! { post }))
}
