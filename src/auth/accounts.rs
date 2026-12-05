use std::{
  fs::{self, File},
  io::BufReader,
  path::PathBuf,
};

use gpui_kit::App;
use serde::{Deserialize, Serialize};
use serde_json;
use thiserror::Error;

use crate::{
  app::entities::account_store::{Account, AccountProvider},
  auth::schemas::GoogleOAuthTokenResult,
};

#[derive(Serialize, Deserialize)]
struct SavedAccount {
  account_id: String,
  provider: AccountProvider,
  name: String,
  keychain_url: String,
  refresh_token_expiration: u64,
}

#[derive(Serialize, Deserialize)]
struct AccountsJSON {
  accounts: Vec<SavedAccount>,
}

#[derive(Debug, Error)]
pub enum AccountJsonError {
  #[error("Failed to resolve home dir")]
  UnresolvedHomeDir,
  #[error("Failed to write file")]
  FileWriteError,
}

#[derive(Debug, Error)]
pub enum KeychainError {
  #[error("Failed to write to keychain")]
  WriteError,
  #[error("Failed to delete from keychain")]
  DeleteError,
}

#[derive(Debug, Error)]
pub enum SaveAccountError {
  #[error("Failed to access accounts.json")]
  AccountJsonError(#[from] AccountJsonError),

  #[error("Error reading file")]
  FileReadError(#[from] std::io::Error),

  #[error("Accounts json file malformed")]
  MalformedFile(#[from] serde_json::Error),

  #[error("Failed to connect to keychain")]
  KeychainError(#[from] KeychainError),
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

fn keychain_url(account_id: &str) -> String {
  format!("com.packet.email/oauth/{}", &account_id)
}

async fn store_refresh_token(
  cx: &mut App,
  token: &str,
  acct: &Account,
) -> Result<(), KeychainError> {
  let url = keychain_url(&acct.account_id);
  cx.write_credentials(&url, &acct.name, token.as_bytes())
    .await
    .map_err(|_| KeychainError::WriteError)
}

async fn remove_refresh_token(cx: &mut App, account_id: &str) -> Result<(), KeychainError> {
  let url = keychain_url(account_id);
  cx.delete_credentials(&url)
    .await
    .map_err(|_| KeychainError::DeleteError)
}

pub async fn save_account(
  cx: &mut App,
  oauth_resp: &GoogleOAuthTokenResult,
  account: &Account,
) -> Result<(), SaveAccountError> {
  // 1. Create account json (no-op if exists)
  let path = account_json_path()?;
  create_account_json(&path)?;

  // 2. Read it
  let file = File::open(&path)?;
  let rdr = BufReader::new(&file);
  let mut accounts_json: AccountsJSON = serde_json::from_reader(rdr)?;

  // 3. Add the new account
  let new_account = SavedAccount {
    account_id: account.account_id.clone(),
    provider: account.provider.clone(),
    name: account.name.clone(),
    keychain_url: keychain_url(&account.account_id),
    refresh_token_expiration: oauth_resp.refresh_token_expires_in,
  };
  accounts_json.accounts.push(new_account);

  // 4. Store credentials
  store_refresh_token(cx, &oauth_resp.refresh_token, &account).await?;

  // 5. Write it back to file
  let to_write = serde_json::to_string_pretty(&accounts_json).unwrap();
  match fs::write(path, &to_write) {
    Ok(_) => Ok(()),
    Err(e) => {
      remove_refresh_token(cx, &account.account_id).await?;
      Err(SaveAccountError::FileReadError(e))
    }
  }
}
