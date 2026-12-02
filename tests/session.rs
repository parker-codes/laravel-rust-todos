use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/api/session")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str())
        .assert_json_missing_path("password")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/session")
        .json(json!({ "email": user.email, "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/api/session")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_current_user_is_returned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/user")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn guests_get_no_current_user(app: Application) {
    app.get("/api/user").await.assert_ok().assert_json(json!(null));
}

#[laravel::test]
async fn unknown_api_routes_are_not_found(app: Application) {
    app.get("/api/missing").await.assert_not_found();
}
