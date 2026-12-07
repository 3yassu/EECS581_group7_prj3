//! File:           scraper.rs
//! Description:    scraper code
//! Programmer:     Sean Crosby, Caleb Neil, Eyassu Mongalo
//! Created:        2026-11-07
//!
//! # Revisions
//! - Sean Crosby    2026-11-08 Tag support
//! - Caleb Neil     2026-11-14 Support for non-linux systems
//! - Eyassu Mongalo 2026-11-17 fix Mac string
//! - Sean Crosby    2026-11-18 System for dynamically switching sites
//! - Sean Crosby    2026-11-20 Successful extracting
//! - Sean Crosby    2026-11-24 Docker support
//! - Sean Crosby    2026-12-05 Finalize scraper connection
use thirtyfour::prelude::*;
use thirtyfour::{CapabilitiesHelper, ChromeCapabilities, PageLoadStrategy};
use serde::Serialize;
use std::fmt;
use std::time::Duration;

use crate::tags::{tags, SiteTags};

// Keep below the server's per-connection timeout so a slow page can't hold the only Selenium slot.
const PAGE_LOAD_TIMEOUT: Duration = Duration::from_secs(20);
/// frontend type
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ingredient {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub name: String,
}

/// frontend type
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeStep {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timer_seconds: Option<u32>,
}

/// frontend type
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub title: String,
    pub source_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servings: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_time_minutes: Option<u32>,
    pub ingredients: Vec<Ingredient>,
    pub steps: Vec<RecipeStep>,
}
/// Custom type for errors while webscraping
#[derive(Debug)]
pub enum ScraperError {
    WebDriver(WebDriverError),
    Runtime(std::io::Error),
    Json(serde_json::Error),
    UnsupportedSite(String),
    Blocked(String),
}

impl fmt::Display for ScraperError {
	/// ScraperError::fmt: Writes ScraperError to formatter
	///
	/// # Preconditions
	/// A valid formatter and ScraperError instance
	///
	/// # Postconditions
	/// The error may be written to the formatter
	///
	/// # Errors
	/// If the write! macro fails an error is returned
	///
	/// # Panics
	/// Never panics.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScraperError::WebDriver(err) => write!(f, "webdriver error: {err}"),
            ScraperError::Runtime(err) => write!(f, "tokio runtime error: {err}"),
            ScraperError::Json(err) => write!(f, "json error: {err}"),
            ScraperError::UnsupportedSite(url) => write!(f, "no tags configured for site: {url}"),
            ScraperError::Blocked(url) => write!(f, "site denied automated access: {url}"),
        }
    }
}

impl std::error::Error for ScraperError {}

impl From<WebDriverError> for ScraperError {
	/// ScraperError::from<WebDriver>: Conversion type to allow io errors to be treated as our custom error type
	///
	/// # Preconditions
	/// WebDriver error
	///
	/// # Postconditions
	/// An Error is built
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
    fn from(err: WebDriverError) -> Self {
        ScraperError::WebDriver(err)
    }
}

impl From<serde_json::Error> for ScraperError {
	/// ScraperError::from<serde_jso::Error>: Conversion type to allow io errors to be treated as our custom error type
	///
	/// # Preconditions
	/// serde_json error
	///
	/// # Postconditions
	/// An Error is built
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
    fn from(err: serde_json::Error) -> Self {
        ScraperError::Json(err)
    }
}

pub type Result<T> = std::result::Result<T, ScraperError>;

