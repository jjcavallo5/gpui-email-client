use crate::app::entities::account_store::{Account, AccountProvider, AccountStore};
use crate::app::sidebar;
use crate::auth::accounts::save_account;
use crate::auth::api::get_google_user_profile;
use crate::auth::server::{self, GoogleOAuthError};
use gpui_kit::accesskit::Uuid;
use gpui_kit::component::{button::Button, label::Label, ActiveTheme};
use gpui_kit::*;

pub struct Home {
  signing_in: bool,
  error: Option<String>,

  account_store: Entity<AccountStore>,
  _account_store_sub: Subscription,
}

impl Home {
  pub fn new(account_store: Entity<AccountStore>, cx: &mut Context<Self>) -> Self {
    let _account_store_sub = cx.observe(&account_store, |_, _, cx| cx.notify());
    Self {
      account_store,
      _account_store_sub,
      signing_in: false,
      error: None,
    }
  }

  fn sign_in(self: &mut Self, cx: &mut Context<Self>) {
    self.signing_in = true;
    self.error = None;
    cx.notify();

    cx.spawn(async move |this, cx| {
      let callback = |url: String| cx.update(|cx| cx.open_url(&url));
      let result = server::google_oauth_flow(callback).await;
      let err_text = result.as_ref().err().map(|err| err.to_string());
      let _ = this.update(cx, |home, cx| {
        home.signing_in = false;
        home.error = err_text;
        cx.notify();
      });

      if let Err(_) = result {
        return;
      }

      let oauth_result = result.unwrap();
      let user_profile = get_google_user_profile(&oauth_result.access_token).await;
      if let Err(_) = user_profile {
        return;
      }

      let account = Account {
        account_id: Uuid::new_v4().to_string(),
        provider: AccountProvider::Google,
        name: user_profile.unwrap().emailAddress,
      };

      let _ = cx.update(|cx| {
        cx.write_credentials(
          format!("com.packet.email/oauth/{}", &account.account_id).as_str(),
          &account.name,
          &oauth_result.refresh_token.as_bytes(),
        )
      });
      save_account(&oauth_result, &account);

      let _ = this.update(cx, |home, cx| {
        home.account_store.update(cx, |store, cx| {
          store.accounts.push(account);
          cx.notify();
        });
        cx.notify();
      });
    })
    .detach();
  }
}

impl Render for Home {
  fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let error = self.error.clone();

    div()
      .size_full()
      .bg(cx.theme().background)
      .flex()
      .flex_row()
      .items_center()
      .justify_center()
      .gap_2()
      .child(sidebar::AppSidebar)
      .child(
        div()
          .flex_1()
          .flex_col()
          .items_center()
          .justify_center()
          .child(Label::new("Hello"))
          .child(
            Button::new("hello")
              .label("Click Me!")
              .on_click(cx.listener(|home, _, _, cx| home.sign_in(cx))),
          )
          .children(error.map(|err| div().text_color(cx.theme().red).child(Label::new(err)))),
      )
      .children(
        self
          .account_store
          .read(cx)
          .accounts
          .iter()
          .map(|a| div().child(Label::new(format!("{}", a.name)))),
      )
  }
}
