use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use crate::widgets::widget_collector::Placer;
use barricade_sdk::widget_manage::parcer::ElementPos;
use barricade_sdk::window_manage::ui::UiTemplate;
use barricade_sdk::widget_manage::widget::WidgetTrait;

pub struct Ui {}

impl UiTemplate for Ui {
    fn new(
        window: &gtk::ApplicationWindow,
        app: &gtk::Application,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // создадим контейнер для добавления в него всей остальной порнографии
        // применим grid чтобы можно было ровно рапсполложить элементы слева, справа и по центру
        let main_container = Self::create_container("barricade_statusbar_background".to_string(),window);
        // генерируем контейнеры для расположения в них виджетов, далее обращаемся только к ним
        let left_container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        left_container.set_halign(gtk::Align::Start);
        main_container.attach(&left_container, 0, 0, 1, 1);
        let center_container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        center_container.set_halign(gtk::Align::Center);
        center_container.set_hexpand(true);
        main_container.attach(&center_container, 1, 0, 1, 1);
        let right_container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        right_container.set_halign(gtk::Align::End);
        main_container.attach(&right_container, 2, 0, 1, 1);


        // карта нашей панели для плейсера
        let containers = [
            (ElementPos::Left, &left_container),
            (ElementPos::Center, &center_container),
            (ElementPos::Right, &right_container),
        ];
        let placer = Placer::new(&containers)?;
        // управление таймерами

        let timeout_structs: Vec<Rc<RefCell<dyn WidgetTrait>>> = vec![
            Rc::new(RefCell::new(placer)) as Rc<RefCell<dyn WidgetTrait>>,];
        Self::add_timeout(500, timeout_structs);
        Ok(Self {})
    }
}
