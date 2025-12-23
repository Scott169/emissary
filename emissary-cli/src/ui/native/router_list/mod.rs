use iced::{Color, advanced::graphics::core::Element, widget::{Column, Container, Text, row}};

use crate::ui::native::{RouterUi, types::Message, utils::tab_button};

impl RouterUi {
    pub fn router_list(&self) -> Element<'_, Message> {
        let title = Container::new(
            Column::new()
            .push(Text::new("Router List").size(24).color(Color::WHITE))
            .push(
                Text::new("View and manage all the known routers")
                    .size(16)
                    .color(Color::from_rgb(0.8392, 0.8392, 0.8392)),
            ).spacing(5),
        );
        let tabs = row![
            tab_button(tab, active, handle, label)
        ];
    }
}