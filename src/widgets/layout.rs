use anyhow::Result;
use gtk::prelude::*;
use std::cell::RefCell;
use barricade_sdk::system_connect::layout::LayoutNiri as Lib;
use barricade_sdk::widget_manage::widget::ActionWidgetTrait;

#[derive(Debug, Clone)]
pub struct Layout {
    pub trigger: gtk::Button,
    pub text: gtk::Label,
}
impl ActionWidgetTrait for Layout {
    fn new(popup: Option<String>) -> Result<Self> {
        let (container, trigger) = Self::make_trigger();

        let text = gtk::Label::new(Some("??"));
        container.set_child(Some(&text));
        Self::attach_click_command(&trigger, popup);
        let mut layout = Self {
            trigger: trigger.clone(),
            text,
        };
        layout.update()?;
        Ok(layout)
    }
    fn update(&mut self) -> Result<()> {
        self.text.set_label(&Lib::get_layout()?.current_layout_short);
        Ok(())
    }
}
