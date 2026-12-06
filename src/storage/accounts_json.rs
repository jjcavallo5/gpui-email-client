use crate::app::entities::account_store::{Account, AccountProvider};
use serde::{Deserialize, Serialize};
use std::{
  fs::{self, File},
  io::BufReader,
  path::PathBuf,
};
use thiserror::Error;

#[derive(Serialize, Deserialize)]
pub struct SavedAccount {
  pub account_id: String,
  pub provider: AccountProvider,
  pub name: String,
  pub keychain_url: String,
  pub refresh_token_expiration: u64,
}

#[derive(Serialize, Deserialize)]
pub struct AccountsJSON {
  pub accounts: Vec<SavedAccount>,
}

#[derive(Debug, Error)]
pub enum AccountJsonError {
  #[error("Failed to resolve home dir")]
  UnresolvedHomeDir,

  #[error("Failed to create ~/.packet directory")]
  DirectoryCreationError,

  #[error("Failed to write file")]
  FileWriteError,
}

#[derive(Debug, Error)]
pub enum StoreAccountError {
  #[error("Failed to access accounts.json: {0}")]
  AccountJsonError(#[from] AccountJsonError),

  #[error("Error reading file: {0}")]
  FileReadError(#[from] std::io::Error),

  #[error("Accounts json file malformed: {0}")]
  MalformedFile(#[from] serde_json::Error),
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
  if let Some(dir_to_create) = path.parent() {
    fs::create_dir_all(&dir_to_create).map_err(|_| AccountJsonError::DirectoryCreationError)?;
  }
  return fs::write(path, &to_write).map_err(|_| AccountJsonError::FileWriteError);
}

pub fn read_accounts_json() -> Result<AccountsJSON, StoreAccountError> {
  let path = account_json_path()?;
  let file = File::open(&path)?;
  let rdr = BufReader::new(&file);
  let accounts_json: AccountsJSON = serde_json::from_reader(rdr)?;
  Ok(accounts_json)
}

#[allow(dead_code)]
pub fn store_account(
  acct: &Account,
  keychain_url: &str,
  refresh_token_expiration: u64,
) -> Result<(), StoreAccountError> {
  // 1. Create account json (no-op if exists)
  let path = account_json_path()?;
  create_account_json(&path)?;

  // 2. Read it
  let mut accounts_json = read_accounts_json()?;

  // 3. Add the new account
  let new_account = SavedAccount {
    account_id: acct.account_id.clone(),
    provider: acct.provider.clone(),
    name: acct.name.clone(),
    keychain_url: keychain_url.into(),
    refresh_token_expiration,
  };
  accounts_json.accounts.push(new_account);

  // 4. Write it back to file
  let to_write = serde_json::to_string_pretty(&accounts_json).unwrap();
  fs::write(path, &to_write)?;

  Ok(())
}
