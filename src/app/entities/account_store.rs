use gpui_kit::{AsyncApp, Context, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::auth::{
  accounts::{save_account, SaveAccountError},
  schemas::OAuthError,
  server,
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
pub enum AddAccountError {
  #[error("Failed to authenticate: {0}")]
  AuthenticationError(#[from] OAuthError),

  #[error("Failed to save account: {0}")]
  SaveAccountError(#[from] SaveAccountError),
}

struct TokenManager;

impl TokenManager {
  fn new() -> Self {
    Self
  }

  fn keychain_url(&self, account_id: &str) -> String {
    format!("com.packet.email/oauth/{}", &account_id)
  }

  async fn store_refresh_token(
    &self,
    cx: &AsyncApp,
    token: &str,
    acct: &Account,
  ) -> Result<String, anyhow::Error> {
    let url = self.keychain_url(&acct.account_id);
    let task = cx.update(|cx| cx.write_credentials(&url, &acct.name, token.as_bytes()));
    task.await?;
    Ok(url)
  }

  async fn remove_refresh_token(cx: &AsyncApp, url: &str) -> Result<(), anyhow::Error> {
    let task = cx.update(|cx| cx.delete_credentials(&url));
    task.await?;
    Ok(())
  }
}

pub struct AccountStore {
  pub accounts: Vec<Account>,
  token_manager: TokenManager,
}

impl AccountStore {
  pub fn new() -> Self {
    return Self {
      accounts: vec![],
      token_manager: TokenManager::new(),
    };
  }

  pub fn add_account(
    &self,
    cx: &mut Context<Self>,
    provider: AccountProvider,
  ) -> Task<Result<(), AddAccountError>> {
    cx.spawn(async move |store, async_cx| {
      let callback = |url: String| async_cx.update(|cx| cx.open_url(&url));
      let (account, oauth_result) = match provider {
        AccountProvider::Google => server::google_oauth_flow(callback).await,
        AccountProvider::Microsoft => panic!("Not implemented yet!"),
      }?;

      save_account(async_cx, &oauth_result, &account).await?;

      store.update(async_cx, |store, store_cx| {
        store.accounts.push(account);
        store_cx.notify();
      });

      Ok(())
    })
  }
}
