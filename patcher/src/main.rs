#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use anyhow::{bail, Context, Result};
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

mod update;

fn main() {
    if let Err(error) = run_cli_or_gui() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}

fn run_cli_or_gui() -> Result<()> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() == 1 {
        return run_gui();
    }
    let usage = || {
        anyhow::anyhow!(
            "usage: {} [--build <sm64-rom> <oot-rom> <mm-rom> <output.z64> \
             [--edition {}] [--fps 20|30] [--mario-color RRGGBB] [--mode {}]]",
            arguments[0],
            marios_mask_builder::Edition::ALL
                .map(|edition| edition.name())
                .join("|"),
            marios_mask_builder::GameMode::ALL
                .map(|mode| mode.name())
                .join("|")
        )
    };
    if arguments.len() < 6 || arguments[1] != "--build" {
        return Err(usage());
    }
    let mut options = marios_mask_builder::BuildOptions::default();
    let mut flags = arguments[6..].iter();
    while let Some(flag) = flags.next() {
        let value = flags.next().ok_or_else(usage)?;
        match flag.as_str() {
            "--edition" => {
                let edition = marios_mask_builder::Edition::parse(value)
                    .with_context(|| format!("unknown edition {value:?}"))?;
                options.variant = marios_mask_builder::Variant::new(edition, options.variant.fps)?
            }
            "--fps" => {
                let fps = value
                    .parse()
                    .with_context(|| format!("unknown frame rate {value:?}"))?;
                options.variant = marios_mask_builder::Variant::new(options.variant.edition, fps)?
            }
            "--mario-color" => options.mario_palette[1] = parse_rgb(value)?,
            "--mode" => {
                options.game_mode = marios_mask_builder::GameMode::parse(value)
                    .with_context(|| format!("unknown game mode {value:?}"))?
            }
            _ => return Err(usage()),
        }
    }
    marios_mask_builder::build_from_paths_with_options(
        Path::new(&arguments[2]),
        Path::new(&arguments[3]),
        Path::new(&arguments[4]),
        Path::new(&arguments[5]),
        options,
        |message| println!("{message}"),
    )
    .context("Mario's Mask build failed")
}

fn parse_rgb(value: &str) -> Result<[u8; 3]> {
    let value = value.strip_prefix('#').unwrap_or(value);
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("Mario colour must be six hexadecimal digits, for example FF0000");
    }
    Ok([
        u8::from_str_radix(&value[0..2], 16)?,
        u8::from_str_radix(&value[2..4], 16)?,
        u8::from_str_radix(&value[4..6], 16)?,
    ])
}

fn run_gui() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([660.0, 780.0])
            .with_min_inner_size([540.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Mario's Mask Builder",
        options,
        Box::new(|context| {
            context.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::<BuilderApp>::default())
        }),
    )
    .map_err(|error| anyhow::anyhow!(error.to_string()))
}

struct BuilderApp {
    sm64: String,
    oot: String,
    mm: String,
    output: String,
    status: String,
    error: bool,
    messages: Option<Receiver<BuildMessage>>,
    mario_palette: marios_mask_builder::MarioPalette,
    game_mode: marios_mask_builder::GameMode,
    variant: marios_mask_builder::Variant,
    update: Option<update::Update>,
    update_check: Option<Receiver<Option<update::Update>>>,
}

impl Default for BuilderApp {
    fn default() -> Self {
        Self {
            sm64: String::new(),
            oot: String::new(),
            mm: String::new(),
            output: String::new(),
            status: String::new(),
            error: false,
            messages: None,
            mario_palette: marios_mask_builder::BuildOptions::LINK_IS_REAL,
            game_mode: marios_mask_builder::GameMode::default(),
            variant: marios_mask_builder::Variant::default(),
            update: None,
            update_check: Some(Self::start_update_check()),
        }
    }
}

enum BuildMessage {
    Progress(String),
    Finished(Result<(), String>),
}

