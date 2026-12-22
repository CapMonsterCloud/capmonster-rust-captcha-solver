use capmonstercloud_client::requests::{
    DataDomeCustomTaskRequest, DataDomeMetadata, DataDomeVersion,
};
use capmonstercloud_client::{CapMonsterClient, ClientOptions, ProxyInfo, ProxyType};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // DataDome can only be solved with your own proxy
    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    let request = DataDomeCustomTaskRequest::new(
        "https://yourwebsite.com/page-with-datadome",
        DataDomeMetadata::new("your-captcha-url", "your-datadome-cookie")
            .with_datadome_version(DataDomeVersion::New),
        proxy,
    )
    .with_user_agent("userAgentPlaceholder");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
