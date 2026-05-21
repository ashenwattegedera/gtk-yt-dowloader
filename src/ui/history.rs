use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk4 as gtk;
use gtk4::prelude::*;

use crate::history::{FileState, HistoryEntry, HistoryStore};

#[derive(Clone)]
pub struct HistoryView {
    pub root: gtk::Box,
    list: gtk::ListBox,
    store: Rc<RefCell<HistoryStore>>,
}

impl HistoryView {
    pub fn new(store: Rc<RefCell<HistoryStore>>) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 16);
        root.set_margin_top(24);
        root.set_margin_bottom(24);
        root.set_margin_start(24);
        root.set_margin_end(24);

        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);

        let scroller = gtk::ScrolledWindow::new();
        scroller.set_child(Some(&list));
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        root.append(&scroller);

        let view = Self {
            root,
            list,
            store,
        };

        view.refresh();
        view.start_polling();
        view
    }

    pub fn refresh(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }

        let entries = self.store.borrow().entries().to_vec();
        if entries.is_empty() {
            let row = gtk::ListBoxRow::new();
            let label = gtk::Label::new(Some("No downloads yet."));
            label.set_xalign(0.0);
            row.set_child(Some(&label));
            self.list.append(&row);
            return;
        }

        for entry in entries {
            let row = build_row(&entry);
            self.list.append(&row);
        }
    }

    fn start_polling(&self) {
        let view = self.clone();
        glib::timeout_add_local(Duration::from_secs(5), move || {
            let mut store = view.store.borrow_mut();
            let changed = store.refresh_file_states();
            if changed {
                view.refresh();
            }
            glib::ControlFlow::Continue
        });
    }
}

fn build_row(entry: &HistoryEntry) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    let container = gtk::Box::new(gtk::Orientation::Vertical, 6);
    container.set_margin_top(8);
    container.set_margin_bottom(8);
    container.set_margin_start(8);
    container.set_margin_end(8);

    let title = gtk::Label::new(Some(&entry.display_title()));
    title.set_xalign(0.0);
    title.add_css_class("title-4");
    container.append(&title);

    let path_text = entry
        .file_path
        .as_deref()
        .unwrap_or(entry.output_dir.as_str());
    let path = gtk::Label::new(Some(path_text));
    path.set_xalign(0.0);
    path.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    path.add_css_class("monospace");
    container.append(&path);

    let status_text = match entry.file_state {
        FileState::Present => "Present",
        FileState::Missing => "Missing",
        FileState::Unknown => "Unknown",
    };
    let status = gtk::Label::new(Some(status_text));
    status.set_xalign(0.0);
    if entry.file_state == FileState::Missing {
        status.add_css_class("error");
    }
    container.append(&status);

    row.set_child(Some(&container));
    row
}
