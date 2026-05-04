use projectx::{Firm, ProjectX};

fn main() {
    let mut projectx = ProjectX::new(Firm::TopstepX, "user1".into(), "api_key_1".into());
    projectx.authenticate();
    let last_authenticated = projectx.get_last_authenticated();
    println!("Last authenticated: {:?}", last_authenticated);
    let api_urls = projectx.get_api_urls();
    println!("API URLs: {:?}", api_urls);
}