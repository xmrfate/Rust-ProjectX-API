use core::panic;
use std::{collections::HashMap, error};

/// Indicates the prop firm to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Firm {
    TopstepX,
    TheFuturesDesk
}

pub struct ProjectX {
    firm: Firm,
    username: String,
    api_key: String,
    last_authenticated: Option<std::time::SystemTime>,
    api_urls: ApiUrls,
    session_token: Option<String>,
}

#[derive(Debug)]
pub enum ProjectXError {
    Request(reqwest::Error),
    Authentication(String),
    Validation(String),
    MissingToken(String)
}

/// Converts a `reqwest::Error` into a `ProjectXError`.
impl From<reqwest::Error> for ProjectXError {
    fn from(error: reqwest::Error) -> Self {
        ProjectXError::Request(error)
    }
}

#[derive(Debug, serde::Deserialize)]
struct AuthenticateResponse {
    token: Option<String>,
    success: bool,
    #[serde(rename = "errorCode")]
    error_code: u32,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct ValidateResponse {
    #[serde(rename = "newToken")]
    token: Option<String>,
    success: bool,
    #[serde(rename = "errorCode")]
    error_code: u32,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct AccountsResponse {
    accounts: Vec<Account>,
    success: bool,
    #[serde(rename = "errorCode")]
    error_code: u32,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Account {
    pub id: u32,
    pub name: String,
    pub balance: f64,
    #[serde(rename = "canTrade")]
    pub can_trade: bool,
    #[serde(rename = "isVisible")]
    pub is_visible: bool,
}

impl ProjectX {
    pub fn new(firm: Firm, username: String, api_key: String) -> Self {
        Self {
            firm,
            username,
            api_key,
            last_authenticated: None,
            api_urls: get_api_urls(firm),
            session_token: None,
        }
    }

    /// Authenticates the user with the username and API key provided in the constructor.
    /// The session token expires after 24 hours at which point the user must be re-authenticated.
    pub async fn authenticate(&mut self) -> Result<(), reqwest::Error> {
        let mut auth_data = HashMap::new();
        auth_data.insert("username", &self.username);
        auth_data.insert("apiKey", &self.api_key);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint, "/api/Auth/loginKey"))
            .json(&auth_data)
            .send()
            .await?;

        println!("Authentication response: {:?}", response);
        match response.status() {
            reqwest::StatusCode::OK => {
                // Get the session token from the response
                let auth_response = response.json::<AuthenticateResponse>().await?;
                println!("Authenticate response: {:?}", auth_response);
                self.session_token = auth_response.token;

                match &self.session_token {
                    Some(token) => {
                        println!("Session token: {}", token);
                        self.last_authenticated = Some(std::time::SystemTime::now());
                    }
                    None => {
                        panic!("Failed to get session token");
                    }
                }
            }
            _ => {
                let auth_response = response.json::<AuthenticateResponse>().await?;
                if let Some(error_message) = auth_response.error_message {
                    panic!("Authentication failed: {}", error_message);
                }

                panic!("Authentication failed: unknown error");
            }
        }
        Ok(())
    }

    pub async fn validate_session(&mut self) -> Result<(), ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::Validation("No active session, must authenticate first".into()));
        }

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint, "/api/Auth/validate"))
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        println!("Authentication response: {:?}", response);
        match response.status() {
            reqwest::StatusCode::OK => {
                let validate_response = response.json::<ValidateResponse>().await?;
                println!("Validate response: {:?}", validate_response);
                match validate_response.token {
                    Some(_) => {
                        self.last_authenticated = Some(std::time::SystemTime::now());
                        Ok(())
                    }
                    None => Err(ProjectXError::Validation("Invalid token".into())),
                }
            }
            _ => Err(ProjectXError::Validation(format!("Validation failed: {}", response.status()))),
        }
    }

    /// Returns the last time the user was authenticated, or None if the user has never been authenticated.
    pub fn get_last_authenticated(&self) -> Option<std::time::SystemTime> {
        self.last_authenticated
    }

    /// Determines if the current session is valid, i.e. the user is authenticated and the last authentication time is within the last 24 hours.
    pub fn session_is_valid(&self) -> bool {
        match self.last_authenticated {
            Some(last_authenticated) => {
                let now = std::time::SystemTime::now();
                let duration = now.duration_since(last_authenticated).unwrap_or(std::time::Duration::from_secs(0));
                duration.as_secs() < 86400 // 24 hours in seconds
            }
            None => false,
        }
    }

    pub async fn get_accounts(&self, only_active_accounts: bool) -> Result<Vec<Account>, ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::MissingToken("No active session, must authenticate first".into()));
        }

        let mut request_data = HashMap::new();
        request_data.insert("onlyActiveAccounts", &only_active_accounts);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint, "/api/Account/search"))
            .json(&request_data)
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

            println!("Accounts response: {:?}", response);
        match response.status() {
            reqwest::StatusCode::OK => {
                let accounts_response = response.json::<AccountsResponse>().await?;
                if accounts_response.success {
                    Ok(accounts_response.accounts)
                } else {
                    Err(ProjectXError::Validation(format!("Failed to fetch accounts: {}", accounts_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::Validation(format!("Fetch accounts status code not ok: {}", response.status()))),
        }
    }

    /// Returns the API URLs for the specified firm.
    pub fn get_api_urls(&self) -> &ApiUrls {
        &self.api_urls
    }
}

/// A struct that holds the API URLs for a specific firm.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApiUrls {
    api_endpoint: String,
    user_hub_endpoint: String,
    market_hub_endpoint: String,
}

fn get_api_urls(firm: Firm) -> ApiUrls {
    match firm {
        Firm::TopstepX => ApiUrls {
            api_endpoint: "https://api.topstepx.com".into(),
            user_hub_endpoint: "https://rtc.topstepx.com/hubs/user".into(),
            market_hub_endpoint: "https://rtc.topstepx.com/hubs/market".into(),
        },
        Firm::TheFuturesDesk => ApiUrls {
            api_endpoint: "https://api.thefuturesdesk.projectx.com".into(),
            user_hub_endpoint: "https://rtc.thefuturesdesk.projectx.com/hubs/user".into(),
            market_hub_endpoint: "https://rtc.thefuturesdesk.projectx.com/hubs/market".into(),
        },
    }
}
