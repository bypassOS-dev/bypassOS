use eframe::egui;

fn main() {
    let option = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Settings", 
        option, 
        Box::new(|_cc| Ok(Box::new(MyApp::default())))
    ).unwrap();
}

struct MyApp {
    is_wifi_clicked: bool
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            is_wifi_clicked: false
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |_ui| {
            egui::SidePanel::left("left_menu")
                .exact_width(180.0) 
                .show(ctx, |ui| {
                    ui.add_space(10.0); 

                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.scope(|ui| {
                            let visual = &mut ui.visuals_mut().widgets;
                            //=================================================================
                            visual.inactive.weak_bg_fill = egui::Color32::from_rgb(170,170,170);

                            visual.hovered.weak_bg_fill = egui::Color32::from_rgb(200,200,200);
                            visual.hovered.expansion = -3.0;

                            visual.active.weak_bg_fill = egui::Color32::from_rgb(250, 250, 250);
                            visual.active.expansion = -6.0;
                            //=================================================================
                            let text = egui::RichText::new("Quick Settings")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }

                            let text = egui::RichText::new("Display")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }

                            let text = egui::RichText::new("Wallpaper")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(16.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {

                            }

                            let text = egui::RichText::new("Wi-fi")
                                .color(egui::Color32::BLACK)
                                .strong()
                                .size(14.0);   
                            let btn = egui::Button::new(text);
                            if ui.add_sized([150.0, 40.0], btn).clicked() {
                                self.is_wifi_clicked = true
                            }

                            let text = egui::RichText::new("Date & Time")
                                .color(egui::Color32::BLACK)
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
                     ui.heading("List of wi-fi: ");
                     ui.add_space(10.0);
                     ui.label("wi-fi");
                     ui.label("FREE_Wi-fi_NOT_STEALER");
                } else {
                    ui.heading("HELLO");
                }
            });
        });
    }
}