use std::path::PathBuf;
use std::sync::mpsc::Sender;

pub enum Reply {
    One(Sender<Option<PathBuf>>),
    Many(Sender<Vec<PathBuf>>),
}

pub enum Outcome {
    Open,
    Done(Vec<PathBuf>),
    Cancel,
}

struct Entry {
    path: PathBuf,
    name: String,
    dir: bool,
}

pub struct Picker {
    title: String,
    root: PathBuf,
    dir: PathBuf,
    listed: Option<PathBuf>,
    entries: Vec<Entry>,
    extensions: Vec<String>,
    folder: bool,
    save: bool,
    name: String,
    chosen: Vec<PathBuf>,
    reply: Reply,
}

impl Picker {
    pub fn new(dialog: rfd::AsyncFileDialog, folder: bool, save: bool, reply: Reply) -> Self {
        let root = rustudio_core::paths::home();
        let documents = root.join("Documents");
        let _ = std::fs::create_dir_all(&documents);
        let dir = dialog.directory.clone().filter(|d| d.is_dir() && d.starts_with(&root)).unwrap_or(documents);
        let mut extensions: Vec<String> = dialog
            .filters
            .iter()
            .flat_map(|(_, list)| list.iter().map(|e| e.trim_start_matches('.').to_ascii_lowercase()))
            .collect();
        if extensions.iter().any(|e| e == "*") {
            extensions.clear();
        }
        let title = dialog.title.clone().unwrap_or_else(|| {
            let t = if folder {
                "Choose a folder"
            } else if save {
                "Save As"
            } else {
                "Open"
            };
            t.to_string()
        });
        Picker {
            title,
            root,
            dir,
            listed: None,
            entries: Vec::new(),
            extensions,
            folder,
            save,
            name: dialog.file_name.clone().unwrap_or_default(),
            chosen: Vec::new(),
            reply,
        }
    }

    pub fn finish(self, outcome: Outcome) {
        match self.reply {
            Reply::One(tx) => {
                let _ = tx.send(match outcome {
                    Outcome::Done(paths) => paths.into_iter().next(),
                    _ => None,
                });
            }
            Reply::Many(tx) => {
                let _ = tx.send(match outcome {
                    Outcome::Done(paths) => paths,
                    _ => Vec::new(),
                });
            }
        }
    }

    fn refresh(&mut self) {
        if self.listed.as_ref() == Some(&self.dir) {
            return;
        }
        let mut entries: Vec<Entry> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    return None;
                }
                let path = e.path();
                let dir = path.is_dir();
                if !dir {
                    if self.folder {
                        return None;
                    }
                    if !self.extensions.is_empty() {
                        let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
                        if !self.extensions.contains(&ext) {
                            return None;
                        }
                    }
                }
                Some(Entry { path, name, dir })
            })
            .collect();
        entries.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        self.entries = entries;
        self.listed = Some(self.dir.clone());
        self.chosen.clear();
    }

    fn save_path(&self) -> PathBuf {
        let mut name = self.name.trim().to_string();
        if !name.contains('.') {
            if let Some(ext) = self.extensions.first() {
                name = format!("{name}.{ext}");
            }
        }
        self.dir.join(name)
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Outcome {
        self.refresh();
        let multi = matches!(self.reply, Reply::Many(_));
        let screen = ctx.content_rect();
        let width = (screen.width() - 24.0).clamp(280.0, 520.0);
        let height = (screen.height() - 24.0).clamp(300.0, 640.0);
        let list_height = (height - 170.0).max(100.0);
        let mut outcome = Outcome::Open;
        let mut enter: Option<PathBuf> = None;
        let mut up = false;
        let relative = match self.dir.strip_prefix(&self.root) {
            Ok(p) => format!("~/{}", p.display()),
            Err(_) => self.dir.display().to_string(),
        };
        egui::Window::new(self.title.clone())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([width, height])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.dir != self.root, egui::Button::new("Up")).clicked() {
                        up = true;
                    }
                    ui.label(relative);
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(list_height).auto_shrink([false, false]).show(ui, |ui| {
                    if self.entries.is_empty() {
                        ui.label("Nothing here. Add files with the Files app: On My iPhone > rustudio.");
                    }
                    let row = [ui.available_width(), 40.0];
                    for entry in &self.entries {
                        if entry.dir {
                            if ui.add_sized(row, egui::Button::new(format!("{}/", entry.name))).clicked() {
                                enter = Some(entry.path.clone());
                            }
                            continue;
                        }
                        let selected = self.chosen.contains(&entry.path);
                        if ui.add_sized(row, egui::Button::new(entry.name.clone()).selected(selected)).clicked() {
                            if self.save {
                                self.name = entry.name.clone();
                            } else if multi {
                                if selected {
                                    self.chosen.retain(|p| p != &entry.path);
                                } else {
                                    self.chosen.push(entry.path.clone());
                                }
                            } else {
                                outcome = Outcome::Done(vec![entry.path.clone()]);
                            }
                        }
                    }
                });
                ui.separator();
                if self.save {
                    ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY).hint_text("File name"));
                }
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        outcome = Outcome::Cancel;
                    }
                    if self.folder {
                        if ui.button("Use this folder").clicked() {
                            outcome = Outcome::Done(vec![self.dir.clone()]);
                        }
                    } else if self.save {
                        let ready = !self.name.trim().is_empty();
                        if ui.add_enabled(ready, egui::Button::new("Save")).clicked() {
                            outcome = Outcome::Done(vec![self.save_path()]);
                        }
                    } else if multi {
                        let n = self.chosen.len();
                        if ui.add_enabled(n > 0, egui::Button::new(format!("Open ({n})"))).clicked() {
                            outcome = Outcome::Done(self.chosen.clone());
                        }
                    }
                });
            });
        if up {
            if let Some(parent) = self.dir.parent() {
                self.dir = parent.to_path_buf();
            }
        }
        if let Some(path) = enter {
            self.dir = path;
        }
        outcome
    }
}
