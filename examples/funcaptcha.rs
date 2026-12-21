use capmonstercloud_client::requests::FuncaptchaRequest;
use capmonstercloud_client::{CapMonsterClient, ClientOptions, ProxyInfo, ProxyType};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // FunCaptcha can only be solved with your own proxy
    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    let request = FuncaptchaRequest::new(
        "https://yourwebsite.com/page-with-funcaptcha",
        "your-website-public-key",
        proxy,
    )
    .with_funcaptcha_api_js_subdomain("your-funcaptcha-api-subdomain")
    .with_data(r#"{"blob":"your-blob-value"}"#)
    .with_user_agent("userAgentPlaceholder");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
