use chromiumoxide::Browser;
use std::collections::HashMap;
use tokio::time::{Duration, sleep};

use crate::utils::{build_sunday_url, extract_name, get_right_date, grab_urls};

pub async fn full_scrape(browser: &Browser) -> Result<HashMap<String, Vec<String>>, String> {
    let urls = grab_urls().map_err(|e| e.to_string())?;
    let sunday = get_right_date();
    let mut comics: HashMap<String, Vec<String>> = HashMap::new();

    for (i, raw) in urls.iter().enumerate() {
        let trimmed = raw.trim_end_matches('/');
        let is_gc = trimmed.contains("gocomics");
        let sel = if is_gc {
            r#"img[class*="_comic__image"]"#
        } else {
            "div.ck-panel img"
        };
        let all = trimmed.ends_with("/favorites");

        if i > 0 {
            sleep(Duration::from_millis(if is_gc { 3000 } else { 1000 })).await;
        }

        let url = build_sunday_url(trimmed, sunday);
        let page = browser.new_page(&url).await.map_err(|e| e.to_string())?;
        sleep(Duration::from_secs(5)).await;

        let title: String = page
            .evaluate("document.title")
            .await
            .ok()
            .and_then(|v| v.into_value().ok())
            .unwrap_or_default();
        if !title.contains("403 Forbidden") {
            let js = if all {
                format!(
                    "Array.from(document.querySelectorAll({sel:?})).map(i => i.currentSrc || i.src).filter(Boolean)"
                )
            } else {
                format!(
                    "(() => {{ const i = document.querySelector({sel:?}); return i && (i.currentSrc || i.src) ? [i.currentSrc || i.src] : []; }})()"
                )
            };
            let srcs: Vec<String> = page
                .evaluate(js)
                .await
                .ok()
                .and_then(|v| v.into_value().ok())
                .unwrap_or_default();
            if !srcs.is_empty() {
                comics.entry(extract_name(&url)).or_default().extend(srcs);
            }
        }
        let _ = page.close().await;
    }

    Ok(comics)
}
