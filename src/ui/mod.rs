use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::history::HistoryStore;
use crate::utils::system;

mod home;
mod history;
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

    let main_stack = gtk::Stack::new();
    main_stack.set_hexpand(true);
    main_stack.set_vexpand(true);
    main_stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    let view_stack = gtk::Stack::new();
    view_stack.set_hexpand(true);
    view_stack.set_vexpand(true);
    view_stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    let switcher = gtk::StackSwitcher::new();
    switcher.set_stack(Some(&view_stack));

    let history_store = Rc::new(RefCell::new(HistoryStore::load()));
    let setup_view = setup::SetupView::new();
    let home_view = home::HomeView::new(history_store.clone());
    let history_view = history::HistoryView::new(history_store);

    view_stack.add_titled(&home_view.root, Some("home"), "Download");
    view_stack.add_titled(&history_view.root, Some("history"), "History");

    let main_container = gtk::Box::new(gtk::Orientation::Vertical, 0);
    main_container.append(&view_stack);

    main_stack.add_named(&setup_view.root, Some("setup"));
    main_stack.add_named(&main_container, Some("main"));

    let layout = gtk::Box::new(gtk::Orientation::Vertical, 0);
    layout.append(&header);
    layout.append(&main_stack);
    window.set_content(Some(&layout));

    let deps = system::check_dependencies();
    setup_view.set_missing(&deps);

    if deps.is_ready() {
        header.set_title_widget(Some(&switcher));
        main_stack.set_visible_child_name("main");
    } else {
        header.set_title_widget(Some(&title));
        main_stack.set_visible_child_name("setup");
    }

    home_view.connect_actions(&window);

    let main_stack_clone = main_stack.clone();
    let switcher_clone = switcher.clone();
    let title_clone = title.clone();
    let header_clone = header.clone();
    let setup_clone = setup_view.clone();
    let home_clone = home_view.clone();
    setup_view.recheck_button.connect_clicked(move |_| {
        let deps = system::check_dependencies();
        setup_clone.set_missing(&deps);
        if deps.is_ready() {
            header_clone.set_title_widget(Some(&switcher_clone));
            main_stack_clone.set_visible_child_name("main");
            home_clone.reset_status();
        } else {
            header_clone.set_title_widget(Some(&title_clone));
            main_stack_clone.set_visible_child_name("setup");
        }
    });

    let app = app.clone();
    setup_view.quit_button.connect_clicked(move |_| app.quit());

    window.present();
}
