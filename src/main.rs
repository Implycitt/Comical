pub mod login;
pub mod scrape;
pub mod utils;

use chromiumoxide::{Browser, BrowserConfig};
use dotenvy::dotenv_override;
use futures::StreamExt;
use std::{env, fs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenv_override();

    let email = env::var("EMAIL")?;
    let ck_pass = env::var("COMICSKINGDOM_PASSWORD")?;
    let gc_pass = env::var("GOCOMICS_PASSWORD")?;

    let profile_dir = env::temp_dir().join("comical_chrome_profile");
    let _ = fs::remove_dir_all(&profile_dir);

    let headless = true;

    let mut cfg = BrowserConfig::builder()
        .user_data_dir(&profile_dir)
        .arg("--no-sandbox")
        .arg("--disable-dev-shm-usage");
    cfg = if headless {
        cfg.arg("--headless=new")
    } else {
        cfg.with_head()
    };

    let (browser, mut handler) = Browser::launch(cfg.build()?).await?;
    let task = tokio::spawn(async move { while let Some(_) = handler.next().await {} });

    let gc_login = "https://account.gocomics.com/amub2c.onmicrosoft.com/b2c_1a_gc_signinsignout_policies/oauth2/v2.0/authorize?client_id=6cf955a1-f547-4eb9-aa62-f069cabf6ead&scope=https%3A%2F%2Famub2c.onmicrosoft.com%2Fapi%2Fdemo.read%20https%3A%2F%2Famub2c.onmicrosoft.com%2Fapi%2Fdemo.write%20https%3A%2F%2Famub2c.onmicrosoft.com%2Fapi%2Fuser_impersonation%20offline_access%20openid&response_type=code&redirect_uri=https%3A%2F%2Fwww.gocomics.com%2Fapi%2Fauth%2Fcallback%2Fazureb2c&domain_hint=signin&referrer_url=https%3A%2F%2Fwww.gocomics.com%2F";
    let _ = login::login(&browser, "https://comicskingdom.com/login", &email, &ck_pass).await;
    let _ = login::login(&browser, gc_login, &email, &gc_pass).await;

    let comics = scrape::full_scrape(&browser).await?;
    println!("{:#?}", comics);

    drop(browser);
    let _ = task.await;
    Ok(())
}