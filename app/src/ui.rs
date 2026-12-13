use crate::{
    devices,
    settings::{self, InstalledPlugin, Settings},
    sim, store,
};
use eframe::egui::{self, Color32, RichText, TextureHandle, Vec2};
use std::{
    fs,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const NAVY: Color32 = Color32::from_rgb(12, 32, 54);
const INK: Color32 = Color32::from_rgb(22, 44, 67);
const MUTED: Color32 = Color32::from_rgb(93, 112, 133);
const BLUE: Color32 = Color32::from_rgb(16, 105, 238);
const PALE: Color32 = Color32::from_rgb(244, 247, 251);
const BORDER: Color32 = Color32::from_rgb(223, 231, 240);

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Device,
    Plugins,
    Store,
    Backup,
    Development,
    Settings,
}
impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Device => "Device",
            Self::Plugins => "Installed plugins",
            Self::Store => "Plugin Store",
            Self::Backup => "Backup & restore",
            Self::Development => "Development",
            Self::Settings => "Settings",
        }
    }
}

enum Message {
    Devices(Vec<devices::Device>),
    Catalog(Result<Vec<store::Plugin>, String>),
    Download(store::Plugin, Result<Vec<u8>, String>),
}

struct BandOS {
    page: Page,
    settings: Settings,
    sim: sim::Simulator,
    devices: Vec<devices::Device>,
    scanning: bool,
    last_scan: Instant,
    catalog: Vec<store::Plugin>,
    loading: bool,
    catalog_error: String,
    compatible_only: bool,
    sort: usize,
    notice: String,
    activity: Vec<String>,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
    logo: TextureHandle,
    started: Instant,
    reset_dialog: bool,
    install_dialog: Option<store::Plugin>,
    rating_dialog: Option<store::Plugin>,
}

impl BandOS {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let image = image::load_from_memory(include_bytes!("../../assets/bandos-logo.jpg"))
            .expect("bundled logo")
            .to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let logo = cc.egui_ctx.load_texture(
            "BandOS logo",
            egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let (tx, rx) = mpsc::channel();
        let (settings, notice) = match settings::load() {
            Ok(value) => (value, String::new()),
            Err(error) => (
                Settings::default(),
                format!("Settings could not load: {error}"),
            ),
        };
        let mut app = Self {
            page: Page::Overview,
            settings,
            sim: sim::Simulator::default(),
            devices: Vec::new(),
            scanning: false,
            last_scan: Instant::now() - Duration::from_secs(10),
            catalog: Vec::new(),
            loading: false,
            catalog_error: String::new(),
            compatible_only: true,
            sort: 0,
            notice,
            activity: vec!["BandOS started".into()],
            tx,
            rx,
            logo,
            started: Instant::now(),
            reset_dialog: false,
            install_dialog: None,
            rating_dialog: None,
        };
        app.scan(&cc.egui_ctx);
        app
    }

