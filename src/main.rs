pub mod connection;
pub mod models;

use anyhow::Result;
use dotenv::dotenv;
use tiberius::Client;
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use connection::get_connection_config;
use models::xero_user::XeroUser;

async fn fetch_xero_users(client: &mut Client<Compat<TcpStream>>) -> Result<Vec<XeroUser>> {
    let query = "
        SELECT UserID
        ,GlobalUserID
        ,EmailAddress
        ,FirstName
        ,LastName
        ,IsSubscriber
        ,OrganisationRole
        ,UpdatedDateUTC
        FROM xero_users
";

    let stream = client.query(query, &[]).await?;
    let rows = stream.into_first_result().await?;

    let mut xero_users = Vec::new();
    for row in rows {
        match XeroUser::from_row(&row) {
            Ok(xero_user) => xero_users.push(xero_user),
            Err(e) => eprintln!("Error parsing row: {}", e),
        }
    }

    Ok(xero_users)
}

async fn connect_to_database() -> Result<Client<Compat<TcpStream>>> {
    let config = get_connection_config()?;

    println!("Connecting to Azure SQL database");
    let tcp = TcpStream::connect(config.get_addr()).await?;
    tcp.set_nodelay(true)?;

    let client = Client::connect(config, tcp.compat_write()).await?;
    println!("Successfully Connected");

    Ok(client)
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("Azure SQL + Xero Demo");

    match dotenv() {
        Ok(_) => println!("Loading credentials from .env file"),
        Err(_) => println!("No .env file found, using system environment"),
    }

    let mut client = connect_to_database().await?;

    println!("\nAll Xero Users");
    println!("==============");

    let all_xero_users = fetch_xero_users(&mut client).await?;
    for xero_user in &all_xero_users {
        println!(
            "{} {} {}",
            xero_user.user_id, xero_user.last_name, xero_user.organisation_role,
        )
    }

    Ok(())
}
