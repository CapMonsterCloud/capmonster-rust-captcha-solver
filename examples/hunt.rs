use capmonstercloud_client::requests::{HuntCustomTaskRequest, HuntMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions, ProxyInfo, ProxyType};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // HUNT can only be solved with your own proxy
    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    // Fingerprint generation (X-HD): only the api.js URL is sent
    let metadata =
        HuntMetadata::fingerprint("https://yourwebsite.com/hd-api/external/apps/<app-hash>/api.js");

    let request =
        HuntCustomTaskRequest::new("https://yourwebsite.com/page-with-hunt", metadata, proxy)
            .with_user_agent("userAgentPlaceholder");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
