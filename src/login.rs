use chromiumoxide::Browser;
use std::error::Error;
use tokio::time::{Duration, sleep};

pub async fn login(
    browser: &Browser,
    login_url: &str,
    email: &str,
    password: &str,
) -> Result<(), Box<dyn Error>> {
    let page = browser.new_page(login_url).await?;
    sleep(Duration::from_secs(3)).await;

    let email_sels = [
        "#username",
        r#"input[name="username"]"#,
        "#signInName",
        r#"input[type="email"]"#,
    ];
    let pass_sels = [r#"input[type="password"]"#, "#password"];

    for sel in email_sels {
        if let Ok(el) = page.find_element(sel).await {
            let _ = el.click().await;
            let _ = el.type_str(email).await;
            break;
        }
    }
    for sel in pass_sels {
        if let Ok(el) = page.find_element(sel).await {
            let _ = el.click().await;
            let _ = el.type_str(password).await;
            break;
        }
    }

    let _ = page
        .evaluate(
            r#"(() => {
                const b = [...document.querySelectorAll('button, input[type="submit"]')].find(
                    el => /log in|login|sign in/i.test((el.innerText || el.value || '').trim())
                );
                if (b && !b.disabled) b.click();
                else b?.closest('form')?.requestSubmit?.(b);
            })()"#,
        )
        .await;

    sleep(Duration::from_secs(4)).await;
    let _ = page.close().await;
    Ok(())
}