impl BuilderApp {
    fn start_update_check() -> Receiver<Option<update::Update>> {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(update::check());
        });
        receiver
    }

    fn poll_update_check(&mut self) {
        if let Some(receiver) = &self.update_check {
            if let Ok(update) = receiver.try_recv() {
                self.update = update;
                self.update_check = None;
            }
        }
    }

    fn choose_rom(target: &mut String, title: &str) {
        let mut dialog = rfd::FileDialog::new().set_title(title).add_filter(
            "Nintendo 64 ROM",
            &["z64", "v64", "n64", "rom", "zip", "gz"],
        );
        if !target.is_empty() {
            if let Some(parent) = Path::new(target).parent() {
                dialog = dialog.set_directory(parent);
            }
        }
        if let Some(path) = dialog.pick_file() {
            *target = path.to_string_lossy().into_owned();
        }
    }

    fn choose_output(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Save Mario's Mask ROM")
            .set_file_name("Marios-Mask.z64")
            .add_filter("Nintendo 64 ROM", &["z64"]);
        if !self.output.is_empty() {
            if let Some(parent) = Path::new(&self.output).parent() {
                dialog = dialog.set_directory(parent);
            }
        } else if !self.mm.is_empty() {
            if let Some(parent) = Path::new(&self.mm).parent() {
                dialog = dialog.set_directory(parent);
            }
        }
        if let Some(path) = dialog.save_file() {
            self.output = path.to_string_lossy().into_owned();
        }
    }

    fn start_build(&mut self) {
        if self.sm64.trim().is_empty()
            || self.oot.trim().is_empty()
            || self.mm.trim().is_empty()
            || self.output.trim().is_empty()
        {
            self.status = "Choose all three ROMs and an output file first.".into();
            self.error = true;
            return;
        }

        let sm64 = PathBuf::from(self.sm64.trim());
        let oot = PathBuf::from(self.oot.trim());
        let mm = PathBuf::from(self.mm.trim());
        let output = PathBuf::from(self.output.trim());
        let options = marios_mask_builder::BuildOptions {
            mario_palette: self.mario_palette,
            game_mode: self.game_mode,
            variant: self.variant,
        };
        let (sender, receiver) = mpsc::channel();
        self.messages = Some(receiver);
        self.status = "Starting…".into();
        self.error = false;
        std::thread::spawn(move || {
            let progress_sender = sender.clone();
            let result = marios_mask_builder::build_from_paths_with_options(
                &sm64,
                &oot,
                &mm,
                &output,
                options,
                |message| {
                    let _ = progress_sender.send(BuildMessage::Progress(message.to_owned()));
                },
            )
            .map_err(|error| format!("{error:#}"));
            let _ = sender.send(BuildMessage::Finished(result));
        });
    }

    fn poll_build(&mut self) {
        let Some(receiver) = self.messages.take() else {
            return;
        };
        let mut finished = false;
        while let Ok(message) = receiver.try_recv() {
            match message {
                BuildMessage::Progress(status) => self.status = status,
                BuildMessage::Finished(Ok(())) => {
                    self.status = "Done! Open Marios-Mask.z64 in your emulator.".into();
                    self.error = false;
                    finished = true;
                }
                BuildMessage::Finished(Err(error)) => {
                    self.status = error;
                    self.error = true;
                    finished = true;
                }
            }
        }
        if !finished {
            self.messages = Some(receiver);
        }
    }

    fn path_row(
        ui: &mut egui::Ui,
        label: &str,
        value: &mut String,
        browse: impl FnOnce(&mut String),
    ) {
        ui.label(label);
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 86.0, 28.0],
                egui::TextEdit::singleline(value),
            );
            if ui
                .add_sized([78.0, 28.0], egui::Button::new("Browse…"))
                .clicked()
            {
                browse(value);
            }
        });
    }
}

