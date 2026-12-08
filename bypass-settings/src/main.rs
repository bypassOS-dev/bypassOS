use eframe::egui;
use poll_promise::Promise;

use crate::get_wallpaper::get_wallpaper;
mod wifi_list;
mod get_wallpaper;

#[tokio::main]
async fn main() {
    let option = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Settings", 
        option, 
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(MyApp::default()))
        }
    )).unwrap();
}

struct MyApp {
    is_wifi_clicked: bool,
    is_quick_clicked: bool,
    is_wallpaper_clicked: bool,
    for_wifi: Promise<(i32, String)>,
    for_wallpaper: Promise<String>,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            is_wifi_clicked: false,
            is_quick_clicked: false,
            is_wallpaper_clicked: false,
            for_wifi: Promise::spawn_async(wifi_list::wifi()),
            for_wallpaper: Promise::spawn_async(get_wallpaper()),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |_ui| {
            ctx.set_visuals(egui::Visuals::light());
            egui::SidePanel::left("left_menu")
                .exact_width(180.0) 
                .show(ctx, |ui| {
                    ui.add_space(10.0); 

                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.scope(|ui| {
                            let visual = &mut ui.visuals_mut().widgets;
                            //=================================================================
                            visual.inactive.weak_bg_fill = egui::Color32::from_rgb(70,70,70);

                            visual.hovered.weak_bg_fill = egui::Color32::from_rgb(80,80, 80);
                            visual.hovered.expansion = -3.0;

                            visual.active.weak_bg_fill = egui::Color32::from_rgb(90, 90, 90);
                            visual.active.expansion = -6.0;
                            //=================================================================
                            let text = egui::RichText::new("Quick Settings")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }

                            let text = egui::RichText::new("Display")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }

                            let text = egui::RichText::new("Wallpaper")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(16.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.is_wallpaper_clicked = true
                            }

                            let text = egui::RichText::new("Wi-fi")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.is_wifi_clicked = true
                            }

                            let text = egui::RichText::new("Date & Time")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }
                            //==================================================================
                        })
                    });
                });
            
            egui::CentralPanel::default().show(ctx, |ui| {
                if self.is_wifi_clicked {
                    ui.vertical_centered(|ui| {
                        let text = egui::RichText::new("Wi-fi settings")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(30.0);
                        ui.heading(text);
                    });

                    ui.separator();

                    if let Some((code, wifi)) = self.for_wifi.ready() {
                        if *code == 0 {
                            let text = egui::RichText::new("List of Wi-Fi:")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(20.0);
                            ui.heading(text);

                            for line in wifi.lines() {
                                let line = format!("      {}", line);

                                let line = egui::RichText::new(line)
                                    .color(egui::Color32::BLACK)
                                    .size(15.0);

                                ui.heading(line);
                            }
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
                        ui.vertical_centered(|ui| {
                        let text = egui::RichText::new("List of Wi-Fi:")
                            .color(egui::Color32::BLACK)
                            .strong()
                            .size(20.0);
                        ui.heading(text);
                        });

                        ui.heading("Please wait, we are checking your network....");

                        ui.add_space(150.0);

                        ui.separator();
                    }
                } else if self.is_quick_clicked {

                } else if self.is_wallpaper_clicked {
                    if let Some(text) = self.for_wallpaper.ready() {
                        ui.heading("Current wallpaper: ");
                        ui.add(
                            egui::Image::new(text)
                                .fit_to_exact_size(egui::vec2(100.0, 100.0))
                        );

                    } else {
                        ui.heading("Please wait, we are finding your wallpaper...");
                    }
                    
                } else {
                    ui.heading("HELLO");
                }
            });
        });
    }
}