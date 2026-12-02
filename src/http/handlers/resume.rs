use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::content;

pub async fn show() -> laravel::Result<View> {
    let content = content::current()?;

    head::merge(
        Head::new()
            .title("CV")
            .description("My work at Ranium Systems, teaching, community work with Laracon India and Laravel Nagpur, and the products I've built."),
    );

    Ok(view("resume", data! { resume => &content.resume }))
}
