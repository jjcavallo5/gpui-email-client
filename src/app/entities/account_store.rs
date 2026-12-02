#[allow(dead_code)]
enum AccountProvider {
  Google,
  Microsoft,
}

#[allow(dead_code)]
struct Account {
  provider: AccountProvider,
  name: String,
}

#[allow(dead_code)]
pub struct AccountStore {
  accounts: Vec<Account>,
}

impl AccountStore {
  pub fn new() -> Self {
    return Self { accounts: vec![] };
  }
}
