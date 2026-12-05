use gpui_kit::{App, AsyncApp, Task};
use thiserror::Error;

use crate::{
  app::entities::account_store::Account,
  auth::schemas::GoogleOAuthTokenResult,
  storage::accounts_json::{self, StoreAccountError},
};

fn keychain_url(account_id: &str) -> String {
  format!("com.packet.email/oauth/{}", &account_id)
}

fn store_refresh_token(cx: &App, token: &str, acct: &Account) -> Task<anyhow::Result<()>> {
  let url = keychain_url(&acct.account_id);
  cx.write_credentials(&url, &acct.name, token.as_bytes())
}

fn remove_refresh_token(cx: &App, account_id: &str) -> Task<anyhow::Result<()>> {
  let url = keychain_url(account_id);
  cx.delete_credentials(&url)
}

#[derive(Debug, Error)]
pub enum SaveAccountError {
  #[error("Failed to write credentials")]
  CredentialsError,

  #[error("Failed to save account: {0}")]
  StorageError(#[from] StoreAccountError),
}

pub async fn save_account(
  cx: &mut AsyncApp,
  oauth_resp: &GoogleOAuthTokenResult,
  account: &Account,
) -> Result<(), SaveAccountError> {
  // 1. Store credentials
  let task_store_creds =
    cx.update(|cx| store_refresh_token(cx, &oauth_resp.refresh_token, &account));
  task_store_creds
    .await
    .map_err(|_| SaveAccountError::CredentialsError)?;

  // 2. Save to disk
  let url = keychain_url(&account.account_id);
  match accounts_json::store_account(&account, &url, oauth_resp.refresh_token_expires_in) {
    Ok(res) => Ok(res),
    Err(e) => {
      let remove_task = cx.update(|cx| remove_refresh_token(cx, &account.account_id));
      remove_task
        .await
        .map_err(|_| SaveAccountError::CredentialsError)?;
      Err(SaveAccountError::StorageError(e))
    }
  }
}
