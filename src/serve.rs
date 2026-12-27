use axum::{Router, response::Html, routing::get};
use std::{env, fs};

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render_html(comics: &[(String, Vec<String>)]) -> String {
    let mut body = String::new();
    for (name, urls) in comics {
        body.push_str(&format!("<section><h2>{}</h2>", escape_html(name)));
        for url in urls {
            body.push_str(&format!(
                r#"<img src="{}" loading="lazy">"#,
                escape_html(url)
            ));
        }
        body.push_str("</section>\n");
    }

    format!(
        r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8">
    <title>Sunday Comics</title>
    <style>
      body {{ font-family: system-ui, sans-serif; max-width: 960px; margin: 2rem auto; padding: 0 1rem; background: #191724; color: #e0def4; }}
      h1 {{ color: #ebbcba; }}
      h2 {{ text-transform: capitalize; border-bottom: 1px solid #26233a; padding-bottom: 0.25rem; color: #9ccfd8; }}
      img {{ max-width: 100%; height: auto; display: block; margin: 0.75rem 0 2rem; background: #fff; }}
    </style>
  </head>
  <body>
    <h1>Sunday Comics</h1>
    {body}
  </body>
</html>"#
    )
}

pub async fn serve_comics(
    comics: Vec<(String, Vec<String>)>,
) -> Result<(), Box<dyn std::error::Error>> {
    let html = render_html(&comics);
    fs::write("comics.html", &html)?;

    let app = Router::new().route("/", get(move || async move { Html(html.clone()) }));
    let port = env::var("COMICAL_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    eprintln!("Serving comics at http://{addr}/");
    axum::serve(listener, app).await?;
    Ok(())
}
