mod features;
mod infrastructure;
mod presentation;
mod shared;
mod startup;

use crate::startup::bootstrap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    bootstrap().await
}
