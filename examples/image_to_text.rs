use capmonstercloud_client::requests::{ImageToTextRequest, TextModule};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Path to the captcha image file
    let image_bytes = std::fs::read("image.png").expect("cannot read the image");

    // Proxies are not used for ImageToTextRequest
    let request = ImageToTextRequest::new(image_bytes)
        // Optionally specify additional parameters
        .with_module_name(TextModule::Yandex)
        .with_threshold(80)
        .with_case(true)
        .with_numeric(false)
        .with_math(false);

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