    fn log(&mut self, message: impl Into<String>) {
        self.activity.insert(0, message.into());
        self.activity.truncate(30);
    }
    fn persist(&mut self) {
        if let Err(error) = settings::save(&self.settings) {
            self.notice = format!("Settings save failed: {error}");
        }
    }
    fn scan(&mut self, ctx: &egui::Context) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.last_scan = Instant::now();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let _ = tx.send(Message::Devices(devices::detect()));
            ctx.request_repaint();
        });
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.catalog_error.clear();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let _ = tx.send(Message::Catalog(store::discover()));
            ctx.request_repaint();
        });
    }
    fn download(&mut self, plugin: store::Plugin, ctx: &egui::Context) {
        self.notice = "Downloading plugin from GitHub…".into();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = store::download(&plugin);
            let _ = tx.send(Message::Download(plugin, result));
            ctx.request_repaint();
        });
    }
    fn poll(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Message::Devices(found) => {
                    if found.len() != self.devices.len() {
                        self.log(format!("USB scan: {} possible DJI device(s)", found.len()));
                    }
                    self.devices = found;
                    self.scanning = false;
                }
                Message::Catalog(result) => {
                    self.loading = false;
                    match result {
                        Ok(plugins) => { self.log(format!("Plugin catalog: {} listing(s)", plugins.len())); self.catalog = plugins; }
                        Err(_error) => self.catalog_error =
                            "Could not reach the GitHub catalog. Check your connection and try Refresh.".into(),
                    }
                }
                Message::Download(plugin, result) => {
                    match result.and_then(|data| self.install(plugin.clone(), data)) {
                        Ok(()) => {
                            self.notice = format!("{} installed", plugin.name);
                            self.log(self.notice.clone());
                        }
                        Err(error) => self.notice = format!("Plugin install failed: {error}"),
                    }
                }
            }
        }
    }
    fn install(&mut self, plugin: store::Plugin, data: Vec<u8>) -> Result<(), String> {
        if self
            .settings
            .plugins
            .iter()
            .any(|p| p.repo.as_deref() == Some(&plugin.repo))
        {
            return Err("Already installed".into());
        }
        let source = String::from_utf8(data).map_err(|e| e.to_string())?;
        rhai::Engine::new()
            .compile(&source)
            .map_err(|e| e.to_string())?;
        let dir = settings::config_dir().join("plugins");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(plugin.repo.replace('/', "__") + ".rhai");
        fs::write(&path, source).map_err(|e| e.to_string())?;
        self.settings.plugins.push(InstalledPlugin {
            name: plugin.name,
            repo: Some(plugin.repo),
            path,
            models: plugin.models,
            capabilities: plugin.capabilities,
        });
        self.persist();
        Ok(())
    }
    fn install_example(&mut self) {
        let plugin = store::Plugin {
            repo: "BandOS/bundled-heartbeat".into(),
            name: "Heartbeat Example".into(),
            description: "A tiny simulator event plugin".into(),
            version: "0.1.0".into(),
            entrypoint: "heartbeat.rhai".into(),
            branch: "bundled".into(),
            models: vec!["ZV901".into()],
            capabilities: vec!["clock.advance".into()],
            rating_issue: None,
            github_stars: 0,
            rating: None,
            rating_count: 0,
        };
        match self.install(
            plugin,
            include_bytes!("../examples/heartbeat.rhai").to_vec(),
        ) {
            Ok(()) => {
                self.notice = "Heartbeat Example installed".into();
                self.log(self.notice.clone());
            }
            Err(error) => self.notice = error,
        }
    }
    fn local_plugin(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Rhai plugin", &["rhai"])
            .pick_file()
        else {
            return;
        };
        match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|source| {
                rhai::Engine::new()
                    .compile(source)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            }) {
            Ok(()) => {
                if self.settings.plugins.iter().any(|p| p.path == path) {
                    self.notice = "Already installed".into();
                    return;
                }
                let name = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.settings.plugins.push(InstalledPlugin {
                    name: name.clone(),
                    repo: None,
                    path,
                    models: Vec::new(),
                    capabilities: Vec::new(),
                });
                self.persist();
                self.log(format!("Added plugin {name}"));
            }
            Err(error) => self.notice = format!("Plugin could not load: {error}"),
        }
    }
    fn backup(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("bandos-settings.json")
            .save_file()
        else {
            return;
        };
        match serde_json::to_vec_pretty(&self.settings)
            .map_err(|e| e.to_string())
            .and_then(|data| fs::write(&path, data).map_err(|e| e.to_string()))
        {
            Ok(()) => {
                self.notice = format!("Backup saved: {}", path.display());
                self.log("Settings backup exported");
            }
            Err(error) => self.notice = format!("Backup failed: {error}"),
        }
    }
    fn restore(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Settings", &["json"])
            .pick_file()
        else {
            return;
        };
        match settings::import(&path) {
            Ok(value) => {
                self.settings = value;
                self.persist();
                self.notice = "Settings restored".into();
                self.log("Settings restored");
            }
            Err(error) => self.notice = format!("Restore failed: {error}"),
        }
    }
    fn usb_report(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("bandos-usb-report.json")
            .save_file()
        else {
            return;
        };
        let report = serde_json::json!({"source":"host USB inventory", "device_candidates": self.devices,
                                        "device_commands_sent": false});
        match fs::write(&path, serde_json::to_vec_pretty(&report).unwrap()) {
            Ok(()) => {
                self.notice = format!("USB report saved: {}", path.display());
                self.log("USB report exported");
            }
            Err(error) => self.notice = format!("USB report failed: {error}"),
        }
    }
    fn capture(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Text capture", &["txt"])
            .pick_file()
        else {
            return;
        };
        match fs::read_to_string(path) {
            Ok(value) => {
                let upper = value.to_uppercase();
                let code = ["ZV901", "ZV902", "ZV900", "ZV300"]
                    .iter()
                    .find(|code| upper.contains(**code));
                self.notice = format!("Identity: {}", code.copied().unwrap_or("model unknown"));
                self.log(self.notice.clone());
            }
            Err(error) => self.notice = format!("Capture failed: {error}"),
        }
    }
    fn logo(&self, ui: &mut egui::Ui, width: f32) {
        let height = width * self.logo.size()[1] as f32 / self.logo.size()[0] as f32;
        ui.add(egui::Image::from_texture((
            self.logo.id(),
            Vec2::new(width, height),
        )));
    }
    fn button(ui: &mut egui::Ui, text: &str) -> bool {
        ui.add(
            egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
                .fill(BLUE)
                .corner_radius(7)
                .min_size(Vec2::new(110.0, 34.0)),
        )
        .clicked()
    }
    fn card(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
        egui::Frame::new()
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .corner_radius(12)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                content(ui);
            });
        ui.add_space(12.0);
    }
    fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(27.0).strong().color(INK));
        ui.add_space(4.0);
        ui.label(RichText::new(subtitle).size(14.0).color(MUTED));
        ui.add_space(22.0);
    }
    fn muted(ui: &mut egui::Ui, text: &str) {
        ui.label(RichText::new(text).color(MUTED).size(13.0));
    }
}

