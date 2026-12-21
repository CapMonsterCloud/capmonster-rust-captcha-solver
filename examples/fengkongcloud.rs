use capmonstercloud_client::requests::FengkongCloudRequest;
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    let request = FengkongCloudRequest::new(
        "https://yourwebsite.com/page-with-fengkongcloud",
        "your-website-key",
    )
    .with_api_js_url("https://castatic.fengkongcloud.com/pr/vX.X.X/smcp.min.js")
    .with_user_agent("userAgentPlaceholder");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
