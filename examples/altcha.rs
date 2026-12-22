use capmonstercloud_client::requests::{AltchaCustomTaskRequest, AltchaMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Basic example without a proxy
    // CapMonster Cloud uses its own proxies automatically
    let request = AltchaCustomTaskRequest::new(
        "https://yourwebsite.com/page-with-altcha",
        "",
        AltchaMetadata {
            challenge: "your-challenge".into(),
            iterations: "your-iterations".into(),
            salt: "your-salt".into(),
            signature: "your-signature".into(),
        },
    )
    .with_user_agent("userAgentPlaceholder");

    // Example with your own proxy
    // Uncomment this block if you want to use your own proxy
    /*
    use capmonstercloud_client::{ProxyInfo, ProxyType};

    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    let request = AltchaCustomTaskRequest::new(
        "https://yourwebsite.com/page-with-altcha",
        "",
        AltchaMetadata {
            challenge: "your-challenge".into(),
            iterations: "your-iterations".into(),
            salt: "your-salt".into(),
            signature: "your-signature".into(),
        },
    )
    .with_user_agent("userAgentPlaceholder")
    .with_proxy(proxy);
    */

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
