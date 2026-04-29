use anyhow::{Context, Result};
use reqwest::{Method, Response};
use serde::Deserialize;

use crate::credentials::{self, Credentials};

#[derive(Deserialize)]
struct RefreshResponse {
    access_token: String,
    refresh_token: String,
}

pub async fn request(api_url: &str, method: Method, path: &str) -> Result<reqwest::RequestBuilder> {
    let credentials = credentials::load()?;
    Ok(reqwest::Client::new()
        .request(method, format!("{api_url}{path}"))
        .bearer_auth(credentials.access_token)
        .header("X-API-Version", "1"))
}

pub async fn send_with_refresh(
    api_url: &str,
    method: Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<Response> {
    let response = send_once(api_url, method.clone(), path, body.clone()).await?;
    if response.status() != reqwest::StatusCode::UNAUTHORIZED {
        return Ok(response);
    }

    refresh(api_url).await?;
    send_once(api_url, method, path, body).await
}

async fn send_once(
    api_url: &str,
    method: Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<Response> {
    let mut builder = request(api_url, method, path).await?;
    if let Some(body) = body {
        builder = builder.json(&body);
    }
    builder.send().await.context("Request failed")
}

pub async fn refresh(api_url: &str) -> Result<()> {
    let current = credentials::load()?;
    let response = reqwest::Client::new()
        .post(format!("{api_url}/auth/refresh"))
        .json(&serde_json::json!({ "refresh_token": current.refresh_token }))
        .send()
        .await
        .context("Refresh request failed")?;

    if !response.status().is_success() {
        anyhow::bail!("Session expired. Run `insighta login` again.");
    }

    let refreshed: RefreshResponse = response.json().await?;
    credentials::save(&Credentials {
        access_token: refreshed.access_token,
        refresh_token: refreshed.refresh_token,
    })?;
    Ok(())
}
