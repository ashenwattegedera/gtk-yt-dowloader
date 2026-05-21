use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;

use crate::downloader::yt_dlp::{self, DownloadEvent, DownloadMode};
use crate::history::{HistoryMode, HistoryStore};

#[derive(Clone)]
pub struct HomeView {
    pub root: gtk::Box,
    url_entry: gtk::Entry,
    download_button: gtk::Button,
    progress_bar: gtk::ProgressBar,
    status_label: gtk::Label,
    output_button: gtk::Button,
    output_label: gtk::Label,
    mode_dropdown: gtk::DropDown,
    selected_dir: Rc<RefCell<Option<PathBuf>>>,
    history_store: Rc<RefCell<HistoryStore>>,
}

impl HomeView {
    pub fn new(history_store: Rc<RefCell<HistoryStore>>) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 16);
        root.set_margin_top(24);
        root.set_margin_bottom(24);
        root.set_margin_start(24);
        root.set_margin_end(24);

        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(640);
        clamp.set_tightening_threshold(480);
        clamp.set_child(Some(&root));

        let wrapper = gtk::Box::new(gtk::Orientation::Vertical, 0);
        wrapper.append(&clamp);

        let url_label = gtk::Label::new(Some("YouTube URL"));
        url_label.set_xalign(0.0);
        root.append(&url_label);

        let url_entry = gtk::Entry::new();
        url_entry.set_placeholder_text(Some("https://www.youtube.com/watch?v=..."));
        root.append(&url_entry);

        let mode_label = gtk::Label::new(Some("Download mode"));
        mode_label.set_xalign(0.0);
        root.append(&mode_label);

        let mode_dropdown = gtk::DropDown::from_strings(&["Video", "Audio only"]);
        root.append(&mode_dropdown);

        let output_label_title = gtk::Label::new(Some("Output folder"));
        output_label_title.set_xalign(0.0);
        root.append(&output_label_title);

        let output_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let output_label = gtk::Label::new(Some("No folder selected"));
        output_label.set_xalign(0.0);
        output_label.set_hexpand(true);
        output_label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);

        let output_button = gtk::Button::with_label("Choose folder");
        output_row.append(&output_label);
        output_row.append(&output_button);
        root.append(&output_row);

        let download_button = gtk::Button::with_label("Download");
        download_button.add_css_class("suggested-action");
        root.append(&download_button);

        let progress_bar = gtk::ProgressBar::new();
        progress_bar.set_show_text(true);
        root.append(&progress_bar);

        let status_label = gtk::Label::new(Some("Ready"));
        status_label.set_wrap(true);
        status_label.set_xalign(0.0);
        root.append(&status_label);

        let selected_dir = Rc::new(RefCell::new(default_output_dir()));
        if let Some(path) = selected_dir.borrow().as_ref() {
            output_label.set_text(path.to_string_lossy().as_ref());
        }

        Self {
            root: wrapper,
            url_entry,
            download_button,
            progress_bar,
            status_label,
            output_button,
            output_label,
            mode_dropdown,
            selected_dir,
            history_store,
        }
    }

    pub fn connect_actions(&self, window: &adw::ApplicationWindow) {
        let output_label = self.output_label.clone();
        let selected_dir = self.selected_dir.clone();
        let window = window.clone();

        self.output_button.connect_clicked(move |_| {
            let dialog = gtk::FileChooserNative::new(
                Some("Select output folder"),
                Some(&window),
                gtk::FileChooserAction::SelectFolder,
                Some("Select"),
                Some("Cancel"),
            );

            let output_label = output_label.clone();
            let selected_dir = selected_dir.clone();
            dialog.connect_response(move |dialog, response| {
                if response == gtk::ResponseType::Accept {
                    if let Some(file) = dialog.file() {
                        if let Some(path) = file.path() {
                            *selected_dir.borrow_mut() = Some(path.clone());
                            output_label.set_text(path.to_string_lossy().as_ref());
                        }
                    }
                }
            });

            dialog.show();
        });

        let view = self.clone();
        self.download_button.connect_clicked(move |_| {
            view.start_download();
        });
    }

    pub fn reset_status(&self) {
        self.status_label.set_text("Ready");
        self.progress_bar.set_fraction(0.0);
        self.progress_bar.set_text(Some("0%"));
    }

    fn start_download(&self) {
        let url = self.url_entry.text().trim().to_string();
        if url.is_empty() {
            self.status_label.set_text("Please enter a URL.");
            return;
        }

        let Some(output_dir) = self.selected_dir.borrow().clone() else {
            self.status_label.set_text("Please choose an output folder.");
            return;
        };

        let mode = if self.mode_dropdown.selected() == 1 {
            DownloadMode::Audio
        } else {
            DownloadMode::Video
        };

        self.set_controls_enabled(false);
        self.progress_bar.set_fraction(0.0);
        self.progress_bar.set_text(Some("0%"));
        self.status_label.set_text("Starting download...");

        // Marshal download updates onto the GTK main thread using an idle callback.
        let (sender, receiver) = std::sync::mpsc::channel::<DownloadEvent>();
        let view = self.clone();
        let history_store = self.history_store.clone();
        let url_for_history = url.clone();
        let mode_for_history = mode;
        let output_dir_for_history = output_dir.clone();
        glib::idle_add_local(move || match receiver.try_recv() {
            Ok(event) => match event {
                DownloadEvent::Progress { percent, status } => {
                    view.status_label.set_text(&status);
                    if let Some(value) = percent {
                        let clamped = value.max(0.0).min(100.0);
                        view.progress_bar.set_fraction(clamped / 100.0);
                        view.progress_bar
                            .set_text(Some(&format!("{clamped:.1}%")));
                    } else {
                        view.progress_bar.pulse();
                    }
                    glib::ControlFlow::Continue
                }
                DownloadEvent::Completed { file_path } => {
                    view.status_label.set_text("Download completed");
                    view.set_controls_enabled(true);
                    let file_path = file_path.map(|path| path.to_string_lossy().to_string());
                    let mode_record = match mode_for_history {
                        DownloadMode::Video => HistoryMode::Video,
                        DownloadMode::Audio => HistoryMode::Audio,
                    };
                    let entry = HistoryStore::create_entry(
                        url_for_history.clone(),
                        mode_record,
                        output_dir_for_history.to_string_lossy().to_string(),
                        file_path,
                    );
                    history_store.borrow_mut().add_entry(entry);
                    glib::ControlFlow::Break
                }
                DownloadEvent::Failed(err) => {
                    view.status_label
                        .set_text(&format!("Download failed: {}", err.trim()));
                    view.set_controls_enabled(true);
                    glib::ControlFlow::Break
                }
            },
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                view.set_controls_enabled(true);
                glib::ControlFlow::Break
            }
        });

        yt_dlp::start_download(url, mode, output_dir, sender);
    }

    fn set_controls_enabled(&self, enabled: bool) {
        self.url_entry.set_sensitive(enabled);
        self.download_button.set_sensitive(enabled);
        self.output_button.set_sensitive(enabled);
        self.mode_dropdown.set_sensitive(enabled);
    }
}

fn default_output_dir() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let downloads = PathBuf::from(home).join("Downloads");
    if downloads.is_dir() {
        Some(downloads)
    } else {
        Some(PathBuf::from(std::env::var("HOME").ok()?))
    }
}
