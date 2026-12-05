use crate::app::entities::account_store::{Account, AccountProvider, AccountStore};
use crate::app::sidebar;
use crate::auth::accounts::save_account;
use crate::auth::api::get_google_user_profile;
use crate::auth::server;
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

    let add_acct_task = self.account_store.update(cx, |store, cx| {
      store.add_account(cx, AccountProvider::Google)
    });

    cx.spawn(async move |home, cx| {
      let result = add_acct_task.await;
      let _ = home.update(cx, |home, cx| {
        home.signing_in = false;
        home.error = result.err().map(|e| e.to_string());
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