/// run: builds tokio runtime and scrapes url as JSON string
///
/// # Preconditions
/// Valid recipe url
///
/// # Postconditions
/// JSON string may be returned
///
/// # Errors
/// Errors out if runtime fails or if run_async returns an error
///
/// # Panics
/// Never panics.
pub fn run(recipe_url: &str) -> Result<String> {
    // Reject before launching a browser so only http(s) pages on supported sites are ever visited.
    let is_http = recipe_url.starts_with("https://") || recipe_url.starts_with("http://");
    if !is_http || tags(recipe_url).is_empty() {
        return Err(ScraperError::UnsupportedSite(recipe_url.to_string()));
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(ScraperError::Runtime)?;
    runtime.block_on(run_async(recipe_url))
}

/// async_run: asynchronously scrapes url as JSON string
///
/// # Preconditions
/// Valid recipe url
///
/// # Postconditions
/// JSON string may be returned
///
/// # Errors
/// Errors out if connect_with_retry, chrome building, or scraping fails
///
/// # Panics
/// Never panics.
async fn run_async(recipe_url: &str) -> Result<String> {
    let webdriver_url = std::env::var("WEBDRIVER_URL")
        .unwrap_or_else(|_| "http://localhost:4444".to_string());

    let mut caps = DesiredCapabilities::chrome();
    caps.add_chrome_arg("--headless=new")?;
    caps.add_chrome_arg("--disable-blink-features=AutomationControlled")?;
    caps.add_chrome_arg("--window-size=1920,1080")?;
    caps.add_chrome_arg("--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")?;
    caps.add_chrome_option("excludeSwitches", ["enable-automation"])?;
    // Recipe content is in the initial HTML, so don't wait for ads and trackers.
    caps.add("pageLoadStrategy", PageLoadStrategy::Eager)?;

    let driver = connect_with_retry(&webdriver_url, caps).await?;
    println!("connected to Selenium WebDriver");
    
    driver.maximize_window().await?;

    let scrape_result = scrape(&driver, recipe_url).await;
    let quit_result = driver.quit().await;
    let recipe = scrape_result??;
    quit_result?;

    Ok(serde_json::to_string(&recipe)?)
}

/// connect_with_retry: attempt to establish a connection
///
/// # Preconditions
/// valid url and chrome capabilities
///
/// # Postconditions
/// WebDriverResult is returned
///
/// # Errors
/// Returns an error if building the webdriver causes an error or if a connectionn couldn't be established
///
/// # Panics
/// Never panics.
async fn connect_with_retry(url: &str, caps: ChromeCapabilities) -> WebDriverResult<WebDriver> {
    let mut last_err = None;
    for _ in 0..60 {
        match WebDriver::new(url, caps.clone()).await {
            Ok(driver) => return Ok(driver),
            Err(error) => {
                last_err = Some(error);
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        }
    }
    Err(last_err.expect("at least one connection attempt is always made"))
}

/// scrape: scrape the URL
///
/// # Preconditions
/// valid web driver and recipe url
///
/// # Postconditions
/// WebDriverResult is returned
///
/// # Errors
/// Returns if scrape fails to build
///
/// # Panics
/// Never panics.
async fn scrape(driver: &WebDriver, recipe_url: &str) -> WebDriverResult<Result<Recipe>> {
    driver.set_page_load_timeout(PAGE_LOAD_TIMEOUT).await?;
    driver.goto(recipe_url).await?;

    for _ in 0..20 {
        if !driver.title().await?.contains("Just a moment") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    let Some(site_tags) = tags(recipe_url).into_iter().next() else {
        return Ok(Err(ScraperError::UnsupportedSite(recipe_url.to_string())));
    };

    let html = driver.source().await?;
    let title = find_all_between(&html, site_tags.title_start, site_tags.title_end)
        .first()
        .map(|value| clean_text(value))
        .unwrap_or_default();
    let servings = find_all_between(&html, site_tags.servings_start, site_tags.servings_end)
        .first()
        .and_then(|value| parse_leading_number(&clean_text(value)));
    let total_time_minutes = find_all_between(&html, site_tags.time_start, site_tags.time_end)
        .first()
        .and_then(|value| parse_minutes(&clean_text(value)));
    let ingredients_html = html_selector(&html, site_tags.ingredients_start, site_tags.ingredients_end);
    let steps_html = html_selector(&html, site_tags.steps_start, site_tags.steps_end);
    let ingredients = ingredient_selector(&ingredients_html, &site_tags);
    let step_texts = steps_selector(&steps_html, &site_tags);
    let step_seconds = extract_step_time(&step_texts);
    let steps = step_texts
        .into_iter()
        .zip(step_seconds)
        .map(|(text, seconds)| RecipeStep {
            text,
            timer_seconds: (seconds > 0).then_some(seconds),
        })
        .collect();

    Ok(Ok(Recipe {
        title,
        source_url: recipe_url.to_string(),
        servings,
        total_time_minutes,
        ingredients,
        steps,
    }))
}

/// find_all_between: find all tag matches
///
/// # Preconditions
/// valid html, start_tag, and end_tag strings
///
/// # Postconditions
/// A vector of matches is returned
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
// Bot-protection interstitials (PerimeterX, Cloudflare) contain no recipe, so parsing them yields an empty result.
fn is_block_page(html: &str) -> bool {
    const MARKERS: [&str; 4] = [
        "id=\"px-captcha\"",
        "window._pxAppId",
        "<title>Access to this page has been denied",
        "<title>Just a moment...",
    ];
    MARKERS.iter().any(|marker| html.contains(marker))
}

fn find_all_between<'a>(html: &'a str, start_tag: &str, end_tag: &str) -> Vec<&'a str> {
    let mut matches = Vec::new();
    if start_tag.is_empty() {
        return matches;
    }
    let mut rest = html;

    while let Some(start_index) = rest.find(start_tag) {
        let after_start = &rest[start_index + start_tag.len()..];
        if end_tag.is_empty() {
            matches.push(after_start);
            break;
        }
        let Some(end_index) = after_start.find(end_tag) else {
            break;
        };
        matches.push(&after_start[..end_index]);
        rest = &after_start[end_index + end_tag.len()..];
    }

    matches
}

/// html_selector: selects html based off of tag
///
/// # Preconditions
/// valid file, start_tag, and end_tag strings
///
/// # Postconditions
/// An html string
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
fn html_selector(file: &str, start_tag: &str, end_tag: &str) -> String {
    find_all_between(file, start_tag, end_tag).concat()
}
/// clean_text: cleans up the text
///
/// # Preconditions
/// valid value string
///
/// # Postconditions
/// ensrues inline markup (e.g. <strong>, <span>) are dropped and collapses whitespace, leaving just the visible text.
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
fn clean_text(value: &str) -> String {
    // A start tag that ends mid-element (e.g. at an attribute) leaves the rest of that opening tag first; skip it.
    let value = match (value.find('>'), value.find('<')) {
        (Some(gt), lt) if lt.map_or(true, |lt| gt < lt) => &value[gt + 1..],
        _ => value,
    };
    let mut text = String::with_capacity(value.len());
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// parse_leading_number: Extracts the leading run of digits as a number, ignoring any trailing unit text (e.g. "6 servings" -> 6).
/// A single label word in front is allowed (e.g. "Serves 6").
///
///# Preconditions
/// valid value string
///
/// # Postconditions
/// May return a parsed number
///
/// # Errors
/// Returns None if number failed to parse
///
/// # Panics
/// Never panics.
fn parse_leading_number(value: &str) -> Option<u32> {
    let value = match value.split_once(char::is_whitespace) {
        Some((label, rest)) if label.chars().all(char::is_alphabetic) => rest.trim_start(),
        _ => value,
    };
    let digits: String = value.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// parse_minutes: parse the number of minutes
///
///# Preconditions
/// valid value string
///
/// # Postconditions
/// May return a parsed number
///
/// # Errors
/// Returns None if number failed to parse
///
/// # Panics
/// Never panics.
fn parse_minutes(value: &str) -> Option<u32> {
    let mut total = 0u32;
    let mut found_any = false;
    let mut tokens = value.split_whitespace().peekable();

    while let Some(token) = tokens.next() {
        let Ok(amount) = token.parse::<u32>() else { continue };
        let Some(unit) = tokens.peek() else { continue };
        let unit = unit.to_ascii_lowercase();

        if unit.starts_with("hr") || unit.starts_with("hour") {
            total += amount * 60;
            found_any = true;
        } else if unit.starts_with("min") {
            total += amount;
            found_any = true;
        }
    }

    found_any.then_some(total)
}

/// ingredient_selector: buils a list of ingredients
///
///# Preconditions
/// valid html string and associated tags
///
/// # Postconditions
/// Returns a vector of ingredients
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
pub fn ingredient_selector(html: &str, tags: &SiteTags) -> Vec<Ingredient> {
    let [quantity_start, quantity_end, unit_start, unit_end, name_start, name_end] =
        tags.ingredients_tags;

    find_all_between(html, tags.ingredient_item_start, tags.ingredient_item_end)
        .into_iter()
        .map(|item| {
            let quantity = find_all_between(item, quantity_start, quantity_end)
                .first()
                .map(|value| clean_text(value))
                .filter(|value| !value.is_empty());
            let unit = find_all_between(item, unit_start, unit_end)
                .first()
                .map(|value| clean_text(value))
                .filter(|value| !value.is_empty());
            // Items with no marked-up name (e.g. Delish's "Cooking spray") use the whole item text,
            // which already includes any quantity and unit.
            let Some(name) = find_all_between(item, name_start, name_end)
                .first()
                .map(|value| clean_text(value))
            else {
                return Ingredient { quantity: None, unit: None, name: clean_text(item) };
            };

            Ingredient { quantity, unit, name }
        })
        .collect()
}

/// steps_selector: Parses the steps section HTML into one string per step.
///
///# Preconditions
/// valid html string and associated tags
///
/// # Postconditions
/// Returns a vector of steps as string
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
pub fn steps_selector(html: &str, tags: &SiteTags) -> Vec<String> {
    let [step_start, step_end] = tags.steps_tags;

    find_all_between(html, step_start, step_end)
        .into_iter()
        .map(clean_text)
        .collect()
}

/// steps_selector: Finds a duration mentioned in each step (e.g. "20 minutes", "12-15 mins"), in seconds; 0 if none found.
///
///# Preconditions
/// Valid array of strings
///
/// # Postconditions
/// Returns a vector of step times
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
pub fn extract_step_time(steps: &[String]) -> Vec<u32> {
    steps.iter().map(|step| parse_step_seconds(step)).collect()
}

/// parse_step_seconds: parses the step seconds number
///
///# Preconditions
/// Valid step string
///
/// # Postconditions
/// Returns the step seconds
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
fn parse_step_seconds(step: &str) -> u32 {
    // Splitting on '-' too turns ranges like "12-15" into separate tokens, so the scan below
    // naturally keeps the last number before the unit, same as it does for "1 to 2 minutes".
    let words: Vec<&str> = step
        .split(|ch: char| ch.is_whitespace() || ch == '-')
        .filter(|word| !word.is_empty())
        .collect();

    for (index, word) in words.iter().enumerate() {
        let Ok(amount) = word.trim_matches(|ch: char| !ch.is_ascii_digit()).parse::<u32>() else { continue };
        let Some(next_word) = words.get(index + 1) else { continue };
        let unit = next_word
            .trim_matches(|ch: char| !ch.is_ascii_alphabetic())
            .to_ascii_lowercase();

        let multiplier = if unit.starts_with("hr") || unit.starts_with("hour") {
            3600
        } else if unit.starts_with("min") {
            60
        } else if unit.starts_with("sec") {
            1
        } else {
            continue;
        };

        return amount * multiplier;
    }

    0
}
