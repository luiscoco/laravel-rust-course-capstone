use laravel::prelude::*;
pub fn routes(route: &mut Router) {
    route.get("/", crate::studio::index);
}
