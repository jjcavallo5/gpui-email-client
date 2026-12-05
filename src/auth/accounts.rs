use std::{fs, path::Path, path::PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{app::entities::account_store::Account, auth::schemas::GoogleOAuthTokenResult};

#[derive(Serialize, Deserialize)]
struct AccountsJSON {
  accounts: Vec<Account>,
}

struct AccountJsonError;

fn home_dir() -> Option<PathBuf> {
  std::env::var_os("HOME")
    .or_else(|| std::env::var_os("USERPROFILE"))
    .map(PathBuf::from)
}

fn create_account_json() -> Result<(), AccountJsonError> {
  let Some(home) = home_dir() else {
    return Err(AccountJsonError);
  };

  let path = home.join(".packet/accounts.json");

  if path.exists() {
    return Ok(());
  }

  let contents = AccountsJSON { accounts: vec![] };
  let to_write = serde_json::to_string_pretty(&contents).unwrap();
  return fs::write(path, &to_write).map_err(|_| AccountJsonError);
}

#[allow(dead_code)]
pub fn save_account(oauth_resp: &GoogleOAuthTokenResult, account: &Account) {
  // 1. Create account json (no-op if exists)
  create_account_json();

  // 2. Read it
}
