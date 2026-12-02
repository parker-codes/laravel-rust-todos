use laravel::testing::prelude::*;

#[laravel::test]
async fn missing_app_assets_are_not_served_the_page(app: Application) {
    app.get("/_app/immutable/missing.js").await.assert_not_found();
}

#[laravel::test]
async fn unknown_api_routes_are_not_served_the_page(app: Application) {
    app.get("/api/missing").await.assert_not_found();
}
