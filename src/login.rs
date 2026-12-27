use chromiumoxide::{Browser, Page};
use std::time::Duration;
use tokio::time::{Instant, sleep};

use crate::utils::prepare_page;

const EMAIL_SELECTORS: &[&str] = &[
    "#username",
    r#"input[name="username"]"#,
    "#signInName",
    r#"input[type="email"]"#,
];
const PASSWORD_SELECTORS: &[&str] = &[r#"input[type="password"]"#, "#password"];

const SUBMIT_JS: &str = r#"(() => {
    const button = [...document.querySelectorAll('button, input[type="submit"]')].find(
        el => /log in|login|sign in/i.test((el.innerText || el.value || '').trim())
    );
    if (button && !button.disabled) { button.click(); return; }
    const form = document.querySelector('form');
    if (form) form.requestSubmit ? form.requestSubmit() : form.submit();
})()"#;

async fn wait_for_selector(
    page: &Page,
    selectors: &[&'static str],
    timeout: Duration,
) -> Option<&'static str> {
    let deadline = Instant::now() + timeout;
    loop {
        for selector in selectors {
            if page.find_element(*selector).await.is_ok() {
                return Some(*selector);
            }
        }
        if Instant::now() >= deadline {
            return None;
        }
        sleep(Duration::from_millis(500)).await;
    }
}

async fn type_into(page: &Page, selector: &str, text: &str) {
    if let Ok(element) = page.find_element(selector).await {
        let _ = element.click().await;
        let _ = element.type_str(text).await;
    }
}

async fn password_field_is_present(page: &Page) -> bool {
    page.evaluate(r#"!!document.querySelector('input[type="password"]')"#)
        .await
        .ok()
        .and_then(|v| v.into_value().ok())
        .unwrap_or(true)
}

pub async fn login(
    browser: &Browser,
    login_url: &str,
    email: &str,
    password: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let page = browser.new_page("about:blank").await?;
    prepare_page(&page).await;
    page.goto(login_url).await?;
    sleep(Duration::from_secs(2)).await;

    let Some(email_selector) =
        wait_for_selector(&page, EMAIL_SELECTORS, Duration::from_secs(20)).await
    else {
        eprintln!("Login form not found at {login_url}");
        let _ = page.close().await;
        return Ok(false);
    };
    type_into(&page, email_selector, email).await;

    let Some(password_selector) =
        wait_for_selector(&page, PASSWORD_SELECTORS, Duration::from_secs(10)).await
    else {
        eprintln!("Password field not found at {login_url}");
        let _ = page.close().await;
        return Ok(false);
    };
    type_into(&page, password_selector, password).await;
    sleep(Duration::from_secs(1)).await;

    let _ = page.evaluate(SUBMIT_JS).await;

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut logged_in = false;
    while Instant::now() < deadline {
        sleep(Duration::from_secs(1)).await;
        if !password_field_is_present(&page).await {
            logged_in = true;
            break;
        }
    }

    let _ = page.close().await;
    Ok(logged_in)
}
