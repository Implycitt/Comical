mod login;
mod scrape;
mod serve;
mod utils;

use chromiumoxide::{Browser, BrowserConfig};
use dotenvy::dotenv_override;
use futures::StreamExt;
use std::{env, fs, path::PathBuf, time::Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenv_override();

    let email = env::var("EMAIL").map_err(|_| "EMAIL is not set in the environment or .env")?;
    let password = env::var("COMICSKINGDOM_PASSWORD")
        .map_err(|_| "COMICSKINGDOM_PASSWORD is not set in the environment or .env")?;

    let profile_dir = PathBuf::from(
        env::var("COMICAL_PROFILE_DIR").unwrap_or_else(|_| ".chrome_profile_seed".into()),
    );
    fs::create_dir_all(&profile_dir)?;
    let profile_dir = fs::canonicalize(&profile_dir).unwrap_or(profile_dir);

    for lock in [
        "SingletonLock",
        "SingletonCookie",
        "SingletonSocket",
        "DevToolsActivePort",
    ] {
        let _ = fs::remove_file(profile_dir.join(lock));
    }

    let headed = matches!(
        env::var("COMICAL_HEADED").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    );
    eprintln!(
        "Starting Chrome ({}, profile {})",
        if headed { "headed" } else { "headless" },
        profile_dir.display()
    );

    let mut builder = BrowserConfig::builder()
        .user_data_dir(&profile_dir)
        .window_size(1920, 1080)
        .new_headless_mode()
        .no_sandbox()
        .arg("--disable-dev-shm-usage")
        .arg("--disable-gpu")
        .arg("--disable-blink-features=AutomationControlled")
        .arg("--lang=en-US,en");
    if headed {
        builder = builder.with_head();
    }

    let (mut browser, mut handler) = Browser::launch(builder.build()?).await?;
    let handler_task = tokio::spawn(async move { while handler.next().await.is_some() {} });

    eprintln!("Logging in...");
    match login::login(
        &browser,
        "https://comicskingdom.com/login",
        &email,
        &password,
    )
    .await
    {
        Ok(true) => eprintln!("Login OK"),
        Ok(false) => eprintln!("Warning: login did not complete"),
        Err(e) => eprintln!("Warning: login failed: {e}"),
    }

    let comics = scrape::full_scrape(&browser).await?;

    let _ = browser.close().await;
    let _ = tokio::time::timeout(Duration::from_secs(5), handler_task).await;

    serve::serve_comics(comics).await?;
    Ok(())
}
