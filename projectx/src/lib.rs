use http::{Request, Response};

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
}

impl ProjectX {
    pub fn new(firm: Firm, username: String, api_key: String) -> Self {
        Self {
            firm,
            username,
            api_key,
            last_authenticated: None,
            api_urls: get_api_urls(firm),
        }
    }

    /// Authenticates the user with the username and API key provided in the constructor.
    /// The session token expires after 24 hours at which point the user must be re-authenticated.
    pub fn authenticate(&mut self) {
        self.last_authenticated = Some(std::time::SystemTime::now());
    }

    /// Returns the last time the user was authenticated, or None if the user has never been authenticated.
    pub fn get_last_authenticated(&self) -> Option<std::time::SystemTime> {
        self.last_authenticated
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

// #[cfg(test)]
// mod tests {
//     use super::*;

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
// }
