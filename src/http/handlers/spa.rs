use laravel::http::{File, Method};
use laravel::prelude::*;

/// Serves the SvelteKit app for any page URL so its client-side router can take over.
pub async fn show(request: Request) -> laravel::Result<File> {
    let method = request.method();
    let path = request.path();

    // A missing hashed asset must 404, or a stale page gets HTML for its JS and renders blank.
    if (method != Method::GET && method != Method::HEAD) || is_under(path, "/api") || is_under(path, "/_app") {
        return Err(laravel::abort(404));
    }

    let entry = laravel::config().app.public_path("200.html");

    if !tokio::fs::try_exists(&entry).await.unwrap_or(false) {
        tracing::error!(path = %entry.display(), "the SvelteKit app isn't built; run `npm run build`");
        return Err(laravel::abort(404));
    }

    // Revalidate on every load so a deploy's new asset hashes are picked up.
    Ok(File::new(entry).with_header("cache-control", "no-cache"))
}

fn is_under(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
