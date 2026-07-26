use projectx::{Firm, ProjectXBuilder, ProjectXError};
extern crate dotenv;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let api_username = dotenv::var("API_USERNAME").expect("API_USERNAME must be set in .env");
    let api_key = dotenv::var("API_KEY").expect("API_KEY must be set in .env");
    println!("API_USERNAME: {}", api_username);
    println!("API_KEY: {}", api_key);
    let mut projectx = ProjectXBuilder::new()
        .firm(Firm::TopstepX)
        .username(&api_username)
        .api_key(&api_key)
        .live(false)
        .build();

    match projectx.authenticate().await {
        Ok(_) => println!("Authentication successful"),
        Err(e) => {
            eprintln!("Authentication failed: {:?}", e);
            return;
        }
    }

    let last_authenticated = projectx.get_last_authenticated();
    println!("Last authenticated: {:?}", last_authenticated);
    let api_urls = projectx.get_api_urls();
    println!("API URLs: {:?}", api_urls);

    let accounts = projectx.get_accounts(true).await;
    match accounts {
        Ok(accounts) => println!("Accounts: {:?}", accounts),
        Err(e) => eprintln!("Failed to get accounts: {:?}", e),
    }

    let contracts = projectx.get_contracts().await;
    match contracts {
        Ok(contracts) => println!("Contracts: {:?}", contracts),
        Err(e) => eprintln!("Failed to get contracts: {:?}", e),
    }
}