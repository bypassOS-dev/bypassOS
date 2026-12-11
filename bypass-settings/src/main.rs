use eframe::egui;
use poll_promise::Promise;

use crate::get_wallpaper::get_wallpaper;
mod wifi_list;
mod get_wallpaper;
mod find_out_the_time;


#[derive(PartialEq)]
enum Clicked {
    Wifi,
    Quick,
    Wallpaper,
    None, 
    Display,
    DateAndTime,
}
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
    click: Clicked,
    for_wifi: Promise<(i32, String)>,
    for_wallpaper: Promise<String>,
    for_date_and_time: Promise<(i32, String)>
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            click: Clicked::None,
            for_wifi: Promise::spawn_async(wifi_list::wifi()),
            for_wallpaper: Promise::spawn_async(get_wallpaper()),
            for_date_and_time: Promise::spawn_async(crate::find_out_the_time::find_out_the_time())
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
                                self.click = Clicked::Quick
                            }

                            let text = egui::RichText::new("Display")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.click = Clicked::Display
                            }

                            let text = egui::RichText::new("Wallpaper")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(16.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.click = Clicked::Wallpaper;
                            }

                            let text = egui::RichText::new("Wi-fi")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.click = Clicked::Wifi;
                            }

                            let text = egui::RichText::new("Date & Time")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.click = Clicked::DateAndTime
                            }
                            //==================================================================
                        })
                    });
                });
            
            egui::CentralPanel::default().show(ctx, |ui| {
                if self.click == Clicked::Wifi {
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
                } else if self.click == Clicked::Quick {
                    let text = egui::RichText::new("Quick Settings:")
                        .color(egui::Color32::BLACK)
                        .strong()
                        .size(20.0);
                    ui.heading(text);
                } else if self.click == Clicked::Wallpaper {
                    if let Some(text) = self.for_wallpaper.ready() {
                        let path = text.trim();
                        let uri = if path.starts_with("file://") {
                            path.to_string()
                        } else {
                            format!("file://{path}")
                        };

                        ui.heading("Current wallpaper: ");
                        ui.add(
                            egui::Image::new(uri)
                                .fit_to_exact_size(egui::vec2(320.0, 180.0))
                        );

                    } else {
                        ui.heading("Please wait, we are finding your wallpaper...");
                    }
                    
                } else if self.click == Clicked::Display{
                    let text = egui::RichText::new("Display Settings:")
                        .color(egui::Color32::BLACK)
                        .strong()
                        .size(20.0);
                    ui.heading(text);
                } else if self.click == Clicked::DateAndTime {
                    let text = egui::RichText::new("Date and Time Settings:")
                        .color(egui::Color32::BLACK)
                        .strong()
                        .size(20.0);
                    ui.heading(text);

                    if let Some((num, output)) = self.for_date_and_time.ready() {
                        if *num == 0 {
                            // Succes
                            let text = egui::RichText::new(output)
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(15.0);
                            ui.heading(text);
                        } else {
                            // Error
                            let text = format!("Error: {}", output);
                            let text = egui::RichText::new(text)
                                .color(egui::Color32::RED)
                                .strong()
                                .size(15.0);
                            ui.heading(text);
                        }
                    } else {
                        ui.heading("Please wait, we are checking your time...");
                    }
                }
            });
    }
}