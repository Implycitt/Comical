use chromiumoxide::{Browser, Page};
use serde_json::Value;
use std::time::Duration;
use tokio::time::{Instant, sleep, timeout};

use crate::utils::{build_sunday_url, extract_name, get_right_date, grab_urls, prepare_page};

const NAV_TIMEOUT: Duration = Duration::from_secs(30);
const PAGE_READY_TIMEOUT: Duration = Duration::from_secs(75);
const POLL_INTERVAL: Duration = Duration::from_secs(2);

const GOCOMICS_SELECTORS: &[&str] = &[
    r#"img[class*="_comic__image"]"#,
    r#"img[class*="comic__image"]"#,
    "img.js-comic-image",
    r#"img[src*="amuniversal.com"]"#,
];

const COMICSKINGDOM_SELECTORS: &[&str] = &[
    "div.ck-panel img",
    r#"img[class*="comic"]"#,
    r#"img[src*="wp.comicskingdom.com"]"#,
];

fn state_js(all: bool, is_gocomics: bool) -> String {
    let selectors = if is_gocomics {
        GOCOMICS_SELECTORS
    } else {
        COMICSKINGDOM_SELECTORS
    };
    let selectors = serde_json::to_string(selectors).unwrap_or_else(|_| "[]".into());
    format!(
        r#"(() => {{
            const selectors = {selectors};
            const urls = [];
            for (const selector of selectors) {{
                for (const img of document.querySelectorAll(selector)) {{
                    const url = img.currentSrc || img.src || img.getAttribute('data-src') || '';
                    if (!url || url.startsWith('data:')) continue;
                    if (!urls.includes(url)) urls.push(url);
                    if (!{all}) break;
                }}
                if (urls.length) break;
            }}
            const title = document.title || '';
            const challenge = !!document.querySelector('iframe[src*="shield"]')
                || /establishing a secure connection|just a moment|attention required/i.test(title);
            const forbidden = /403|access denied/i.test(title) && urls.length === 0;
            const login = !!document.querySelector('input[type="password"]');
            return {{ urls, title, challenge, forbidden, login }};
        }})()"#
    )
}

struct PageState {
    urls: Vec<String>,
    title: String,
    challenge: bool,
    forbidden: bool,
    login: bool,
}

async fn read_state(page: &Page, js: &str) -> Option<PageState> {
    let value: Value = page.evaluate(js).await.ok()?.into_value().ok()?;
    Some(PageState {
        urls: value["urls"]
            .as_array()?
            .iter()
            .filter_map(|u| u.as_str().map(str::to_string))
            .collect(),
        title: value["title"].as_str().unwrap_or_default().to_string(),
        challenge: value["challenge"].as_bool().unwrap_or(false),
        forbidden: value["forbidden"].as_bool().unwrap_or(false),
        login: value["login"].as_bool().unwrap_or(false),
    })
}

async fn scrape_page(
    page: &Page,
    url: &str,
    all: bool,
    is_gocomics: bool,
) -> Result<Vec<String>, String> {
    let js = state_js(all, is_gocomics);
    let deadline = Instant::now() + PAGE_READY_TIMEOUT;

    if timeout(NAV_TIMEOUT, page.goto(url)).await.is_err() {
        eprintln!("  navigation timed out, still trying");
    }

    let mut title = String::new();
    loop {
        if let Some(state) = read_state(page, &js).await {
            title = state.title;
            if !state.urls.is_empty() {
                return Ok(state.urls);
            }
            if state.login {
                return Err("redirected to login page".into());
            }
            if state.forbidden && !state.challenge {
                return Err(format!("blocked with HTTP 403 (title: {title})"));
            }
        }
        if Instant::now() >= deadline {
            return Err(if title.is_empty() {
                "page did not load".into()
            } else {
                format!("no comic image found (title: {title})")
            });
        }
        sleep(POLL_INTERVAL).await;
    }
}

async fn delay_between_targets(index: usize, is_gocomics: bool) {
    if index == 0 {
        return;
    }
    let jitter = ((index * 1373) % 2500) as u64;
    let ms = if is_gocomics {
        3000 + jitter
    } else {
        1000 + jitter / 2
    };
    sleep(Duration::from_millis(ms)).await;
}

pub async fn full_scrape(browser: &Browser) -> Result<Vec<(String, Vec<String>)>, String> {
    let targets = grab_urls().map_err(|e| e.to_string())?;
    if targets.is_empty() {
        return Err("targets.txt has no URLs".into());
    }

    let sunday = get_right_date();
    let mut comics: Vec<(String, Vec<String>)> = Vec::new();
    let page = timeout(NAV_TIMEOUT, browser.new_page("about:blank"))
        .await
        .map_err(|_| "browser new page timeout".to_string())?
        .map_err(|e| e.to_string())?;
    prepare_page(&page).await;

    eprintln!("Scraping {} targets for {sunday}", targets.len());
    for (i, target) in targets.iter().enumerate() {
        let base = target.trim_end_matches('/');
        let is_gocomics = base.contains("gocomics.com");
        let all = base.ends_with("/favorites");
        let url = build_sunday_url(base, sunday);
        let name = extract_name(&url);

        delay_between_targets(i, is_gocomics).await;
        eprintln!("[{}/{}] {name} -> {url}", i + 1, targets.len());
        match scrape_page(&page, &url, all, is_gocomics).await {
            Ok(urls) => {
                eprintln!("  got {} image(s)", urls.len());
                comics.push((name, urls));
            }
            Err(e) => eprintln!("  FAILED: {e}"),
        }
    }

    let _ = timeout(Duration::from_secs(5), page.close()).await;
    eprintln!("Scrape finished: {} comics with images", comics.len());
    Ok(comics)
}
