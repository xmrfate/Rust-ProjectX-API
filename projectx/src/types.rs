
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug)]
pub enum LoginStatusCodes {
    Success = 0,
    UserNotFound = 1,
    PasswordVerificationFailed = 2,
    InvalidCredentials = 3,
    AppNotFound = 4,
    AppVerificationFailed = 5,
    InvalidDevice = 6,
    AgreementsNotSigned = 7,
    UnknownError = 8,
    ApiSubscriptionNotFound = 9,
    ApiKeyAuthenticationDisabled = 10
}

impl TryFrom<u32> for LoginStatusCodes {
    type Error = ();

    fn try_from(v: u32) -> Result<Self, Self::Error> {
        match v {
            x if x == LoginStatusCodes::Success as u32 => Ok(LoginStatusCodes::Success),
            x if x == LoginStatusCodes::UserNotFound as u32 => Ok(LoginStatusCodes::UserNotFound),
            x if x == LoginStatusCodes::PasswordVerificationFailed as u32 => Ok(LoginStatusCodes::PasswordVerificationFailed),
            x if x == LoginStatusCodes::InvalidCredentials as u32 => Ok(LoginStatusCodes::InvalidCredentials),
            x if x == LoginStatusCodes::AppNotFound as u32 => Ok(LoginStatusCodes::AppNotFound),
            x if x == LoginStatusCodes::AppVerificationFailed as u32 => Ok(LoginStatusCodes::AppVerificationFailed),
            x if x == LoginStatusCodes::InvalidDevice as u32 => Ok(LoginStatusCodes::InvalidDevice),
            x if x == LoginStatusCodes::AgreementsNotSigned as u32 => Ok(LoginStatusCodes::AgreementsNotSigned),
            x if x == LoginStatusCodes::UnknownError as u32 => Ok(LoginStatusCodes::UnknownError),
            x if x == LoginStatusCodes::ApiSubscriptionNotFound as u32 => Ok(LoginStatusCodes::ApiSubscriptionNotFound),
            x if x == LoginStatusCodes::ApiKeyAuthenticationDisabled as u32 => Ok(LoginStatusCodes::ApiKeyAuthenticationDisabled),
            _ => Err(()),
        }
    }
}

impl Display for LoginStatusCodes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let description = match self {
            LoginStatusCodes::Success => "Success",
            LoginStatusCodes::UserNotFound => "User not found",
            LoginStatusCodes::PasswordVerificationFailed => "Password verification failed",
            LoginStatusCodes::InvalidCredentials => "Invalid credentials",
            LoginStatusCodes::AppNotFound => "App not found",
            LoginStatusCodes::AppVerificationFailed => "App verification failed",
            LoginStatusCodes::InvalidDevice => "Invalid device",
            LoginStatusCodes::AgreementsNotSigned => "Agreements not signed",
            LoginStatusCodes::UnknownError => "Unknown error",
            LoginStatusCodes::ApiSubscriptionNotFound => "API subscription not found",
            LoginStatusCodes::ApiKeyAuthenticationDisabled => "API key authentication disabled",
        };
        write!(f, "{}", description)
    }
}

#[derive(Debug)]
pub enum ValidationStatusCodes {
    Success = 0,
    InvalidSession = 1,
    SessionNotFound = 2,
    ExpiredToken = 3,
    UnknownError = 4
}

impl TryFrom<u32> for ValidationStatusCodes {
    type Error = ();

    fn try_from(v: u32) -> Result<Self, Self::Error> {
        match v {
            x if x == ValidationStatusCodes::Success as u32 => Ok(ValidationStatusCodes::Success),
            x if x == ValidationStatusCodes::InvalidSession as u32 => Ok(ValidationStatusCodes::InvalidSession),
            x if x == ValidationStatusCodes::SessionNotFound as u32 => Ok(ValidationStatusCodes::SessionNotFound),
            x if x == ValidationStatusCodes::ExpiredToken as u32 => Ok(ValidationStatusCodes::ExpiredToken),
            x if x == ValidationStatusCodes::UnknownError as u32 => Ok(ValidationStatusCodes::UnknownError),
            _ => Err(()),
        }
    }
}

impl Display for ValidationStatusCodes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let description = match self {
            ValidationStatusCodes::Success => "Success",
            ValidationStatusCodes::InvalidSession => "Invalid session",
            ValidationStatusCodes::SessionNotFound => "Session not found",
            ValidationStatusCodes::ExpiredToken => "Expired token",
            ValidationStatusCodes::UnknownError => "Unknown error",
        };
        write!(f, "{}", description)
    }
}

/// Indicates the trading firm to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Firm {
    TopstepX,
    TheFuturesDesk
}

/// A struct that holds the API URLs for a specific firm.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApiUrls {
    api_endpoint: String,
    user_hub_endpoint: String,
    market_hub_endpoint: String,
}

impl ApiUrls {
    /// Returns the API endpoint URL.
    pub fn api_endpoint(&self) -> &str {
        &self.api_endpoint
    }

    /// Returns the user hub endpoint URL.
    pub fn user_hub_endpoint(&self) -> &str {
        &self.user_hub_endpoint
    }

    /// Returns the market hub endpoint URL.
    pub fn market_hub_endpoint(&self) -> &str {
        &self.market_hub_endpoint
    }
}

/// Based on supported firms, returns the appropriate API URLs for the given firm.
pub fn get_api_urls(firm: Firm) -> ApiUrls {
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