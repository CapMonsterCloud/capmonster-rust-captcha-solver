use capmonstercloud_client::requests::{RecognitionComplexImageTaskRequest, RecognitionMetadata};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Proxies are not used for RecognitionComplexImageTaskRequest
    let metadata = RecognitionMetadata::new("poizon_3x2");

    // Exactly seven images: the word image, then grid cells 1-6 (left to right, top to bottom,
    // the empty cell included)
    let images = vec![
        "word_image_base64".to_string(),
        "cell_1_base64".to_string(),
        "cell_2_base64".to_string(),
        "cell_3_base64".to_string(),
        "cell_4_base64".to_string(),
        "cell_5_base64".to_string(),
        "cell_6_base64".to_string(),
    ];

    let request = RecognitionComplexImageTaskRequest::new(images, metadata);

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    // The solution holds `answer` (the number of the matching cell, 1-6)
    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
