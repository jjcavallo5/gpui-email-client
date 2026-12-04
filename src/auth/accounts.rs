use crate::{app::entities::account_store::Account, auth::schemas::GoogleOAuthTokenResult};

pub fn save_account(oauth_resp: &GoogleOAuthTokenResult, account: &Account) {}
