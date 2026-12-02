use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Robots};

use crate::http::middleware::share_site;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_site);
            });
        })
        .with_views(|views, config| {
            views.share("is_production", config.app.env.is_production());
            views.minijinja(|environment| {
                environment.add_function("year", || laravel::now().year());
            });
        })
        .with_head(|head, _| {
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
            head.error(404, Head::new().title("Page not found"));
        })
}

pub fn create() -> Application {
    configure().create()
}
