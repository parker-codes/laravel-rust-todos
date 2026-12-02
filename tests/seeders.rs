use app::models::User;
use app::seeders;
use laravel::testing::prelude::*;

fn app_with_owner() -> Application {
    app::testing::configure()
        .with_envs([("SEED_USER_NAME", "Owner"), ("SEED_USER_EMAIL", "Owner@Example.com")])
        .create()
}

#[laravel::test(app = app_with_owner)]
async fn the_database_seeder_creates_the_owner_and_agent(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;

    let owner = User::first_where(User::email.eq("owner@example.com")).await?;
    let agent = User::first_where(User::email.eq("agent@example.com")).await?;

    assert_eq!(owner.map(|user| user.name).as_deref(), Some("Owner"));
    assert_eq!(agent.map(|user| user.name).as_deref(), Some("Agent"));
    assert_eq!(User::query().count().await?, 2);

    Ok(())
}
