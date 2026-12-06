use gpui_kit::{Context, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
  auth::{schemas::OAuthError, server},
  storage::accounts_json::{self, read_accounts_json, StoreAccountError},
};

#[derive(Serialize, Deserialize, Clone)]
pub enum AccountProvider {
  Google,
  Microsoft,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Account {
  pub account_id: String,
  pub provider: AccountProvider,
  pub name: String,
}

#[derive(Debug, Error)]
pub enum SaveAccountError {
  #[error("Failed to write credentials")]
  CredentialsError,

  #[error("Failed to save account: {0}")]
  StorageError(#[from] StoreAccountError),
}

#[derive(Debug, Error)]
pub enum AddAccountError {
  #[error("Failed to authenticate: {0}")]
  AuthenticationError(#[from] OAuthError),

  #[error("Failed to save account: {0}")]
  SaveAccountError(#[from] SaveAccountError),
}

#[derive(Clone, Copy)]
struct TokenManager;

impl TokenManager {
  fn new() -> Self {
    Self
  }

  fn keychain_url(&self, account_id: &str) -> String {
    format!("com.packet.email/oauth/{}", &account_id)
  }
}

pub struct AccountStore {
  pub accounts: Vec<Account>,
  token_manager: TokenManager,
}

impl AccountStore {
  pub fn new() -> Self {
    let accounts = match Self::get_accounts() {
      Ok(accts) => accts,
      Err(_) => vec![],
    };
    return Self {
      accounts,
      token_manager: TokenManager::new(),
    };
  }

  fn get_accounts() -> Result<Vec<Account>, StoreAccountError> {
    let res = read_accounts_json()?;
    let accounts: Vec<Account> = res
      .accounts
      .into_iter()
      .map(|acct| Account {
        account_id: acct.account_id,
        provider: acct.provider,
        name: acct.name,
      })
      .collect();
    Ok(accounts)
  }

  pub fn add_account(
    &self,
    cx: &mut Context<Self>,
    provider: AccountProvider,
  ) -> Task<Result<(), AddAccountError>> {
    let token_manager = self.token_manager;
    cx.spawn(async move |store, async_cx| {
      // 1. OAuth Flow
      let callback = |url: String| async_cx.update(|cx| cx.open_url(&url));
      let (account, oauth_result) = match provider {
        AccountProvider::Google => server::google_oauth_flow(callback).await,
        AccountProvider::Microsoft => panic!("Not implemented yet!"),
      }?;

      // 2. Save credentials
      let keychain_url = token_manager.keychain_url(&account.account_id);
      async_cx
        .update(|cx| {
          cx.write_credentials(
            &keychain_url,
            &account.name,
            &oauth_result.refresh_token.as_bytes(),
          )
        })
        .await
        .map_err(|_| SaveAccountError::CredentialsError)?;

      // 3. Write json
      match accounts_json::store_account(
        &account,
        &keychain_url,
        oauth_result.refresh_token_expires_in,
      ) {
        Ok(res) => Ok(res),
        Err(e) => {
          let remove_task = async_cx.update(|cx| cx.delete_credentials(&keychain_url));
          remove_task
            .await
            .map_err(|_| SaveAccountError::CredentialsError)?;
          Err(SaveAccountError::StorageError(e))
        }
      }?;

      // 4. Update state
      let _ = store.update(async_cx, |store, store_cx| {
        store.accounts.push(account);
        store_cx.notify();
      });

      Ok(())
    })
  }
}
