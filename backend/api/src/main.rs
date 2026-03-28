#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    middling_api::run().await?;
    Ok(())
}
