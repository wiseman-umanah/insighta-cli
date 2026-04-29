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
    #[allow(dead_code)]
    status: String,
    page: i32,
    limit: i32,
    total: i64,
    total_pages: i32,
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
    
    // Show loading indicator
    print!("Loading");
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let path = format!("/api/profiles{}", query_string(list_pairs(args)));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    
    ensure_success(response.status().as_u16())?;
    let body: ListResponse = response.json().await?;
    
    println!("\n=== Profiles List ===");
    println!("Page {} of {} (Showing {} of {} total profiles)", 
             body.page, body.total_pages, body.data.len(), body.total);
    
    if !body.data.is_empty() {
        output::print_profiles(body.data);
        
        // Show pagination info
        if body.total_pages > 1 {
            println!("\n--- Pagination Info ---");
            println!("Current page: {}", body.page);
            println!("Total pages: {}", body.total_pages);
            println!("Items per page: {}", body.limit);
            println!("Total profiles: {}", body.total);
            
            if body.page < body.total_pages {
                println!("Next page: insighta profiles list --page {}", body.page + 1);
            }
            if body.page > 1 {
                println!("Previous page: insighta profiles list --page {}", body.page - 1);
            }
        }
    } else {
        println!("No profiles found matching your criteria.");
    }
    Ok(())
}

async fn get(api_url: &str, id: &str) -> Result<()> {
    println!("Fetching profile {}...", id);
    
    print!("Loading");
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let response =
        client::send_with_refresh(api_url, Method::GET, &format!("/api/profiles/{id}"), None)
            .await?;
    
    ensure_success(response.status().as_u16())?;
    
    // Parse the wrapped response: {"status": "success", "data": profile}
    let wrapper: serde_json::Value = response.json().await?;
    let profile_data = wrapper["data"].clone();
    let profile: output::ProfileRow = serde_json::from_value(profile_data)?;
    
    println!("\n=== Profile Details ===");
    output::print_profiles(vec![profile]);
    Ok(())
}

async fn search(api_url: &str, query: &str) -> Result<()> {
    println!("Searching profiles for: \"{}\"", query);
    
    print!("Searching");
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let path = format!("/api/profiles/search?q={}", urlencoding::encode(query));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    
    ensure_success(response.status().as_u16())?;
    let body: ListResponse = response.json().await?;
    
    println!("\nFound {} profile(s) matching \"{}\"", body.data.len(), query);
    if !body.data.is_empty() {
        output::print_profiles(body.data);
    } else {
        println!("No profiles found matching your search query.");
    }
    Ok(())
}

async fn create(api_url: &str, name: &str) -> Result<()> {
    println!("Creating profile for \"{}\"...", name);
    
    print!("Creating");
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let response = client::send_with_refresh(
        api_url,
        Method::POST,
        "/api/profiles",
        Some(serde_json::json!({ "name": name })),
    )
    .await?;
    
    ensure_success(response.status().as_u16())?;
    
    // Parse the wrapped response: {"status": "success", "data": profile}
    let wrapper: serde_json::Value = response.json().await?;
    let profile_data = wrapper["data"].clone();
    let profile: output::ProfileRow = serde_json::from_value(profile_data)?;
    
    println!("\n✅ Profile created successfully!");
    println!("\n=== Created Profile ===");
    output::print_profiles(vec![profile]);
    Ok(())
}

async fn export(api_url: &str, args: ExportArgs) -> Result<()> {
    println!("Exporting profiles...");
    
    let mut pairs = vec![("format", args.format.clone())];
    if let Some(gender) = &args.gender {
        pairs.push(("gender", gender.clone()));
    }
    if let Some(country) = &args.country {
        pairs.push(("country_id", country.clone()));
    }

    print!("Exporting");
    use std::io::{self, Write};
    io::stdout().flush().unwrap();
    
    let path = format!("/api/profiles/export{}", query_string(pairs));
    let response = client::send_with_refresh(api_url, Method::GET, &path, None).await?;
    
    ensure_success(response.status().as_u16())?;
    
    // Generate filename with timestamp
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let mut filename = format!("profiles_export_{}.{}", timestamp, args.format);
    
    // Add filters to filename for better organization
    if args.gender.is_some() || args.country.is_some() {
        let mut filter_parts = Vec::new();
        if let Some(gender) = &args.gender {
            filter_parts.push(format!("gender_{}", gender));
        }
        if let Some(country) = &args.country {
            filter_parts.push(format!("country_{}", country));
        }
        filename = format!("profiles_{}_{}.{}", filter_parts.join("_"), timestamp, args.format);
    }
    
    std::fs::write(&filename, response.bytes().await?)?;
    
    println!("\n✅ Export completed!");
    println!("📁 Saved to: {}", filename);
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
        let error_msg = match status {
            400 => "Bad request - Check your parameters",
            401 => "Authentication failed - Please run 'insighta login' again",
            403 => "Access denied - You don't have permission for this action",
            404 => "Profile not found",
            422 => "Invalid data - Check your input",
            429 => "Too many requests - Please wait and try again",
            500 => "Server error - Please try again later",
            _ => "Request failed",
        };
        Err(anyhow::anyhow!("{} (HTTP {})", error_msg, status)).context("API request failed")
    }
}
