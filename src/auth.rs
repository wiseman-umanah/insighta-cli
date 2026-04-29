use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::time::Duration;

use crate::{credentials, client};

#[derive(Deserialize)]
struct AuthResponse {
    #[allow(dead_code)]
    status: String,
    access_token: String,
    refresh_token: String,
}

/// Start the login flow with GitHub Device Flow
pub async fn login(api_url: &str) -> Result<()> {
    println!();
    println!("=== Insighta Labs+ Authentication ===");
    println!();

    // Check if already logged in with valid token
    if let Ok(creds) = credentials::load() {
        println!("Checking existing authentication...");
        
        // Validate current token
        let api_url = std::env::var("INSIGHTA_API_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
        
        match reqwest::Client::new()
            .get(format!("{api_url}/auth/me"))
            .header("Authorization", format!("Bearer {}", creds.access_token))
            .timeout(Duration::from_secs(5))
            .send()
            .await
        {
            Ok(response) => {
                if response.status().is_success() {
                    println!("You're already logged in!");
                    println!("Use 'insighta whoami' to check your status or 'insighta logout' to sign out first.");
                    return Ok(());
                } else {
                    println!("Existing session expired. Starting fresh login...");
                    // Clear expired credentials
                    let _ = credentials::clear();
                }
            }
            Err(_) => {
                println!("Cannot validate existing session. Starting fresh login...");
                // Clear potentially invalid credentials
                let _ = credentials::clear();
            }
        }
    }

    println!("Initiating GitHub Device Flow authentication...");
    println!();

    // Get client ID from environment or use default
    let client_id = std::env::var("GITHUB_CLIENT_ID")
        .unwrap_or_else(|_| "Ov23lin0ibLfv8HBRbqM".to_string());

    // Step 1: Request device and user verification codes
    println!("Requesting device verification codes...");
    
    let device_response = request_device_code(&client_id).await?;
    
    println!();
    println!("=== Authentication Required ===");
    println!("Please enter this code in your browser:");
    println!();
    println!("  {}", device_response.user_code);
    println!();
    println!("Visit: {}", device_response.verification_uri);
    println!();
    println!("The code will expire in {} minutes.", device_response.expires_in / 60);
    println!();

    // Open browser automatically
    match webbrowser::open(&device_response.verification_uri) {
        Ok(_) => println!("Browser opened successfully!"),
        Err(_) => println!("Could not open browser automatically."),
    }

    println!("Waiting for you to complete the authentication...");
    println!("(This will poll every {} seconds)", device_response.interval);

    // Step 2: Poll for user authentication
    let github_token = poll_for_token(&client_id, &device_response).await?;
    
    println!("Authentication successful!");
    println!("Exchanging GitHub token for Insighta tokens...");

    // Step 3: Exchange GitHub token for Insighta tokens
    let insighta_tokens = exchange_github_token_for_insighta(api_url, &github_token).await?;

    // Save credentials
    let creds = credentials::Credentials {
        access_token: insighta_tokens.access_token.clone(),
        refresh_token: insighta_tokens.refresh_token.clone(),
    };

    credentials::save(&creds)?;
    
    println!();
    println!("Authentication Successful!");
    println!("You're now logged in to Insighta Labs+");
    println!("Credentials saved to {}", credentials::path()?.display());
    println!("Use 'insighta whoami' to verify your login status.");
    println!();

    Ok(())
}

#[derive(Deserialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
struct DeviceTokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: String,
    #[allow(dead_code)]
    scope: String,
}

async fn request_device_code(client_id: &str) -> Result<DeviceCodeResponse> {
    let params = [
        ("client_id", client_id),
        ("scope", "read:user user:email"),
    ];

    let response = reqwest::Client::new()
        .post("https://github.com/login/device/code")
        .header("Accept", "application/json")
        .form(&params)
        .send()
        .await
        .context("Failed to request device code")?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(anyhow!("Device code request failed: {}", error_text));
    }

    response
        .json::<DeviceCodeResponse>()
        .await
        .context("Failed to parse device code response")
}

async fn poll_for_token(client_id: &str, device_response: &DeviceCodeResponse) -> Result<String> {
    let start_time = std::time::Instant::now();
    let mut interval = device_response.interval;

    loop {
        // Check if expired
        if start_time.elapsed().as_secs() > device_response.expires_in {
            return Err(anyhow!("Device code expired. Please try again."));
        }

        // Wait for the interval
        tokio::time::sleep(Duration::from_secs(interval)).await;

        // Poll for token
        match poll_token_request(client_id, &device_response.device_code).await {
            Ok(token) => return Ok(token),
            Err(e) => {
                let error_msg = e.to_string().to_lowercase();
                
                if error_msg.contains("authorization_pending") {
                    // User hasn't authorized yet, continue polling
                    print!(".");
                    use std::io::{self, Write};
                    io::stdout().flush().unwrap();
                    continue;
                } else if error_msg.contains("slow_down") {
                    // Rate limit hit, increase interval by 5 seconds
                    interval += 5;
                    println!("\nRate limit hit, increasing polling interval to {} seconds", interval);
                    continue;
                } else if error_msg.contains("expired_token") {
                    return Err(anyhow!("Device code expired. Please try again."));
                } else if error_msg.contains("access_denied") {
                    return Err(anyhow!("Access denied by user."));
                } else {
                    return Err(anyhow!("Unexpected error during token polling: {}", e));
                }
            }
        }
    }
}

