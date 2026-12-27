use chrono::{Datelike, Days, Local, NaiveDate};
use reqwest::Url;
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

pub fn get_right_date() -> NaiveDate {
    let current_date = Local::now().date_naive();
    let closest_sunday = current_date.weekday().num_days_from_sunday();
    current_date - Days::new(closest_sunday as u64)
}

pub fn grab_urls() -> Result<Vec<String>, io::Error> {
    let file = File::open("targets.txt")?;
    BufReader::new(file)
        .lines()
        .map(|l| l.map(|s| s.trim().to_string()))
        .filter(|l| l.as_ref().map_or(true, |s| !s.is_empty()))
        .collect()
}

pub fn build_sunday_url(raw_url: &str, date: NaiveDate) -> String {
    let base = raw_url.trim_end_matches('/');
    if base.ends_with("/favorites") {
        return base.to_string();
    }
    if base.contains("gocomics.com") {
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
        .and_then(|u| {
            u.path_segments()
                .and_then(|mut s| s.next())
                .map(|slug| slug.replace('-', " "))
        })
        .unwrap_or_else(|| "unknown".to_string())
}
