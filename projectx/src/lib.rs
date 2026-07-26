use core::panic;
use std::collections::HashMap;
use std::sync::Arc;
mod types;

pub type Firm = types::Firm;

pub struct ProjectX {
    username: String,
    api_key: String,
    last_authenticated: Option<std::time::SystemTime>,
    api_urls: types::ApiUrls,
    session_token: Option<Arc<String>>,
    live: bool,
}

#[derive(Debug, serde::Deserialize)]
pub struct Contract {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "tickSize")]
    pub tick_size: f64,
    #[serde(rename = "tickValue")]
    pub tick_value: f64,
    #[serde(rename = "activeContract")]
    pub active_contract: bool,
    #[serde(rename = "symbolId")]
    pub symbol_id: String,
}

/// A struct that holds the values of the bars for a specific contract.
#[derive(Debug, serde::Deserialize)]
pub struct Bar {
    /// UTC timestamp
    #[serde(rename = "t")]
    pub time: String,
    #[serde(rename = "o")]
    pub open: f64,
    #[serde(rename = "h")]
    pub high: f64,
    #[serde(rename = "l")]
    pub low: f64,
    #[serde(rename = "c")]
    pub close: f64,
    #[serde(rename = "v")]
    pub volume: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarUnit {
    Second = 1,
    Minute = 2,
    Hour = 3,
    Day = 4,
    Week = 5,
    Month = 6,
}

impl From<BarUnit> for u8 {
    fn from(unit: BarUnit) -> Self {
        unit as u8
    }
}

#[derive(Debug, Clone)]
pub struct GetBarsParams {
    pub start_time: String,
    pub end_time: String,
    pub unit: BarUnit,
    pub unit_number: u32,
    pub limit: u32,
    pub include_partial_bar: bool,
}

impl GetBarsParams {
    pub fn new(
        start_time: impl Into<String>,
        end_time: impl Into<String>,
        unit: BarUnit,
        unit_number: u32,
        limit: u32,
        include_partial_bar: bool
    ) -> Self {
        Self {
            start_time: start_time.into(),
            end_time: end_time.into(),
            unit,
            unit_number,
            limit,
            include_partial_bar,
        }
    }
}

/// Describes the type of error encountered during an operation.
#[derive(Debug)]
pub enum ProjectXError {
    RequestError(reqwest::Error),
    AuthenticationError(String),
    ValidationError(String),
    MissingTokenError(String)
}

/// Converts a `reqwest::Error` into a `ProjectXError`.
impl From<reqwest::Error> for ProjectXError {
    fn from(error: reqwest::Error) -> Self {
        ProjectXError::RequestError(error)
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
struct ContractsResponse {
    contracts: Vec<Contract>,
    success: bool,
    #[serde(rename = "errorCode")]
    error_code: u32,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct ContractResponse {
    contract: Option<Contract>,
    success: bool,
    #[serde(rename = "errorCode")]
    error_code: u32,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct BarsResponse {
    /// A vector of `Bar` structs representing the bars for a specific contract.
    /// The bars are ordered in descending order by time, with the most recent bar first.
    bars: Vec<Bar>,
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

#[derive(Debug, serde::Serialize)]
struct SearchContractsRequest {
    #[serde(rename = "searchText")]
    search_text: String,
    live: bool,
}

#[derive(Debug, serde::Serialize)]
struct GetBarsRequest<'a> {
    #[serde(rename = "contractId")]
    contract_id: &'a str,
    live: bool,
    #[serde(rename = "startTime")]
    start_time: &'a str,
    #[serde(rename = "endTime")]
    end_time: &'a str,
    unit: u8,
    #[serde(rename = "unitNumber")]
    unit_number: u32,
    limit: u32,
    #[serde(rename = "includePartialBar")]
    include_partial_bar: bool,
}

impl Contract {
    pub async fn get_bars(
        &self,
        projectx: &ProjectX,
        params: GetBarsParams,
    ) -> Result<Vec<Bar>, ProjectXError> {
        projectx.get_bars(&self.id, params).await
    }
}

impl ProjectX {
    /// Authenticates the user with the username and API key provided in the constructor.
    /// The session token expires after 24 hours at which point the user must be re-authenticated.
    pub async fn authenticate(&mut self) -> Result<(), ProjectXError> {
        println!("Authenticating with username: {} and API key: {}", self.username, self.api_key);
        let mut auth_data = HashMap::new();
        auth_data.insert("username", &self.username);
        auth_data.insert("apiKey", &self.api_key);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Auth/loginKey"))
            .json(&auth_data)
            .send()
            .await?;

        println!("Authentication response: {:?}", response);
        match response.status() {
            reqwest::StatusCode::OK => {
                // Get the session token from the response
                let auth_response = response.json::<AuthenticateResponse>().await?;
                println!("Authenticate response: {:?}", auth_response);

                match auth_response.token {
                    Some(token) => {
                        self.session_token = Some(Arc::new(token));
                        self.last_authenticated = Some(std::time::SystemTime::now());
                    }
                    None => {
                        let login_status = types::LoginStatusCodes::try_from(auth_response.error_code).ok().unwrap();
                        Err(ProjectXError::AuthenticationError(format!("Authentication failed with status code: {} ({})", auth_response.error_code, login_status)))?
                    }
                }
            }
            _ => {
                let auth_response = response.json::<AuthenticateResponse>().await?;
                if let Some(error_message) = auth_response.error_message {
                    Err(ProjectXError::AuthenticationError(format!("Authentication failed: {}", error_message)))?;
                }

                Err(ProjectXError::AuthenticationError("Authentication failed: Unknown error".into()))?;
            }
        }
        Ok(())
    }

    pub async fn validate_session(&mut self) -> Result<(), ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::ValidationError("No active session, must authenticate first".into()));
        }

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Auth/validate"))
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        println!("Authentication response: {:?}", response);
        match response.status() {
            reqwest::StatusCode::OK => {
                let validate_response = response.json::<ValidateResponse>().await?;
                println!("Validate response: {:?}", validate_response);
                match validate_response.token {
                    Some(token) => {
                        self.session_token = Some(Arc::new(token));
                        self.last_authenticated = Some(std::time::SystemTime::now());
                        Ok(())
                    }
                    None => {
                        let validation_status = types::ValidationStatusCodes::try_from(validate_response.error_code).ok().unwrap();
                        Err(ProjectXError::ValidationError(format!("Validation failed with status code: {} ({})", validate_response.error_code, validation_status)))?
                    }
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Validation failed: {}", response.status()))),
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
            return Err(ProjectXError::MissingTokenError("No active session, must authenticate first".into()));
        }

        let mut request_data = HashMap::new();
        request_data.insert("onlyActiveAccounts", &only_active_accounts);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Account/search"))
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
                    Err(ProjectXError::ValidationError(format!("Failed to fetch accounts: {}", accounts_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Fetch accounts status code not ok: {}", response.status()))),
        }
    }

    pub async fn get_contracts(&self) -> Result<Vec<Contract>, ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::MissingTokenError("No active session, must authenticate first".into()));
        }

        let mut request_data = HashMap::new();
        request_data.insert("live", &self.live);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Contract/available"))
            .json(&request_data)
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        match response.status() {
            reqwest::StatusCode::OK => {
                let contracts_response = response.json::<ContractsResponse>().await?;
                if contracts_response.success {
                    Ok(contracts_response.contracts)
                } else {
                    Err(ProjectXError::ValidationError(format!("Failed to fetch contracts: {}", contracts_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Fetch contracts status code not ok: {}", response.status()))),
        }
    }

    pub async fn get_contract(&self, contract_id: &str) -> Result<Contract, ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::MissingTokenError("No active session, must authenticate first".into()));
        }

        let mut request_data = HashMap::new();
        request_data.insert("contractId", contract_id);

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Contract/searchById"))
            .json(&request_data)
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        match response.status() {
            reqwest::StatusCode::OK => {
                let contract_response = response.json::<ContractResponse>().await?;
                if contract_response.success {
                    Ok(contract_response.contract.unwrap_or_else(|| panic!("Contract not found: {}", contract_id)))
                } else {
                    Err(ProjectXError::ValidationError(format!("Failed to fetch contract: {}", contract_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Fetch contract status code not ok: {}", response.status()))),
        }
    }

    pub async fn search_contracts(&self, query: &str) -> Result<Vec<Contract>, ProjectXError> {
        if !self.session_token.is_some() {
            return Err(ProjectXError::MissingTokenError("No active session, must authenticate first".into()));
        }

        let request_data = SearchContractsRequest {
            search_text: query.into(),
            live: self.live,
        };

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/Contract/search"))
            .json(&request_data)
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        match response.status() {
            reqwest::StatusCode::OK => {
                let contracts_response = response.json::<ContractsResponse>().await?;
                if contracts_response.success {
                    Ok(contracts_response.contracts)
                } else {
                    Err(ProjectXError::ValidationError(format!("Failed to search contracts: {}", contracts_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Search contracts status code not ok: {}", response.status()))),
        }
    }

    pub async fn get_bars(
        &self,
        contract_id: &str,
        params: GetBarsParams,
    ) -> Result<Vec<Bar>, ProjectXError> {
        if self.session_token.is_none() {
            return Err(ProjectXError::MissingTokenError("No active session, must authenticate first".into()));
        }

        let request_data = GetBarsRequest {
            contract_id,
            live: self.live,
            start_time: &params.start_time,
            end_time: &params.end_time,
            unit: params.unit.into(),
            unit_number: params.unit_number,
            limit: params.limit,
            include_partial_bar: params.include_partial_bar,
        };

        let client = reqwest::Client::new();
        let response = client.post(format!("{}{}", self.api_urls.api_endpoint(), "/api/History/retrieveBars"))
            .json(&request_data)
            .bearer_auth(self.session_token.as_ref().unwrap())
            .send()
            .await?;

        match response.status() {
            reqwest::StatusCode::OK => {
                let bars_response = response.json::<BarsResponse>().await?;
                if bars_response.success {
                    Ok(bars_response.bars)
                } else {
                    Err(ProjectXError::ValidationError(format!("Failed to fetch bars: {}", bars_response.error_message.unwrap_or_else(|| "Unknown error".into()))))
                }
            }
            _ => Err(ProjectXError::ValidationError(format!("Fetch bars status code not ok: {}", response.status()))),
        }
    }

    /// Returns the API URLs for the specified firm.
    pub fn get_api_urls(&self) -> &types::ApiUrls {
        &self.api_urls
    }

}

/// A builder for creating a `ProjectX` instance.
pub struct ProjectXBuilder {
    firm: Option<types::Firm>,
    username: Option<String>,
    api_key: Option<String>,
    live: bool,
}

/// A builder for creating a `ProjectX` instance.
impl ProjectXBuilder {
    pub fn new() -> ProjectXBuilder {
        ProjectXBuilder {
            firm: None,
            username: None,
            api_key: None,
            live: false,
        }
    }

    /// Sets the firm for the `ProjectX` instance.
    /// Defaults to `Firm::TopstepX` if not set.
    pub fn firm(mut self, firm: types::Firm) -> ProjectXBuilder {
        self.firm = Some(firm);
        self
    }

    /// Sets the API username for the `ProjectX` instance.
    pub fn username(mut self, username: &str) -> ProjectXBuilder {
        self.username = Some(username.into());
        self
    }

    /// Sets the API key for the `ProjectX` instance.
    pub fn api_key(mut self, api_key: &str) -> ProjectXBuilder {
        self.api_key = Some(api_key.into());
        self
    }

    /// Sets whether to use live data or not for the `ProjectX` instance.
    /// Only use if you have a live account and are authorized to access live data.
    pub fn live(mut self, live: bool) -> ProjectXBuilder {
        self.live = live;
        self
    }

    /// Builds the `ProjectX` instance with the provided configuration.
    pub fn build(self) -> ProjectX {
        ProjectX {
            username: self.username.unwrap_or_else(|| panic!("Username must be provided")),
            api_key: self.api_key.unwrap_or_else(|| panic!("API key must be provided")),
            last_authenticated: None,
            api_urls: types::get_api_urls(self.firm.unwrap_or(types::Firm::TopstepX)),
            session_token: None,
            live: self.live,
        }
    }
}
