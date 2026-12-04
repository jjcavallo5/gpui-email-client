use std::{fs, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{app::entities::account_store::Account, auth::schemas::GoogleOAuthTokenResult};

#[derive(Serialize, Deserialize)]
struct AccountsJSON {
  accounts: Vec<Account>,
}

fn create_account_json() -> Result<(), std::io::Error> {
  let path = Path::new("~/.packet/accounts.json");
  if path.exists() {
    return;
  }

  let contents = AccountsJSON { accounts: vec![] };
  let to_write = serde_json::to_string_pretty(&contents).unwrap();
  fs::write(path, &to_write)
}

#[allow(dead_code)]
pub fn save_account(oauth_resp: &GoogleOAuthTokenResult, account: &Account) {
  // 1. Create account json (no-op if exists)
  create_account_json();

  // 2. Read it
}
