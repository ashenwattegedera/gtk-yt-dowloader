use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::utils::system;

mod home;
mod setup;
mod widgets;

pub fn build_main_window(app: &adw::Application) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("YtGtk")
        .default_width(720)
        .default_height(520)
        .build();

    let header = adw::HeaderBar::new();
    let title = gtk::Label::new(Some("YtGtk"));
    title.add_css_class("title");
    header.set_title_widget(Some(&title));

    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    let setup_view = setup::SetupView::new();
    let home_view = home::HomeView::new();

    stack.add_named(&setup_view.root, Some("setup"));
    stack.add_named(&home_view.root, Some("home"));

    let layout = gtk::Box::new(gtk::Orientation::Vertical, 0);
    layout.append(&header);
    layout.append(&stack);
    window.set_content(Some(&layout));

    let deps = system::check_dependencies();
    setup_view.set_missing(&deps);

    if deps.is_ready() {
        stack.set_visible_child_name("home");
    } else {
        stack.set_visible_child_name("setup");
    }

    home_view.connect_actions(&window);

    let stack_clone = stack.clone();
    let setup_clone = setup_view.clone();
    let home_clone = home_view.clone();
    setup_view.recheck_button.connect_clicked(move |_| {
        let deps = system::check_dependencies();
        setup_clone.set_missing(&deps);
        if deps.is_ready() {
            stack_clone.set_visible_child_name("home");
            home_clone.reset_status();
        } else {
            stack_clone.set_visible_child_name("setup");
        }
    });

    let app = app.clone();
    setup_view.quit_button.connect_clicked(move |_| app.quit());

    window.present();
}
