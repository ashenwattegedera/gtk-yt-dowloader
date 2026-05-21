use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;

use crate::utils::system::Dependencies;

use super::widgets::make_heading;

#[derive(Clone)]
pub struct SetupView {
    pub root: gtk::Box,
    missing_label: gtk::Label,
    pub recheck_button: gtk::Button,
    pub quit_button: gtk::Button,
}

impl SetupView {
    pub fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 24);
        root.set_margin_top(32);
        root.set_margin_bottom(32);
        root.set_margin_start(32);
        root.set_margin_end(32);

        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(520);
        clamp.set_tightening_threshold(400);
        clamp.set_child(Some(&root));

        let heading = make_heading("Install dependencies");
        root.append(&heading);

        let description = gtk::Label::new(Some(
            "This app needs yt-dlp and ffmpeg to download and process media.",
        ));
        description.set_wrap(true);
        description.set_xalign(0.0);
        root.append(&description);

        let missing_label = gtk::Label::new(None);
        missing_label.set_wrap(true);
        missing_label.set_xalign(0.0);
        root.append(&missing_label);

        let grid = gtk::Grid::new();
        grid.set_row_spacing(12);
        grid.set_column_spacing(12);

        let fedora_label = gtk::Label::new(Some("Fedora"));
        fedora_label.set_xalign(0.0);
        grid.attach(&fedora_label, 0, 0, 1, 1);

        let fedora_cmd = gtk::Label::new(Some("sudo dnf install yt-dlp ffmpeg"));
        fedora_cmd.set_selectable(true);
        fedora_cmd.add_css_class("monospace");
        fedora_cmd.set_xalign(0.0);
        grid.attach(&fedora_cmd, 1, 0, 1, 1);

        let ubuntu_label = gtk::Label::new(Some("Ubuntu"));
        ubuntu_label.set_xalign(0.0);
        grid.attach(&ubuntu_label, 0, 1, 1, 1);

        let ubuntu_cmd = gtk::Label::new(Some("sudo apt install yt-dlp ffmpeg"));
        ubuntu_cmd.set_selectable(true);
        ubuntu_cmd.add_css_class("monospace");
        ubuntu_cmd.set_xalign(0.0);
        grid.attach(&ubuntu_cmd, 1, 1, 1, 1);

        let arch_label = gtk::Label::new(Some("Arch"));
        arch_label.set_xalign(0.0);
        grid.attach(&arch_label, 0, 2, 1, 1);

        let arch_cmd = gtk::Label::new(Some("sudo pacman -S yt-dlp ffmpeg"));
        arch_cmd.set_selectable(true);
        arch_cmd.add_css_class("monospace");
        arch_cmd.set_xalign(0.0);
        grid.attach(&arch_cmd, 1, 2, 1, 1);

        root.append(&grid);

        let button_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let recheck_button = gtk::Button::with_label("Re-check");
        let quit_button = gtk::Button::with_label("Quit");
        button_row.append(&recheck_button);
        button_row.append(&quit_button);
        root.append(&button_row);

        let wrapper = gtk::Box::new(gtk::Orientation::Vertical, 0);
        wrapper.append(&clamp);

        Self {
            root: wrapper,
            missing_label,
            recheck_button,
            quit_button,
        }
    }

    pub fn set_missing(&self, deps: &Dependencies) {
        let missing = deps.missing_names();
        if missing.is_empty() {
            self.missing_label
                .set_text("All dependencies detected. You are good to go.");
        } else {
            let list = missing.join(", ");
            self.missing_label
                .set_text(&format!("Missing: {list}"));
        }
    }
}
