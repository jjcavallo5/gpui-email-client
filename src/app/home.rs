use crate::app::sidebar;
use crate::auth::server;
use gpui_kit::component::{button::Button, label::Label, ActiveTheme};
use gpui_kit::*;

pub struct Home {
    signing_in: bool,
    error: Option<String>,
}

impl Home {
    pub fn new() -> Self {
        Self {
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
            let _ = this.update(cx, |home, cx| {
                home.signing_in = false;
                home.error = result.err().map(|err| err.to_string());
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
                    .children(
                        error.map(|err| div().text_color(cx.theme().red).child(Label::new(err))),
                    ),
            )
    }
}
