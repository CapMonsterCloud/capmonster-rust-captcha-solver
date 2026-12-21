use capmonstercloud_client::requests::{ImpervaCustomTaskRequest, ImpervaMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions, ProxyInfo, ProxyType};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Imperva (Incapsula) can only be solved with your own proxy
    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    let request = ImpervaCustomTaskRequest::new(
        "https://yourwebsite.com/page-with-imperva",
        ImpervaMetadata::new(
            "_Incapsula_Resource?SWJIYLWA=1234567890abcdef1234567890abcdef",
            "incap_ses_1234_5678901=testSessionValue1234567890abcdef==; visid_incap_5678901=testVisitorValue1234567890abcdef==;",
        ),
        proxy,
    );

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
