//! Random motivational quote client. Original component C-005.
//!
//! The original `fetchRandomQuote` calls the motivational-spark API and returns
//! null on every network or data failure.

use serde::Serialize;

/// Random quote source used by the original product.
pub const QUOTE_URL: &str = "https://motivational-spark-api.vercel.app/api/quotes/random";

/// A quote returned by the external service.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Quote {
    /// Quote text.
    pub text: String,
    /// Author name, or null.
    pub author: Option<String>,
}

/// Fetches one random quote. Returns `None` on network or data failure.
pub async fn fetch_random_quote() -> Option<Quote> {
    let client = reqwest::Client::new();
    let response = client.get(QUOTE_URL).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let data: serde_json::Value = response.json().await.ok()?;
    let text = data
        .get("quote")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())?
        .to_string();
    let author = data
        .get("author")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    Some(Quote { text, author })
}
