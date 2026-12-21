use capmonstercloud_client::requests::{RecognitionComplexImageTaskRequest, RecognitionMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Proxies are not used for RecognitionComplexImageTaskRequest
    let metadata = RecognitionMetadata::new("bls_3x3").with_task_argument("123");

    let request = RecognitionComplexImageTaskRequest::new(
        vec![
            "your_image_1_base64".to_string(),
            "your_image_2_base64".to_string(),
            "your_image_3_base64".to_string(),
            "your_image_4_base64".to_string(),
            "your_image_5_base64".to_string(),
            "your_image_6_base64".to_string(),
            "your_image_7_base64".to_string(),
            "your_image_8_base64".to_string(),
            "your_image_9_base64".to_string(),
        ],
        metadata,
    );

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