async fn poll_token_request(client_id: &str, device_code: &str) -> Result<String> {
    let params = [
        ("client_id", client_id),
        ("device_code", device_code),
        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
    ];

    let response = reqwest::Client::new()
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&params)
        .send()
        .await
        .context("Failed to poll for token")?;

    let status = response.status();
    let text = response.text().await.unwrap_or_default();

    if status == 200 {
        match serde_json::from_str::<DeviceTokenResponse>(&text) {
            Ok(token_response) => Ok(token_response.access_token),
            Err(e) => {
                println!("\nDebug - Response text: {}", text);
                Err(anyhow!("Failed to parse token response: {} - Response: {}", e, text))
            }
        }
    } else {
        Err(anyhow!("Token poll failed (status {}): {}", status, text))
    }
}

async fn exchange_github_token_for_insighta(api_url: &str, github_token: &str) -> Result<AuthResponse> {
    let response = reqwest::Client::new()
        .post(format!("{}/auth/github/exchange", api_url))
        .header("Authorization", format!("Bearer {}", github_token))
        .json(&serde_json::json!({
            "github_token": github_token
        }))
        .send()
        .await
        .context("Failed to exchange GitHub token")?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(anyhow!("GitHub token exchange failed: {}", error_text));
    }

    response
        .json::<AuthResponse>()
        .await
        .context("Failed to parse Insighta token response")
}


pub async fn logout(api_url: &str) -> Result<()> {
    println!();
    println!("=== Logout from Insighta Labs+ ===");
    println!();

    // Check if logged in
    let current = match credentials::load() {
        Ok(creds) => creds,
        Err(_) => {
            println!("You're not logged in.");
            println!("Use 'insighta login' to authenticate first.");
            return Ok(());
        }
    };

    println!("Logging out and invalidating tokens...");

    // Invalidate refresh token on server
    let _ = reqwest::Client::new()
        .post(format!("{api_url}/auth/logout"))
        .json(&serde_json::json!({ "refresh_token": current.refresh_token }))
        .timeout(Duration::from_secs(10))
        .send()
        .await;

    // Clear local credentials
    credentials::clear()?;
    
    println!();
    println!("Successfully logged out!");
    println!("Local credentials cleared");
    println!("Use 'insighta login' to authenticate again.");
    println!();

    Ok(())
}

pub async fn whoami() -> Result<()> {
    println!();
    println!("=== Authentication Status ===");
    println!();

    let path = credentials::path()?;
    let creds = credentials::load()?;

    println!("Authentication Status: Logged In");
    println!("Credentials File: {}", path.display());
    println!("Access Token: {}", truncate_token(&creds.access_token));
    println!("Refresh Token: {}", truncate_token(&creds.refresh_token));
    
    // Try to get user info from API
    println!("Fetching user information...");
    
    let api_url = std::env::var("INSIGHTA_API_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    
    // First try to validate token with /api/profiles
    match reqwest::Client::new()
        .get(format!("{api_url}/api/profiles"))
        .header("X-API-Version", "1")
        .header("Authorization", format!("Bearer {}", creds.access_token))
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                println!("Token Status: Valid");
                
                // Try to get user details
                if let Ok(user_response) = reqwest::Client::new()
                    .get(format!("{api_url}/auth/me"))
                    .header("Authorization", format!("Bearer {}", creds.access_token))
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await
                {
                    if user_response.status().is_success() {
                        if let Ok(user_text) = user_response.text().await {
                            println!("\n=== User Details ===");
                            println!("{}", user_text);
                        }
                    }
                } else {
                    println!("User details not available");
                }
            } else if response.status() == 401 {
                println!("Token Status: Expired - attempting refresh...");
                
                // Try to refresh the token
                match client::refresh(&api_url).await {
                    Ok(_) => {
                        println!("Token refreshed successfully!");
                        
                        // Retry with new token
                        if let Ok(user_response) = reqwest::Client::new()
                            .get(format!("{api_url}/auth/me"))
                            .header("Authorization", format!("Bearer {}", credentials::load()?.access_token))
                            .timeout(Duration::from_secs(5))
                            .send()
                            .await
                        {
                            if user_response.status().is_success() {
                                if let Ok(user_text) = user_response.text().await {
                                    println!("\n=== User Details ===");
                                    println!("{}", user_text);
                                }
                            }
                        }
                    }
                    Err(_) => {
                        println!("Token Status: Invalid or Expired");
                        println!("Run 'insighta login' to refresh your authentication.");
                    }
                }
            } else {
                println!("Token Status: Invalid or Expired");
                println!("Run 'insighta login' to refresh your authentication.");
            }
        }
        Err(_) => {
            println!("Token Status: Could not verify (server unreachable)");
        }
    }
    
    println!();
    println!("Use 'insighta logout' to sign out when done.");
    println!();

    Ok(())
}

fn truncate_token(token: &str) -> String {
    if token.len() > 20 {
        format!("{}...{}", &token[..10], &token[token.len() - 10..])
    } else {
        token.to_string()
    }
}
