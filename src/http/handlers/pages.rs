use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::content;

/// Renders a page from `resources/content/pages` for any path no other route or public file matched...
pub async fn show(request: Request) -> laravel::Result<View> {
    let content = content::current()?;
    let slug = request.path().trim_matches('/');

    let Some(page) = content.page(slug) else {
        laravel::abort!(404);
    };

    head::merge(Head::new().title(&page.title).description(&page.description));

    Ok(view("page", data! { page }))
}
