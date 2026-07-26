use projectx::{BarUnit, Firm, GetBarsParams, ProjectXBuilder};
use chrono::{DateTime, Local};
use chrono::prelude::*;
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

    let contracts = projectx.get_contracts().await.unwrap();
    println!("Total available: {:?}", contracts.len());

    let contract = projectx.get_contract("CON.F.US.ENQ.U26").await.unwrap();
    println!("Contract: {:?}", contract);

    let search_results = projectx.search_contracts("NQ").await.unwrap();
    println!("Search results: {:?}", search_results);

    let bars = contract
        .get_bars(
            &projectx,
            GetBarsParams::new(
                "2026-07-23T00:00:00Z",
                "2026-07-26T21:00:00Z",
                BarUnit::Minute,
                1,
                15,
                true
            ),
        )
        .await
        .unwrap();
    for bar in bars {
        println!("Bar: {:?}", bar);
    }
}
