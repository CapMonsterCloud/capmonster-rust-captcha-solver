use capmonstercloud_client::requests::{
    RecaptchaComplexImageTaskRequest, RecaptchaGrid, RecaptchaMetadata,
};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Proxies are not used for RecaptchaComplexImageTaskRequest
    // Replace the task text and the image URL with your own values
    let request = RecaptchaComplexImageTaskRequest::from_url(
        "your-image-url",
        RecaptchaMetadata::from_task(
            RecaptchaGrid::ThreeByThree,
            "Select all squares with mountains or hills",
        ),
    )
    .with_website_url("https://yourwebsite.com/page-with-recaptcha");

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
