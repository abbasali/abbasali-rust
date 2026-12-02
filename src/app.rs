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
        .with_middleware(|middleware, config| {
            middleware.trust_hosts(trusted_hosts(&config.app.url));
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

/// The site's own host and its subdomains, plus the Laravel Cloud vanity domain so it keeps working beside abbasali.net...
fn trusted_hosts(app_url: &str) -> Vec<String> {
    let host = app_url
        .split("://")
        .last()
        .unwrap_or(app_url)
        .split(['/', ':'])
        .next()
        .unwrap_or_default();

    vec![host.to_owned(), format!("*.{host}"), "*.laravel.cloud".to_owned()]
}

#[cfg(test)]
mod tests {
    use super::trusted_hosts;

    #[test]
    fn it_trusts_the_app_url_host_its_subdomains_and_laravel_cloud() {
        assert_eq!(
            trusted_hosts("https://abbasali.net"),
            ["abbasali.net", "*.abbasali.net", "*.laravel.cloud"]
        );
        assert_eq!(trusted_hosts("http://localhost:8000")[0], "localhost");
    }
}
