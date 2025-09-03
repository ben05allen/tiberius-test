use anyhow::Result;
use std::env;
use tiberius::{AuthMethod, Config};

pub fn get_connection_config() -> Result<Config> {
    let server = env::var("SQL_SERVER").unwrap();
    let database = env::var("SQL_DATABASE").unwrap();
    let username = env::var("SQL_USERNAME").unwrap();
    let password = env::var("SQL_PASSWORD").unwrap();

    let mut config = Config::new();

    config.host(&server);
    config.port(1433);
    config.database(&database);
    config.authentication(AuthMethod::sql_server(&username, &password));
    config.trust_cert();

    Ok(config)
}
