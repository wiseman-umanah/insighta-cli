use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use reqwest::Method;
use serde::Deserialize;

use crate::{
    client,
    output::{self, ProfileRow},
};

#[derive(Subcommand)]
pub enum ProfilesCommand {
    List(ListArgs),
    Get {
        id: String,
    },
    Search {
        query: String,
    },
    Create {
        #[arg(long)]
        name: String,
    },
    Export(ExportArgs),
}

#[derive(Args, Clone)]
pub struct ListArgs {
    #[arg(long)]
    gender: Option<String>,
    #[arg(long)]
    country: Option<String>,
    #[arg(long)]
    age_group: Option<String>,
    #[arg(long)]
    min_age: Option<i32>,
    #[arg(long)]
    max_age: Option<i32>,
    #[arg(long)]
    sort_by: Option<String>,
    #[arg(long)]
    order: Option<String>,
    #[arg(long)]
    page: Option<i32>,
    #[arg(long)]
    limit: Option<i32>,
}

#[derive(Args, Clone)]
pub struct ExportArgs {
    #[arg(long, default_value = "csv")]
    format: String,
    #[arg(long)]
    gender: Option<String>,
    #[arg(long)]
    country: Option<String>,
}

#[derive(Deserialize)]
struct ListResponse {
    data: Vec<ProfileRow>,
}

pub async fn run(api_url: &str, command: ProfilesCommand) -> Result<()> {
    match command {
        ProfilesCommand::List(args) => list(api_url, args).await,
        ProfilesCommand::Get { id } => get(api_url, &id).await,
        ProfilesCommand::Search { query } => search(api_url, &query).await,
        ProfilesCommand::Create { name } => create(api_url, &name).await,
        ProfilesCommand::Export(args) => export(api_url, args).await,
    }
}

async fn list(api_url: &str, args: ListArgs) -> Result<()> {
    println!("Fetching profiles...");
    let path = format!("/api/profiles{}", query_string(list_pairs(args)));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    ensure_success(response.status().as_u16())?;
    let body: ListResponse = response.json().await?;
    output::print_profiles(body.data);
    Ok(())
}

async fn get(api_url: &str, id: &str) -> Result<()> {
    let response =
        client::send_with_refresh(api_url, Method::GET, &format!("/api/profiles/{id}"), None)
            .await?;
    ensure_success(response.status().as_u16())?;
    println!("{}", response.text().await?);
    Ok(())
}

async fn search(api_url: &str, query: &str) -> Result<()> {
    println!("Searching profiles...");
    let path = format!("/api/profiles/search?q={}", urlencoding::encode(query));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    ensure_success(response.status().as_u16())?;
    let body: ListResponse = response.json().await?;
    output::print_profiles(body.data);
    Ok(())
}

async fn create(api_url: &str, name: &str) -> Result<()> {
    let response = client::send_with_refresh(
        api_url,
        Method::POST,
        "/api/profiles",
        Some(serde_json::json!({ "name": name })),
    )
    .await?;
    ensure_success(response.status().as_u16())?;
    println!("{}", response.text().await?);
    Ok(())
}

async fn export(api_url: &str, args: ExportArgs) -> Result<()> {
    let mut pairs = vec![("format", args.format)];
    if let Some(gender) = args.gender {
        pairs.push(("gender", gender));
    }
    if let Some(country) = args.country {
        pairs.push(("country_id", country));
    }

    let path = format!("/api/profiles/export{}", query_string(pairs));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    ensure_success(response.status().as_u16())?;
    let filename = "profiles_export.csv";
    std::fs::write(filename, response.bytes().await?)?;
    println!("Saved {filename}");
    Ok(())
}

fn list_pairs(args: ListArgs) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    push(&mut pairs, "gender", args.gender);
    push(&mut pairs, "country_id", args.country);
    push(&mut pairs, "age_group", args.age_group);
    push(&mut pairs, "min_age", args.min_age.map(|v| v.to_string()));
    push(&mut pairs, "max_age", args.max_age.map(|v| v.to_string()));
    push(&mut pairs, "sort_by", args.sort_by);
    push(&mut pairs, "order", args.order);
    push(&mut pairs, "page", args.page.map(|v| v.to_string()));
    push(&mut pairs, "limit", args.limit.map(|v| v.to_string()));
    pairs
}

fn push(pairs: &mut Vec<(&'static str, String)>, key: &'static str, value: Option<String>) {
    if let Some(value) = value {
        pairs.push((key, value));
    }
}

fn query_string(pairs: Vec<(&'static str, String)>) -> String {
    if pairs.is_empty() {
        return String::new();
    }

    format!(
        "?{}",
        pairs
            .into_iter()
            .map(|(key, value)| format!("{key}={}", urlencoding::encode(&value)))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn ensure_success(status: u16) -> Result<()> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Request failed with status {status}")).context("API request failed")
    }
}
