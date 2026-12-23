mod web;

use std::{error::Error, net::SocketAddr};

use ranklab::sample::recruitment_problem;
use tokio::net::TcpListener;
use web::{AppState, router};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_owned())
        .parse::<u16>()?;
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(address).await?;

    println!("RankLab is running at http://{address}");
    println!("Demo data is synthetic. This is an educational decision-analysis tool.");

    axum::serve(
        listener,
        router(AppState::new(recruitment_problem())),
    )
    .await?;

    Ok(())
}
