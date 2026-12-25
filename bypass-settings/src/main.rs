use eframe::egui::{self, Ui};
use poll_promise::Promise;

use crate::get_wallpaper::get_wallpaper;
mod wifi_list;
mod get_wallpaper;
mod get_privacy_setting;
mod wl_copy_paste;

#[derive(PartialEq)]
enum Clicked {
    Wifi,
    Quick,
    Wallpaper,
    None, 
    Display,
    DateAndTime,
    Privacy,
    Info
}

#[tokio::main]
async fn main() {
    // ============== For privacy ==================
    let for_privacy_block = crate::get_privacy_setting::get_settings().await;
    let mac: Option<bool>;
    let browser: Option<bool>;

    if let Some((mac_opt, browser_opt)) = for_privacy_block {
        if let Some(mac_real) = mac_opt {
            mac = Some(mac_real);
        } else {
            mac = None;
        }

        if let Some(browser_real) = browser_opt {
            browser = Some(browser_real);
        } else {
            browser = None;
        }
    } else {
        mac = None;
        browser = None;
    }

    // ================ For brightness =================
    let path = "/var/bypassos-settings/brigthness_val.txt";

    let val: f32 = match std::fs::read_to_string(path) {
        Ok(brightness) => brightness.trim().parse::<f32>().unwrap_or(100.0),
        Err(e) => {
            eprintln!("Error in block 'brightness'\nError text:\n{e}");
            100.0
        }
    };

    // =============== Main =================
    let option = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_app_id("Settings"),
        ..Default::default()
    };

    eframe::run_native(
        "Settings", 
        option, 
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::dark()); 
            Ok(Box::new(MyApp::new(mac, browser, val)))
        }
    )).unwrap();
}

struct MyApp {
    click: Clicked,
    use_24h: bool,
    brightness: f32,
    for_wifi: Promise<(i32, String)>,
    for_wallpaper: Promise<String>,
    mac: Option<bool>, 
    browser: Option<bool>, 
    is_privacy_changed: i32,
    for_info: Promise<Option<String>>,
    for_info_bool: Option<bool>,
    clear_promise: Option<poll_promise::Promise<Vec<Vec<String>>>>,
}

