use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::{app::entities::account_store::Account, auth::schemas::GoogleOAuthTokenResult};

#[derive(Serialize, Deserialize)]
struct AccountsJSON {
  accounts: Vec<Account>,
}

#[derive(Debug, Error)]
pub enum AccountJsonError {
  #[error("Failed to resolve home dir")]
  UnresolvedHomeDir,
  #[error("Failed to write file")]
  FileWriteError,
}

#[derive(Debug, Error)]
pub enum SaveAccountError {
  #[error("Failed to access accounts.json")]
  AccountJsonError(#[from] AccountJsonError),
}

fn home_dir() -> Option<PathBuf> {
  std::env::var_os("HOME")
    .or_else(|| std::env::var_os("USERPROFILE"))
    .map(PathBuf::from)
}

fn account_json_path() -> Result<PathBuf, AccountJsonError> {
  let Some(home) = home_dir() else {
    return Err(AccountJsonError::UnresolvedHomeDir);
  };
  Ok(home.join(".packet/accounts.json"))
}

fn create_account_json(path: &PathBuf) -> Result<(), AccountJsonError> {
  if path.exists() {
    return Ok(());
  }
  let contents = AccountsJSON { accounts: vec![] };
  let to_write = serde_json::to_string_pretty(&contents).unwrap();
  return fs::write(path, &to_write).map_err(|_| AccountJsonError::FileWriteError);
}

#[allow(dead_code)]
pub fn save_account(
  oauth_resp: &GoogleOAuthTokenResult,
  account: &Account,
) -> Result<(), SaveAccountError> {
  // 1. Create account json (no-op if exists)
  let path = account_json_path()?;
  create_account_json(&path)?;

  // 2. Read it
  path.into_string();

  Ok(())
}
