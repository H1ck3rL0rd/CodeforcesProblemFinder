#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cf;
mod keywords;

use cf::{Problem, Query};
use eframe::egui;
use keywords::{score_tags, KEYWORDS};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

enum Msg {
    Analyzed(Result<Vec<(String, usize)>, String>),
    Found(Result<(Vec<Problem>, Option<String>), String>),
}

fn extract_text(path: &Path) -> Result<String, String> {
    let is_pdf = path.extension().map_or(false, |e| e.eq_ignore_ascii_case("pdf"));
    if is_pdf {
        let p = path.to_path_buf();
        // pdf-extract can panic on odd files; don't take the app down.
        std::panic::catch_unwind(move || pdf_extract::extract_text(&p))
            .map_err(|_| "Could not read this PDF".to_string())?
            .map_err(|e| format!("Could not read PDF: {e}"))
    } else {
        std::fs::read(path)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| format!("Could not read file: {e}"))
    }
}

struct App {
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    file: Option<PathBuf>,
    detected: Vec<(String, usize)>,
    selected: Vec<bool>,
    top_n: usize,
    min_rating: u32,
    max_rating: u32,
    count: usize,
    handle: String,
    refresh: bool,
    busy: bool,
    status: String,
    results: Vec<Problem>,
}

impl App {
    fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            tx,
            rx,
            file: None,
            detected: vec![],
            selected: vec![false; KEYWORDS.len()],
            top_n: 3,
            min_rating: 800,
            max_rating: 1200,
            count: 10,
            handle: String::new(),
            refresh: false,
            busy: false,
            status: "Open your notes (PDF / txt / md) or tick tags by hand.".into(),
            results: vec![],
        }
    }

    fn apply_top_n(&mut self) {
        self.selected.iter_mut().for_each(|s| *s = false);
        for (tag, _) in self.detected.iter().take(self.top_n) {
            if let Some(i) = KEYWORDS.iter().position(|(t, _)| t == tag) {
                self.selected[i] = true;
            }
        }
    }

    fn analyze(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.busy = true;
        self.status = "Reading notes...".into();
        self.file = Some(path.clone());
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = extract_text(&path).and_then(|t| {
                let s = score_tags(&t);
                if s.is_empty() {
                    Err("No known topics found in this file. Tick tags by hand.".into())
                } else {
                    Ok(s)
                }
            });
            let _ = tx.send(Msg::Analyzed(r));
            ctx.request_repaint();
        });
    }

    fn find(&mut self, ctx: &egui::Context) {
        let tags: Vec<String> = KEYWORDS
            .iter()
            .zip(&self.selected)
            .filter(|(_, &on)| on)
            .map(|((t, _), _)| t.to_string())
            .collect();
        if tags.is_empty() {
            self.status = "Pick at least one tag.".into();
            return;
        }
        let q = Query {
            tags,
            min: self.min_rating,
            max: self.max_rating,
            count: self.count,
            handle: self.handle.clone(),
            refresh: self.refresh,
        };
        self.busy = true;
        self.status = "Contacting Codeforces...".into();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Found(cf::search(&q)));
            ctx.request_repaint();
        });
    }

    fn markdown(&self) -> String {
        let tags: Vec<&str> = KEYWORDS
            .iter()
            .zip(&self.selected)
            .filter(|(_, &on)| on)
            .map(|((t, _), _)| *t)
            .collect();
        let mut s = format!(
            "# Codeforces practice list\n\nTags: {}  \nRating: {}-{}\n\n",
            tags.join(", "),
            self.min_rating,
            self.max_rating
        );
        for (i, p) in self.results.iter().enumerate() {
            s += &format!(
                "{}. [{} - {}]({}) | rating {} | {} | solved by: {}\n",
                i + 1, p.id, p.name, p.url(), p.rating, p.tags.join(", "), p.solved
            );
        }
        s
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            self.busy = false;
            match m {
                Msg::Analyzed(Ok(scores)) => {
                    self.detected = scores;
                    self.apply_top_n();
                    self.status = "Topics detected. Adjust and press Find.".into();
                }
                Msg::Analyzed(Err(e)) => self.status = e,
                Msg::Found(Ok((list, warn))) => {
                    self.status = match warn {
                        Some(w) => format!("{} problems found. Warning: {w}", list.len()),
                        None => format!("{} problems found.", list.len()),
                    };
                    self.results = list;
                }
                Msg::Found(Err(e)) => self.status = e,
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll();

        egui::SidePanel::left("controls").min_width(300.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Codeforces Topic Finder");
                ui.add_space(6.0);

                if ui.add_enabled(!self.busy, egui::Button::new("📄 Open notes (PDF / txt / md)")).clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Notes", &["pdf", "txt", "md"])
                        .pick_file()
                    {
                        self.analyze(p, ctx);
                    }
                }
                if let Some(f) = &self.file {
                    ui.label(f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                }

                if !self.detected.is_empty() {
                    ui.add_space(6.0);
                    ui.label("Detected topics:");
                    let line = self.detected.iter().take(8)
                        .map(|(t, s)| format!("{t} ({s})")).collect::<Vec<_>>().join(", ");
                    ui.label(egui::RichText::new(line).small());
                    ui.horizontal(|ui| {
                        ui.label("Auto-select top");
                        if ui.add(egui::Slider::new(&mut self.top_n, 1..=8)).changed() {
                            self.apply_top_n();
                        }
                    });
                }

                ui.separator();
                ui.label("Tags");
                ui.horizontal_wrapped(|ui| {
                    for (i, (tag, _)) in KEYWORDS.iter().enumerate() {
                        ui.checkbox(&mut self.selected[i], *tag);
                    }
                });

                ui.separator();
                ui.add(egui::Slider::new(&mut self.min_rating, 800..=3500).step_by(100.0).text("min rating"));
                ui.add(egui::Slider::new(&mut self.max_rating, 800..=3500).step_by(100.0).text("max rating"));
                if self.min_rating > self.max_rating {
                    self.max_rating = self.min_rating;
                }
                ui.add(egui::Slider::new(&mut self.count, 1..=50).text("problems"));

                ui.horizontal(|ui| {
                    ui.label("Handle:");
                    ui.text_edit_singleline(&mut self.handle)
                        .on_hover_text("Optional: hide problems you already solved");
                });
                ui.checkbox(&mut self.refresh, "Refresh problem cache");

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!self.busy, egui::Button::new("🔍 Find problems")).clicked() {
                        self.find(ctx);
                    }
                    if self.busy {
                        ui.spinner();
                    }
                });
                ui.add_space(4.0);
                ui.label(&self.status);
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.results.is_empty() {
                ui.centered_and_justified(|ui| ui.label("Results appear here."));
                return;
            }
            ui.horizontal(|ui| {
                if ui.button("📋 Copy as Markdown").clicked() {
                    ctx.copy_text(self.markdown());
                    self.status = "Copied to clipboard.".into();
                }
                if ui.button("💾 Save .md").clicked() {
                    if let Some(p) = rfd::FileDialog::new().set_file_name("problems.md").save_file() {
                        self.status = match std::fs::write(&p, self.markdown()) {
                            Ok(_) => format!("Saved {}", p.display()),
                            Err(e) => format!("Save failed: {e}"),
                        };
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, p) in self.results.iter().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{}.", i + 1));
                        ui.hyperlink_to(format!("{} - {}", p.id, p.name), p.url());
                        ui.label(egui::RichText::new(format!("rating {}", p.rating)).strong());
                    });
                    ui.label(egui::RichText::new(format!("{}  |  solved by {}", p.tags.join(", "), p.solved)).small());
                    ui.add_space(6.0);
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]).with_min_inner_size([640.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Codeforces Topic Finder",
        opts,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}
