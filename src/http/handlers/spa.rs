use laravel::http::{File, Method};
use laravel::prelude::*;

/// Serves the SvelteKit app for any page URL so its client-side router can take over.
pub async fn show(request: Request) -> laravel::Result<File> {
    if request.method() != Method::GET || request.path() == "/api" || request.path().starts_with("/api/") {
        return Err(laravel::abort(404));
    }

    Ok(File::new("public/200.html"))
}
