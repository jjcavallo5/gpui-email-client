mod app;
mod auth;
mod storage;

use app::entities::account_store::AccountStore;
use app::home::Home;
use gpui_kit::component::{Theme, ThemeRegistry};
use gpui_kit::*;

#[tokio::main]
async fn main() {
  application().with_assets(assets::Assets).run(|cx| {
    init(cx);

    let store = cx.new(|_| AccountStore::new());

    ThemeRegistry::global_mut(cx)
      .load_themes_from_str(include_str!("../themes/tokyo.json"))
      .expect("Failed to parse theme");

    let theme_cfg = ThemeRegistry::global(cx)
      .themes()
      .get("Tokyo Night")
      .cloned()
      .expect("Failed to load theme");

    Theme::update(cx, |current| current.apply_config(&theme_cfg));
    open_window(WindowOptions::default(), cx, |_, cx| {
      cx.new(|cx| Home::new(store, cx))
    })
    .expect("Failed to open app");
  });
}
