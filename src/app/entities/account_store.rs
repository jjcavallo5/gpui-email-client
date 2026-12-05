use gpui_kit::{AsyncApp, Task};
use serde::{Deserialize, Serialize};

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
}
