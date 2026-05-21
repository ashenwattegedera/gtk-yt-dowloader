use gtk4 as gtk;
use gtk4::prelude::*;

pub fn make_heading(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("title-1");
    label.set_wrap(true);
    label.set_xalign(0.0);
    label
}