impl MyApp {
    fn new(mac1: Option<bool>, browser1: Option<bool>, val: f32) -> Self {
        Self {
            click: Clicked::None,
            use_24h: false,
            brightness: val,
            for_wifi: Promise::spawn_async(wifi_list::wifi()),
            for_wallpaper: Promise::spawn_async(get_wallpaper()),
            mac: mac1, browser: browser1,
            is_privacy_changed: 0,
            for_info: Promise::spawn_async(crate::wl_copy_paste::copy_to_clipboard()),
            for_info_bool: None,
            clear_promise: None
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            egui::SidePanel::left("left_menu")
                .exact_width(180.0) 
                .frame(egui::Frame::none()
                    .fill(egui::Color32::from_rgb(40, 40, 46))
                    .inner_margin(egui::Margin::same(8.0)))
                .show(ctx, |ui| {
                        ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.scope(|ui| {
                            let visual = &mut ui.visuals_mut().widgets;
                            //=================================================================
                            visual.inactive.weak_bg_fill = egui::Color32::from_rgb(45, 45, 52);

                            visual.hovered.weak_bg_fill  = egui::Color32::from_rgb(62, 62, 72);
                            visual.hovered.expansion = -2.0;

                            visual.active.weak_bg_fill   = egui::Color32::from_rgb(80, 80, 92);
                            visual.active.expansion = 2.5;

                            // Rounding of buttons
                            visual.inactive.rounding = egui::Rounding::same(8.0);
                            visual.hovered.rounding  = egui::Rounding::same(8.0);
                            visual.active.rounding   = egui::Rounding::same(8.0);
                            //=================================================================
                            self.make_button(ui, "Quick settings", 14.0, Clicked::Quick);
                            self.make_button(ui, "Display", 14.0, Clicked::Display);
                            self.make_button(ui, "Wallpaper", 14.0, Clicked::Wallpaper);
                            self.make_button(ui, "Wi-fi", 14.0, Clicked::Wifi);
                            self.make_button(ui, "Date & Time", 14.0, Clicked::DateAndTime);
                            self.make_button(ui, "Privacy", 14.0, Clicked::Privacy);
                            self.make_button(ui, "System Info", 14.0, Clicked::Info);
                            //==================================================================
                        })
                    });
                });
            
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(16.0)))
                .show(ctx, |ui| {
                if self.click == Clicked::Wifi {
                    ui.vertical_centered(|ui| {
                        let text = egui::RichText::new("Wi-fi settings")
                                .color(egui::Color32::from_rgb(230, 230, 235))
                                .strong()
                                .size(30.0);
                        ui.heading(text);
                    });

                    ui.separator();

                    if let Some((code, wifi)) = self.for_wifi.ready() {
                        if *code == 0 {
                            let text = egui::RichText::new("List of Wi-Fi:")
                                .color(egui::Color32::from_rgb(230, 230, 235))
                                .strong()
                                .size(20.0);
                            ui.heading(text);
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                for line in wifi.lines() {
                                    let line = format!("      {}", line);

                                    let line = egui::RichText::new(line)
                                        .color(egui::Color32::from_rgb(230, 230, 235))
                                        .size(15.0);

                                    ui.label(line);
                                }
                            });
                            
                            ui.separator();
                        } else {
                            let text = egui::RichText::new("[Error] (if u don't developer just restart or google this error)")
                                .color(egui::Color32::RED)
                                .strong()
                                .size(20.0);
                            ui.heading(text);

                            ui.add_space(20.0);

                            ui.heading(wifi);
                        }
                    } else {
                        let text = egui::RichText::new("Checking your network…")
                            .color(egui::Color32::from_rgb(230, 230, 235))
                            .strong()
                            .size(15.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(text);
                        });
                    }
                } else if self.click == Clicked::Quick {
                    let text = egui::RichText::new("Quick Settings:")
                        .color(egui::Color32::from_rgb(230, 230, 235))
                        .strong()
                        .size(20.0);
                    ui.heading(text);
                    ui.add_space(20.0);

                    ui.separator();

                    let text = egui::RichText::new("Change the brightness:")
                        .color(egui::Color32::from_rgb(230, 230, 235))
                        .strong()
                        .size(15.0);
                    ui.label(text);
                    
                    let slider = ui.add(
                        egui::Slider::new(&mut self.brightness, 0.0..=100.0)
                            .integer()
                    );

                    if slider.drag_stopped() || slider.lost_focus() {
                        let val = self.brightness as u32;

                        // ======== Write to file ========
                        let path = "/var/bypassos-settings/brigthness_val.txt";
                        let correct_for_writing = format!("{val}.0");
                        let _ = std::fs::write(path, correct_for_writing.to_string());
                        // ===============================

                        let _ = tokio::spawn(async move {
                            let has_brigthness = if let Ok(mut dir) = tokio::fs::read_dir("/sys/class/backlight").await {
                                dir.next_entry().await.ok().flatten().is_some()
                            } else {
                                false
                            };

                            if has_brigthness {
                                let _ = tokio::process::Command::new("brightnessctl")
                                    .args(["-c", "backlight", "set", &format!("{}%", val)])
                                    .status()
                                    .await;
                            } else  {
                                let _ = tokio::process::Command::new("ddcutil")
                                    .args(["setvcp", "10", &val.to_string()])
                                    .status()
                                    .await;
                            }
                        });
                    }
                } else if self.click == Clicked::Wallpaper {
                    if let Some(text) = self.for_wallpaper.ready() {
                        let path = text.trim().trim_matches('"').trim_matches('\'');
                        let uri = if path.starts_with("file://") {
                            path.to_string()
                        } else {
                            format!("file://{path}")
                        };
                        let text = egui::RichText::new("Current wallpaper: ")
                            .color(egui::Color32::from_rgb(230, 230, 235))
                            .strong()
                            .size(20.0);
                        ui.heading(text);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Image::new(uri)
                                    .fit_to_exact_size(egui::vec2(400.0, 250.0))
                            );
                            ui.add_space(20.0);
                            let text = egui::RichText::new("Change wallpaper")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                                    .pick_file() 
                                {
                                    let path_str = path.to_string_lossy().to_string();
                                    
                                    self.for_wallpaper = Promise::spawn_async(async move {
                                        let (_msg, _output) = crate::get_wallpaper::change_wallpaper(&path_str).await;
                                        get_wallpaper().await
                                    });
                                 }
                            }
                        });
                        

                    } else {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Checking your wallpaper...");
                        });
                    }
                    
                } else if self.click == Clicked::Display{
                    let text = egui::RichText::new("Display Settings:")
                        .color(egui::Color32::from_rgb(230, 230, 235))
                        .strong()
                        .size(20.0);
                    ui.heading(text);
                } else if self.click == Clicked::DateAndTime {
                    let text = egui::RichText::new("Date & Time Settings:")
                        .color(egui::Color32::from_rgb(230, 230, 235))
                        .strong()
                        .size(20.0);
                    ui.heading(text);

                    let now = chrono::Local::now();

                    let time_str = if self.use_24h {
                        now.format("%H:%M:%S").to_string()
                    } else {
                        now.format("%I:%M:%S %p").to_string()
                    };
                    let date_str = now.format("%A, %d %B %Y").to_string();

                    ui.label(egui::RichText::new(time_str)
                        .size(48.0).strong()
                        .color(egui::Color32::from_rgb(230, 230, 235)));
                    ui.label(egui::RichText::new(date_str)
                        .size(16.0)
                        .color(egui::Color32::from_rgb(180, 180, 190)));

                    let millis_to_next = 1000 - (now.timestamp_subsec_millis() as u64);
                    ctx.request_repaint_after(std::time::Duration::from_millis(millis_to_next));

                    ui.add_space(16.0);
                    ui.checkbox(&mut self.use_24h, "24-hour format");
                    ui.add_space(24.0);
                    ui.separator();
                    ui.add_space(8.0);
                } else if self.click == Clicked::None {
                    ui.add_space(20.0);
                    ui.label(egui::RichText::new("bypassOS Settings").size(24.0).strong());
                    ui.add_space(8.0);
                    ui.label("Created by bypassOS-dev");
                    ui.add_space(16.0);
                    ui.label("Found a bug or have a feature request?");
                    ui.hyperlink_to("Open an issue on GitHub", "https://github.com/bypassOS-dev/bypassOS/issues/new");
                    ui.label("or join the team — let's improve it together.");
                } else if self.click == Clicked::Privacy {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let text = egui::RichText::new("Privacy block")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(20.0);
                        ui.heading(text);

                        ui.separator();

                        if let Some(mac) = &mut self.mac {
                            let text = egui::RichText::new("clear MAC-addres")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);
                            
                            let old_state = *mac;

                            if ui.checkbox(mac, text).changed() {
                                self.is_privacy_changed += 1;
                                tokio::spawn(async move {
                                    crate::get_privacy_setting::change_file(old_state, "mac_addres").await;
                                });
                            }
                        }

                        if let Some(browser) = &mut self.browser {
                            let text = egui::RichText::new("clear browser's data")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);
                            let old_state = *browser;

                            if ui.checkbox(browser, text).changed() {
                                self.is_privacy_changed += 1;
                                tokio::spawn(async move {
                                    crate::get_privacy_setting::change_file(old_state, "browser").await;
                                });
                            }
                        }

                        let text1;
                        if self.is_privacy_changed != 0 {
                            text1 = "Save".to_string();
                        } else {
                            text1 = "Clear the PC".to_string();
                        }

                        
                        ui.add_space(16.0);

                        ui.horizontal(|ui| {
                            ui.add_space(650.0);

                            let text = egui::RichText::new(&text1)
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);

                            let btn = egui::Button::new(text)
                                .fill(egui::Color32::from_rgb(65, 85, 125))
                                .rounding(egui::Rounding::same(8.0));

                            if ui.add_sized([120.0, 36.0], btn).clicked() {
                                if text1 == "Save".to_string() {
                                    let path = "/etc/NetworkManager/conf.d/99-mac-randomization.conf";
                                    if std::path::Path::new(path).exists() {
                                        let _ = std::fs::remove_file(path);
                                        let _ = std::process::Command::new("systemctl")
                                            .args(["restart", "NetworkManager"])
                                            .status();
                                    }
                                                                        
                                    self.is_privacy_changed = 0;
                                } else {  
                                    self.clear_promise = Some(poll_promise::Promise::spawn_async(async move {
                                        let mut vector_of_errors = Vec::new();
                                        let _ = crate::get_privacy_setting::clear(&mut vector_of_errors).await;
                                        vector_of_errors
                                    }));    
                                }
                            }
                        });
                        
                        if let Some(promice) = &self.clear_promise {
                            if let Some(errors) = promice.ready() {
                                for group_of_error in errors {
                                    for error in group_of_error {
                                        ui.colored_label(egui::Color32::RED, error);
                                    }
                                }
                            }
                        }
                        ui.separator();
                    });
                } else if self.click == Clicked::Info {
                    ui.add_space(20.0);
                    ui.label(egui::RichText::new("bypassOS Info").size(24.0).strong());
                    ui.add_space(8.0);
                    ui.label("Short and anonymous system information: ");
                    ui.add_space(16.0);

                                        
                    let text = egui::RichText::new("Copy")
                        .color(egui::Color32::WHITE)
                        .strong()
                        .size(14.0);

                    let btn = egui::Button::new(text)
                        .fill(egui::Color32::from_rgb(65, 85, 125))
                        .rounding(egui::Rounding::same(8.0));

                    
                    if ui.add_sized([120.0, 36.0], btn).clicked() {
                        if let Some(info) = self.for_info.ready() {
                            if let Some(_) = info {
                                self.for_info_bool = Some(true);
                            } else {
                                self.for_info_bool = Some(false);
                            }
                        } else {
                            ui.spinner();
                        }
                    }

                    if self.for_info_bool == Some(true) {
                        ui.add_space(5.0);

                        ui.horizontal(|ui| {
                            ui.add_space(40.0);

                            let text = egui::RichText::new("Success!")
                                .color(egui::Color32::from_rgb(75, 181, 67))
                                .strong()
                                .size(20.0);
                            ui.label(text);
                        });
                    } else if self.for_info_bool == Some(false) {
                        ui.add_space(5.0);

                        ui.horizontal(|ui| {
                            ui.add_space(40.0);

                            let text = egui::RichText::new("Error!")
                                .color(egui::Color32::from_rgb(211, 47, 47))
                                .strong()
                                .size(20.0);
                            ui.label(text);
                        });
                    }
                }
            });
    }
}

impl MyApp {
    fn make_button(&mut self, ui: &mut Ui, label: &str, size: f32, target: Clicked) {
        let text = egui::RichText::new(label)
            .color(egui::Color32::WHITE)
            .strong()
            .size(size);
        let btn = egui::Button::new(text);
        let btn = if self.click == target {
            btn.fill(egui::Color32::from_rgb(65, 85, 125))
        } else {
            btn 
        };
        
        if ui.add_sized([150.0, 40.0], btn).clicked() {
            self.click = target;
        }
    }
}