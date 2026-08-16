use slacko::{AuthConfig, SlackClient, client};
use std::env;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    // dotenv().ok();
    dotenv::dotenv().ok();
    let api_key = env::var("SLACK_API")?;
    let client = SlackClient::new(AuthConfig::oauth(api_key))?;

    client.chat().post_message("#xtramind","Hello from rust").await?;

    Ok(())
}