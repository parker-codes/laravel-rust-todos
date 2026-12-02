use laravel::config::Section;
use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Your own login, read from `.env` so it stays out of the public repository.
#[derive(Debug, Clone, Section)]
pub struct SeedUser {
    #[env("SEED_USER_NAME", default = "Owner")]
    pub name: String,
    #[env("SEED_USER_EMAIL")]
    pub email: Option<String>,
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // These users share a guessable password, so they must never reach a shared environment.
    let env = &laravel::config().app.env;
    if !matches!(env, Environment::Local | Environment::Testing) {
        tracing::warn!(
            env = env.as_str(),
            "skipping the database seeder outside local and testing"
        );
        return Ok(());
    }

    let owner = laravel::config().section::<SeedUser>().clone();

    if let Some(email) = &owner.email {
        seed_user(&owner.name, email).await?;
    } else {
        tracing::warn!("SEED_USER_EMAIL is not set, so your own user was not seeded");
    }

    seed_user("Agent", "agent@example.com").await
}

async fn seed_user(name: &str, email: &str) -> laravel::Result<()> {
    User::first_or_create(
        User::email.eq(email.to_lowercase()),
        create!(User {
            name,
            email_verified_at: laravel::now(),
            password: "password",
            ..
        }),
    )
    .await?;

    Ok(())
}