impl BandOS {
    fn overview(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Your goggles workspace",
            "Device setup, plugins and development in one place.",
        );
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                self.logo(ui, 230.0);
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.add_space(17.0);
                    ui.label(
                        RichText::new("Built for the bands beyond stock.")
                            .size(21.0)
                            .strong()
                            .color(INK),
                    );
                    ui.add_space(8.0);
                    Self::muted(
                        ui,
                        "An independent runtime and plugin platform for FPV goggles.",
                    );
                    ui.add_space(18.0);
                    if Self::button(ui, "Open device setup") {
                        self.page = Page::Device;
                    }
                });
            });
        });
        ui.columns(2, |columns| {
            Self::card(&mut columns[0], |ui| {
                ui.label(
                    RichText::new("DEVICE STATUS")
                        .strong()
                        .color(BLUE)
                        .size(11.0),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(if self.devices.is_empty() {
                        "No device connected"
                    } else {
                        "Possible DJI device seen"
                    })
                    .size(18.0)
                    .strong()
                    .color(INK),
                );
                Self::muted(ui, "Live USB discovery • install status unverified");
            });
            Self::card(&mut columns[1], |ui| {
                ui.label(RichText::new("DEVELOPMENT").strong().color(BLUE).size(11.0));
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Simulator ready")
                        .size(18.0)
                        .strong()
                        .color(INK),
                );
                Self::muted(
                    ui,
                    &format!(
                        "{} plugin(s) • {} events",
                        self.settings.plugins.len(),
                        self.sim.events.len()
                    ),
                );
            });
        });
        ui.add_space(7.0);
        ui.label(
            RichText::new("RECENT ACTIVITY")
                .strong()
                .color(MUTED)
                .size(11.0),
        );
        ui.add_space(8.0);
        Self::card(ui, |ui| {
            for item in self.activity.iter().take(5) {
                ui.label(item);
            }
        });
    }

    fn device_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        Self::heading(
            ui,
            "Device",
            "Live USB status with clear installation readiness.",
        );
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("LIVE DEVICE STATUS")
                        .strong()
                        .color(BLUE)
                        .size(11.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if Self::button(ui, "Scan now") {
                        self.scan(ctx);
                    }
                });
            });
            ui.add_space(14.0);
            if self.devices.is_empty() {
                ui.label(
                    RichText::new(if self.scanning {
                        "Scanning USB…"
                    } else {
                        "No DJI device detected"
                    })
                    .size(19.0)
                    .strong()
                    .color(INK),
                );
                Self::muted(ui, "Connect powered goggles with a data-capable USB cable.");
            } else {
                for device in &self.devices {
                    ui.label(RichText::new(&device.name).size(18.0).strong().color(INK));
                    Self::muted(
                        ui,
                        &format!(
                            "USB {}:{}  •  Model hint: {}",
                            device.vendor_id,
                            device.product_id,
                            device.model_code.as_deref().unwrap_or("unconfirmed")
                        ),
                    );
                }
            }
            ui.add_space(12.0);
            Self::muted(
                ui,
                "BandOS install status: unverified  •  Device commands sent: none",
            );
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Install BandOS")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Available after Integra install and recovery procedures are hardware validated.",
            );
            ui.add_enabled(false, egui::Button::new("Install unavailable"));
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Reset to stock")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "A model-specific stock recovery path is required first.",
            );
            ui.add_enabled(false, egui::Button::new("Stock reset unavailable"));
        });
    }

    fn plugins_page(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Installed plugins",
            "Local plugins load automatically in the simulator.",
        );
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Add a local plugin")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Choose a trusted .rhai file. No SDK or separate runtime install is needed.",
            );
            if Self::button(ui, "Choose file") {
                self.local_plugin();
            }
        });
        if self.settings.plugins.is_empty() {
            Self::card(ui, |ui| {
                Self::muted(
                    ui,
                    "No plugins installed. Browse the Plugin Store or add a local file.",
                );
            });
        }
        let mut remove = None;
        for (index, plugin) in self.settings.plugins.iter().enumerate() {
            Self::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&plugin.name).size(17.0).strong().color(INK));
                        Self::muted(
                            ui,
                            &format!(
                                "Models: {}  •  {}",
                                if plugin.models.is_empty() {
                                    "unspecified".into()
                                } else {
                                    plugin.models.join(", ")
                                },
                                plugin.repo.as_deref().unwrap_or("Local file")
                            ),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Remove").clicked() {
                            remove = Some(index);
                        }
                    });
                });
            });
        }
        if let Some(index) = remove {
            let name = self.settings.plugins.remove(index).name;
            self.persist();
            self.log(format!("Removed {name}"));
        }
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("On-device plugins")
                    .size(17.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Deployment and installed-plugin detection await a verified device runtime.",
            );
        });
    }

    fn store_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        Self::heading(
            ui,
            "Plugin Store",
            "Free community plugins published on GitHub. No BandOS account needed.",
        );
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.compatible_only,
                "Compatible with connected goggles",
            );
            ui.add_space(12.0);
            egui::ComboBox::from_id_salt("sort")
                .selected_text(match self.sort {
                    1 => "GitHub stars",
                    2 => "Name",
                    _ => "Rating",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.sort, 0, "Rating");
                    ui.selectable_value(&mut self.sort, 1, "GitHub stars");
                    ui.selectable_value(&mut self.sort, 2, "Name");
                });
            if Self::button(ui, "Refresh") {
                self.refresh(ctx);
            }
        });
        ui.add_space(14.0);
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("BUNDLED EXAMPLE")
                    .strong()
                    .size(11.0)
                    .color(BLUE),
            );
            ui.label(
                RichText::new("Heartbeat Example")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Try a small ZV901 simulator plugin before publishing your own.",
            );
            ui.add_space(9.0);
            if Self::button(ui, "Install example") {
                self.install_example();
            }
        });
        ui.label(
            RichText::new("COMMUNITY ON GITHUB")
                .strong()
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(8.0);
        if self.loading {
            Self::card(ui, |ui| {
                Self::muted(ui, "Loading GitHub listings and ratings…")
            });
        }
        if !self.catalog_error.is_empty() {
            Self::card(ui, |ui| {
                ui.colored_label(Color32::DARK_RED, &self.catalog_error);
            });
        }
        let detected: Vec<&str> = self
            .devices
            .iter()
            .filter_map(|d| d.model_code.as_deref())
            .collect();
        if detected.is_empty() {
            Self::muted(ui, "No model identified: showing all plugins.");
            ui.add_space(8.0);
        }
        let mut plugins = self.catalog.clone();
        if self.compatible_only && !detected.is_empty() {
            plugins.retain(|p| {
                p.models
                    .iter()
                    .any(|model| detected.contains(&model.as_str()))
            });
        }
        match self.sort {
            1 => plugins.sort_by_key(|p| std::cmp::Reverse(p.github_stars)),
            2 => plugins.sort_by_key(|p| p.name.to_lowercase()),
            _ => {
                plugins.sort_by(|a, b| b.rating.unwrap_or(0.0).total_cmp(&a.rating.unwrap_or(0.0)))
            }
        }
        if plugins.is_empty() && !self.loading && self.catalog_error.is_empty() {
            Self::card(ui, |ui| {
                Self::muted(
                    ui,
                    "No matching listings. Publish a repo with the bandos-plugin topic to appear here.",
                )
            });
        }
        for plugin in plugins {
            Self::card(ui, |ui| {
                ui.label(RichText::new(&plugin.name).size(18.0).strong().color(INK));
                Self::muted(ui, &plugin.description);
                ui.add_space(8.0);
                Self::muted(
                    ui,
                    &format!(
                        "{}  •  v{}  •  Models: {}",
                        plugin.repo,
                        plugin.version,
                        plugin.models.join(", ")
                    ),
                );
                Self::muted(
                    ui,
                    &format!(
                        "{}  •  {} GitHub stars",
                        plugin
                            .rating
                            .map(|r| format!("{r:.1}/5 ({} ratings)", plugin.rating_count))
                            .unwrap_or_else(|| "No ratings yet".into()),
                        plugin.github_stars
                    ),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if Self::button(ui, "Install for simulator") {
                        self.install_dialog = Some(plugin.clone());
                    }
                    if ui.button("Source").clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(format!(
                            "https://github.com/{}",
                            plugin.repo
                        )));
                    }
                    if ui.button("Rate 1–5").clicked() {
                        self.rating_dialog = Some(plugin.clone());
                    }
                });
            });
        }
    }

    fn backup_page(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Backup & restore",
            "Keep a portable copy of BandOS app settings.",
        );
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Back up app settings")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Exports plugin metadata and paths as JSON. Plugin source is not embedded.",
            );
            if Self::button(ui, "Save backup") {
                self.backup();
            }
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Restore app settings")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(ui, "Plugins must still exist at their saved paths.");
            if Self::button(ui, "Choose backup") {
                self.restore();
            }
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Goggles backup")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Device backup and restore need a validated Integra data path.",
            );
            ui.add_enabled(false, egui::Button::new("Device backup unavailable"));
        });
    }

    fn development_page(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Development",
            "Run repeatable plugin experiments without goggles.",
        );
        Self::card(ui, |ui| {
            ui.label(RichText::new("SIMULATOR").strong().size(11.0).color(BLUE));
            ui.label(
                RichText::new(format!("{}  •  {} ms", self.sim.model, self.sim.now_ms))
                    .size(19.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                &format!(
                    "Battery {}%  •  {} plugins",
                    self.sim.battery_percent,
                    self.settings.plugins.len()
                ),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if Self::button(ui, "Advance 1 second") {
                    self.sim.advance(1000, &self.settings.plugins);
                    self.log("Simulator advanced");
                }
                if ui.button("Battery −10%").clicked() {
                    self.sim.battery_percent = self.sim.battery_percent.saturating_sub(10);
                    self.sim.log("simulator", "Battery changed");
                }
                if ui.button("Reset").clicked() {
                    self.sim.reset();
                    self.log("Simulator reset");
                }
                egui::ComboBox::from_id_salt("model")
                    .selected_text(&self.sim.model)
                    .show_ui(ui, |ui| {
                        for code in ["ZV901", "ZV902", "ZV300", "ZV900"] {
                            ui.selectable_value(&mut self.sim.model, code.into(), code);
                        }
                    });
            });
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("SIMULATOR EVENTS")
                    .strong()
                    .size(11.0)
                    .color(BLUE),
            );
            for event in self.sim.events.iter().rev().take(10) {
                Self::muted(
                    ui,
                    &format!(
                        "{:>6} ms  {}  {}",
                        event.time_ms, event.source, event.message
                    ),
                );
            }
            if self.sim.events.is_empty() {
                Self::muted(ui, "Advance time or change a value to create events.");
            }
        });
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("READ-ONLY PROBING")
                    .strong()
                    .size(11.0)
                    .color(BLUE),
            );
            Self::muted(
                ui,
                "Collect host USB evidence or parse a captured identity reply. No device commands are sent.",
            );
            ui.horizontal(|ui| {
                if Self::button(ui, "Save USB report") {
                    self.usb_report();
                }
                if ui.button("Parse identity capture").clicked() {
                    self.capture();
                }
            });
        });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Settings",
            "Local app controls and project information.",
        );
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("Factory reset app")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            Self::muted(
                ui,
                "Clears local settings and plugin list. Does not change goggles.",
            );
            if Self::button(ui, "Reset app settings") {
                self.reset_dialog = true;
            }
        });
        Self::card(ui, |ui| {
            Self::muted(
                ui,
                &format!("Settings: {}", settings::settings_path().display()),
            );
            Self::muted(
                ui,
                "Independent community project. Not affiliated with or endorsed by DJI.",
            );
        });
    }
}

