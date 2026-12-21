use capmonstercloud_client::requests::ArCaptchaRequest;
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    let request = ArCaptchaRequest::new(
        "https://yourwebsite.com/page-with-arcaptcha",
        "your-website-key",
    )
    .with_is_invisible(false)
    .with_user_agent("userAgentPlaceholder");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