impl eframe::App for BuilderApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_build();
        self.poll_update_check();
        if self.messages.is_some() {
            context.request_repaint_after(Duration::from_millis(100));
        } else if self.update_check.is_some() {
            context.request_repaint_after(Duration::from_millis(500));
        }

        egui::CentralPanel::default().show(context, |ui| {
            if let Some(update) = &self.update {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!(
                            "Mario's Mask Beta {} is out. This builder is Beta {}.",
                            update.version,
                            env!("CARGO_PKG_VERSION")
                        ));
                        if ui.button("Download the new builder").clicked() {
                            update::open(&update.url);
                        }
                    });
                });
                ui.add_space(8.0);
            }
            ui.heading("Mario's Mask Builder");
            ui.label("Choose your NTSC-US game files to build locally.");
            ui.add_space(8.0);

            Self::path_row(ui, "Super Mario 64", &mut self.sm64, |value| {
                Self::choose_rom(value, "Choose Super Mario 64 (USA)")
            });
            ui.add_space(5.0);
            Self::path_row(
                ui,
                "Ocarina of Time (any NTSC N64 revision)",
                &mut self.oot,
                |value| Self::choose_rom(value, "Choose Ocarina of Time"),
            );
            ui.add_space(5.0);
            Self::path_row(ui, "Majora's Mask", &mut self.mm, |value| {
                Self::choose_rom(value, "Choose Majora's Mask (USA)")
            });
            ui.add_space(5.0);

            ui.label("New game ROM");
            ui.horizontal(|ui| {
                ui.add_sized(
                    [ui.available_width() - 86.0, 28.0],
                    egui::TextEdit::singleline(&mut self.output),
                );
                if ui
                    .add_sized([78.0, 28.0], egui::Button::new("Browse…"))
                    .clicked()
                {
                    self.choose_output();
                }
            });

            ui.add_space(8.0);
            ui.label("Edition");
            for edition in marios_mask_builder::Edition::ALL {
                ui.radio_value(&mut self.variant.edition, edition, edition.title())
                    .on_hover_text(edition.summary());
            }
            ui.small(self.variant.edition.summary());

            ui.add_space(8.0);
            ui.label("Frame rate");
            for fps in marios_mask_builder::Variant::FRAME_RATES {
                let label = if fps == 30 {
                    "30 fps (EXPERIMENTAL)".to_owned()
                } else {
                    format!("{fps} fps")
                };
                ui.radio_value(&mut self.variant.fps, fps, label)
                    .on_hover_text(marios_mask_builder::Variant::fps_summary(fps));
            }
            ui.small(marios_mask_builder::Variant::fps_summary(self.variant.fps));

            ui.add_space(8.0);
            ui.label("Game mode");
            for mode in marios_mask_builder::GameMode::ALL {
                ui.radio_value(&mut self.game_mode, mode, mode.title())
                    .on_hover_text(mode.summary());
            }
            ui.add_enabled(
                false,
                egui::RadioButton::new(false, "Challenge (coming soon)"),
            );
            ui.small(self.game_mode.summary());

            ui.add_space(8.0);
            ui.label("Mario colour");
            ui.label(
                "Mario canonically wears Link's colours in Mario's Mask, and NPCs will refer \
                 to his green clothes. Original red Mario is available for players who \
                 would prefer it.",
            );
            ui.horizontal(|ui| {
                if ui.button("L(ink) Is Real (Green Mario)").clicked() {
                    self.mario_palette = marios_mask_builder::BuildOptions::LINK_IS_REAL;
                }
                if ui.button("Original (Red Mario)").clicked() {
                    self.mario_palette = marios_mask_builder::BuildOptions::ORIGINAL_MARIO;
                }
            });
            for (index, label) in [
                "Overalls",
                "Cap and shirt",
                "Gloves",
                "Shoes",
                "Skin",
                "Hair and moustache",
            ]
            .iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    ui.label(*label);
                    ui.color_edit_button_srgb(&mut self.mario_palette[index]);
                    ui.monospace(format!(
                        "#{:02X}{:02X}{:02X}",
                        self.mario_palette[index][0],
                        self.mario_palette[index][1],
                        self.mario_palette[index][2]
                    ));
                });
            }

            ui.add_space(12.0);
            let building = self.messages.is_some();
            if ui
                .add_enabled(!building, egui::Button::new("Build Mario's Mask"))
                .clicked()
            {
                self.start_build();
            }
            if !self.status.is_empty() {
                let color = if self.error {
                    ui.visuals().error_fg_color
                } else {
                    ui.visuals().text_color()
                };
                ui.add_space(7.0);
                ui.colored_label(color, &self.status);
            }
        });
    }
}
