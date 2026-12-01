use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use gtk::prelude::*;
use gtk::{CssProvider, StyleContext, Application, ApplicationWindow, glib, gdk};

use ui::Ui;
use lib::flags::parse_flags;
use barricade_sdk::widget_manage::parcer::{Parser,modified_time};
use barricade_sdk::window_manage::app::{BarricadeApp,Anchor,AppType};

mod lib;
mod ui;
mod widgets;


fn main() -> Result<(), anyhow::Error> {
    let args = parse_flags();
    let barricade = BarricadeApp::new(
        "ru.bst.Barricade.bar",
        AppType::Panel,
        gtk_layer_shell::Layer::Top,
        Anchor::TopFulscreen,
        0
    );
    barricade.run_panel(args.update, |win, gtk_app, display_cfg| {
        let _ = display_cfg;
        let _ui = Ui::new(win, gtk_app);
    })
}