impl eframe::App for BandOS {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        if self.last_scan.elapsed() > Duration::from_secs(5) {
            self.scan(ctx);
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = PALE;
        ctx.set_visuals(visuals);
        if self.started.elapsed() < Duration::from_millis(1100) {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::WHITE))
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.14);
                        self.logo(ui, 440.0);
                        ui.add_space(15.0);
                        ui.label(
                            RichText::new("Preparing your workspace")
                                .size(16.0)
                                .color(MUTED),
                        );
                        ui.add_space(12.0);
                        ui.add(egui::Spinner::new().size(20.0).color(BLUE));
                    });
                });
            ctx.request_repaint_after(Duration::from_millis(50));
            return;
        }
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(214.0)
            .frame(
                egui::Frame::new()
                    .fill(NAVY)
                    .inner_margin(egui::Margin::symmetric(16, 22)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("BANDOS")
                        .size(25.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new("GOGGLES PLATFORM")
                        .size(10.0)
                        .color(Color32::from_rgb(139, 173, 205)),
                );
                ui.add_space(30.0);
                for page in [
                    Page::Overview,
                    Page::Device,
                    Page::Plugins,
                    Page::Store,
                    Page::Backup,
                    Page::Development,
                    Page::Settings,
                ] {
                    let selected = self.page == page;
                    let label = RichText::new(page.title())
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(186, 207, 226)
                        })
                        .size(15.0);
                    if ui
                        .add(
                            egui::Button::new(label)
                                .fill(if selected { BLUE } else { NAVY })
                                .corner_radius(8)
                                .min_size(Vec2::new(178.0, 39.0)),
                        )
                        .clicked()
                    {
                        self.page = page;
                        if page == Page::Store && self.catalog.is_empty() {
                            self.refresh(ctx);
                        }
                    }
                    ui.add_space(5.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(
                        RichText::new("Independent from DJI")
                            .size(11.0)
                            .color(Color32::from_rgb(139, 173, 205)),
                    );
                });
            });
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(24, 13)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.page.title())
                            .size(17.0)
                            .strong()
                            .color(INK),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(if self.devices.is_empty() {
                                "●  No device"
                            } else {
                                "●  USB device seen"
                            })
                            .color(if self.devices.is_empty() {
                                MUTED
                            } else {
                                BLUE
                            }),
                        );
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PALE).inner_margin(24.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(980.0);
                    if !self.notice.is_empty() {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(228, 239, 255))
                            .corner_radius(8)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(&self.notice);
                                    if ui.button("×").clicked() {
                                        self.notice.clear();
                                    }
                                });
                            });
                        ui.add_space(12.0);
                    }
                    match self.page {
                        Page::Overview => self.overview(ui),
                        Page::Device => self.device_page(ui, ctx),
                        Page::Plugins => self.plugins_page(ui),
                        Page::Store => self.store_page(ui, ctx),
                        Page::Backup => self.backup_page(ui),
                        Page::Development => self.development_page(ui),
                        Page::Settings => self.settings_page(ui),
                    }
                });
            });
        if self.reset_dialog {
            egui::Window::new("Reset BandOS app?")
                .collapsible(false)
                .show(ctx, |ui| {
                    Self::muted(
                        ui,
                        "Clear local settings and plugin list? Goggles are not changed.",
                    );
                    ui.horizontal(|ui| {
                        if Self::button(ui, "Reset app") {
                            self.settings = Settings::default();
                            self.sim.reset();
                            self.persist();
                            self.log("App settings reset");
                            self.reset_dialog = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.reset_dialog = false;
                        }
                    });
                });
        }
        if let Some(plugin) = self.install_dialog.clone() {
            egui::Window::new("Install community plugin?").collapsible(false).show(ctx, |ui| {
                ui.label(format!("{} from {}", plugin.name, plugin.repo));
                Self::muted(ui, "This downloads community Rhai code for the simulator. Review the source first.");
                ui.horizontal(|ui| {
                    if Self::button(ui, "Install") { self.download(plugin.clone(), ctx); self.install_dialog = None; }
                    if ui.button("Cancel").clicked() { self.install_dialog = None; }
                });
            });
        }
        if let Some(plugin) = self.rating_dialog.clone() {
            egui::Window::new(format!("Rate {}", plugin.name)).collapsible(false).show(ctx, |ui| {
                if let Some(url) = store::rating_url(&plugin) {
                    Self::muted(ui, "Choose 1–5. Your rating is copied; paste it as a GitHub issue comment.");
                    ui.horizontal(|ui| {
                        for score in 1..=5 {
                            if Self::button(ui, &score.to_string()) {
                                ctx.copy_text(format!("BandOS rating: {score}/5"));
                                ctx.open_url(egui::OpenUrl::new_tab(&url)); self.rating_dialog = None;
                            }
                        }
                    });
                } else {
                    Self::muted(ui, "This plugin has no rating issue.");
                    if ui.button("Close").clicked() { self.rating_dialog = None; }
                }
            });
        }
    }
}

pub fn run() -> eframe::Result {
    let source = image::load_from_memory(include_bytes!("../../assets/bandos-logo.jpg"))
        .expect("bundled logo")
        .to_rgba8();
    let scaled = image::imageops::resize(&source, 128, 85, image::imageops::FilterType::Lanczos3);
    let mut icon = image::RgbaImage::from_pixel(128, 128, image::Rgba([255, 255, 255, 255]));
    image::imageops::overlay(&mut icon, &scaled, 0, 21);
    let icon = egui::IconData {
        rgba: icon.into_raw(),
        width: 128,
        height: 128,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 760.0])
            .with_min_inner_size([850.0, 580.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "BandOS",
        options,
        Box::new(|cc| Ok(Box::new(BandOS::new(cc)))),
    )
}
