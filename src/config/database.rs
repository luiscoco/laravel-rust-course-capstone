use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel")
                .idle_timeout(30.seconds())
                .max_lifetime(4.minutes()),
        )
        .apply_env(env);

    database
}
