use chromiumoxide::Page;
use chrono::{Datelike, Days, Local, NaiveDate};
use reqwest::Url;
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

const STEALTH_JS: &str =
    r#"Object.defineProperty(navigator, 'webdriver', { get: () => undefined });"#;

pub async fn prepare_page(page: &Page) {
    let user_agent = page
        .user_agent()
        .await
        .unwrap_or_default()
        .replace("HeadlessChrome", "Chrome");
    if !user_agent.is_empty() {
        let _ = page.set_user_agent(user_agent).await;
    }
    let _ = page.evaluate(STEALTH_JS).await;
}

pub fn get_right_date() -> NaiveDate {
    let today = Local::now().date_naive();
    let days_since_sunday = today.weekday().num_days_from_sunday();
    today - Days::new(days_since_sunday as u64)
}

pub fn grab_urls() -> Result<Vec<String>, io::Error> {
    let file = File::open("targets.txt")?;
    BufReader::new(file)
        .lines()
        .map(|line| line.map(|s| s.trim().to_string()))
        .filter(|line| match line {
            Ok(s) => !s.is_empty() && !s.starts_with('#'),
            Err(_) => true,
        })
        .collect()
}

pub fn build_sunday_url(base: &str, date: NaiveDate) -> String {
    let base = base.trim_end_matches('/');
    if base.ends_with("/favorites") {
        base.to_string()
    } else if base.contains("gocomics.com") {
        format!("{base}/{}", date.format("%Y/%m/%d"))
    } else if base.contains("comicskingdom.com") {
        format!("{base}/{}", date.format("%Y-%m-%d"))
    } else {
        base.to_string()
    }
}

pub fn extract_name(page_url: &str) -> String {
    Url::parse(page_url)
        .ok()
        .and_then(|url| {
            url.path_segments()?
                .next()
                .filter(|slug| !slug.is_empty())
                .map(|slug| slug.replace('-', " "))
        })
        .unwrap_or_else(|| "unknown".to_string())
}
