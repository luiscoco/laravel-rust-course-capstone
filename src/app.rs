use crate::{models::User, routes};
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};
laravel::db::migrations!(fn migrations = "database/migrations");
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
}
pub fn create() -> Application {
    configure().create()
}
