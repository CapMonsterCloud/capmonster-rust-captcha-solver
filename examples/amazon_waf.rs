use capmonstercloud_client::requests::{AmazonChallengeAndCaptcha, AmazonWafRequest};
use capmonstercloud_client::{CapMonsterClient, ClientOptions};

#[tokio::main]
async fn main() -> capmonstercloud_client::Result<()> {
    // The API key is read from the CAPMONSTER_API_KEY environment variable
    let api_key = std::env::var("CAPMONSTER_API_KEY").expect("CAPMONSTER_API_KEY is not set");
    let client = CapMonsterClient::new(ClientOptions::new(api_key))?;

    // Basic example without a proxy
    // CapMonster Cloud uses its own proxies automatically
    let request = AmazonWafRequest::new(
        "https://yourwebsite.com/page-with-aws-waf",
        AmazonChallengeAndCaptcha::new(
            "your-challenge-script-url",
            "your-website-key",
            "your-context",
            "your-iv",
        )
        .with_captcha_script("your-captcha-script-url"),
    )
    // false: get ExistingToken and CaptchaVoucher, true: get Cookies
    .with_cookie_solution(false);

    // Example with your own proxy
    // Uncomment this block if you want to use your own proxy
    /*
    use capmonstercloud_client::{ProxyInfo, ProxyType};

    let proxy =
        ProxyInfo::new(ProxyType::Http, "123.45.67.89", 8080).with_auth("username", "password");

    let request = AmazonWafRequest::new(
        "https://yourwebsite.com/page-with-aws-waf",
        AmazonChallengeAndCaptcha::new(
            "your-challenge-script-url",
            "your-website-key",
            "your-context",
            "your-iv",
        )
        .with_captcha_script("your-captcha-script-url"),
    )
    // false: get ExistingToken and CaptchaVoucher, true: get Cookies
    .with_cookie_solution(false)
    .with_proxy(proxy);
    */

    // Optionally check the balance
    println!("Balance: {}", client.get_balance().await?);

    let solved = client.solve_captcha(&request).await?;
    println!("Solution: {}", solved.solution);
    Ok(())
}
