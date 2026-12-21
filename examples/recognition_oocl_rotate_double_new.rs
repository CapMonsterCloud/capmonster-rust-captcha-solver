use capmonstercloud_client::requests::{RecognitionComplexImageTaskRequest, RecognitionMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Proxies are not used for RecognitionComplexImageTaskRequest
    let metadata = RecognitionMetadata::new("oocl_rotate_double_new");

    let request = RecognitionComplexImageTaskRequest::new(
        vec![
            "background_base64".to_string(),
            "ring_base64".to_string(),
            "circle_base64".to_string(),
        ],
        metadata,
    );

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
