use anyhow::{Result,Error};
use gtk::glib;
use gtk::glib::clone;
use gtk::prelude::*;

use barricade_sdk::system_connect::battery::Battery as Lib;
use barricade_sdk::widget_manage::widget::ActionWidgetTrait;

#[derive(Clone)]
pub struct Battery {
    pub trigger: gtk::Button,
    indicator: gtk::Image,
    text: gtk::Label,
}

impl ActionWidgetTrait for Battery {
    fn new(popup: Option<String>) -> Result<Self> {
        let (container, trigger) = Self::make_trigger();

        let indicator = gtk::Image::builder()
            .icon_name("battery-full-symbolic")
            .build();

        let revealer = gtk::Revealer::new();
        revealer.set_transition_type(gtk::RevealerTransitionType::SlideRight);
        revealer.set_transition_duration(300);
        revealer.set_reveal_child(false); // Изначально скрыто

        let text = gtk::Label::builder().label("100%").build();

        revealer.add(&text);

        // Собираем всё в container
        container.pack_start(&indicator, false, false, 0);
        container.pack_start(&revealer, false, false, 0);


        // Сигналы
        trigger.connect_enter_notify_event(
            clone!(@weak revealer => @default-return glib::Propagation::Proceed, move |_, _| {
                revealer.set_reveal_child(true);
                glib::Propagation::Proceed
            }),
        );

        trigger.connect_leave_notify_event(
            clone!(@weak revealer => @default-return glib::Propagation::Proceed, move |_, _| {
                revealer.set_reveal_child(false);
                glib::Propagation::Proceed
            }),
        );
        Self::attach_click_command(&trigger, popup);
        Ok(Self {
            trigger,
            indicator,
            text,
        })
    }
    fn update(&mut self) -> Result<()> {
        if Lib::get_capacity()? == -1 {
            self.trigger.set_visible(false);
            return Ok(());
        } else {
            self.trigger.set_visible(true);
            self.text
                .set_label(&format!("{}%", Lib::get_capacity()?.to_string()));
            self.indicator.set_from_icon_name(
                Some(&Lib::get_icon_name()?),
                gtk::IconSize::Button,
            );
        }
        Ok(())
    }
}
