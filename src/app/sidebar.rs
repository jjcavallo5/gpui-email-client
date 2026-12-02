use gpui_kit::component::sidebar::{Sidebar, SidebarHeader};
use gpui_kit::component::{IconName, sidebar::*};
use gpui_kit::*;

#[derive(IntoElement)]
pub struct AppSidebar;

impl RenderOnce for AppSidebar {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    Sidebar::new("left-sidebar")
      .header(SidebarHeader::new().child("Packet"))
      .child(
        SidebarGroup::new("Accounts").child(
          SidebarMenu::new()
            .child(
              SidebarMenuItem::new("Dashboard")
                .icon(IconName::LayoutDashboard)
                .on_click(|_, _, _| println!("Dashboard clicked")),
            )
            .child(
              SidebarMenuItem::new("Add Account")
                .icon(IconName::Settings)
                .on_click(|_, _, _| println!("Settings clicked")),
            ),
        ),
      )
      .footer(SidebarFooter::new().child("User Profile"))
  }
}
