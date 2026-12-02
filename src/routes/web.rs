use laravel::prelude::*;

use crate::http::handlers::spa;
use crate::routes::api;

pub fn routes(route: &mut Router) {
    // The API lives in the web group so the SvelteKit app can use session auth and CSRF protection.
    route.prefix("/api").group(api::routes);

    route.fallback(spa::show);
}
