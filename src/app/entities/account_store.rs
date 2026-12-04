#[allow(dead_code)]
pub enum AccountProvider {
  Google,
  Microsoft,
}

#[allow(dead_code)]
pub struct Account {
  pub account_id: String,
  pub provider: AccountProvider,
  pub name: String,
}

#[allow(dead_code)]
pub struct AccountStore {
  pub accounts: Vec<Account>,
}

impl AccountStore {
  pub fn new() -> Self {
    return Self { accounts: vec![] };
  }
}
