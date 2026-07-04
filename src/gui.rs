use std::sync::{Arc, Mutex};
use eframe::{egui, App, run_native};
use egui::UiKind::CentralPanel;
use chrono::{TimeZone, Utc, Weekday::Tue};
use chrono_tz::Tz;
use crate::FullData;

pub struct WeatherApp {
    weather_store: Arc<Mutex<Option<FullData>>>,
    current_display: Option<FullData>,

    // поля настроек и прозрачности
    show_settings: bool,
    bg_alpha: f32,
}
impl WeatherApp {
    pub fn new(weather_store: Arc<Mutex<Option<FullData>>>) -> Self {
        Self {
            weather_store,
            current_display: None,
            show_settings: false,
            bg_alpha: 0.85,
        }
    }
}
impl eframe::App for WeatherApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let base_color = ui.visuals().window_fill();
        
        let transparent_frame = egui::Frame::none()
            .fill(base_color.linear_multiply(self.bg_alpha))
            .inner_margin(16.0);

        egui::CentralPanel::default()
            .frame(transparent_frame)
            .show(ui.ctx(), |ui| {
            
                let drag_response = ui.interact(ui.max_rect(), egui::Id::new("window_drag_area"), egui::Sense::drag());
                if drag_response.dragged() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

            if let Ok(guard) = self.weather_store.try_lock() {
                if let Some(new_data)= &*guard {
                    self.current_display = Some(new_data.clone());
                }
            }
            
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                let content_width = 270.0;

                ui.allocate_ui(egui::vec2(content_width, 0.0), |ui| {
                    ui.horizontal(|ui| {
                    if ui.button(if self.show_settings {"Закрыть"} else {"⚙"}).clicked() {
                        self.show_settings = !self.show_settings;
                    }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Выход").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
                });

                ui.add_space(8.0);

                if self.show_settings {
                    egui::Frame::none() 
                        .fill(ui.visuals().widgets.noninteractive.bg_fill)
                        .rounding(8.0)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Настройки интерфейса"));

                            ui.horizontal(|ui| {
                                ui.label("Прозрачность фона");
                                ui.add(egui::Slider::new(&mut self.bg_alpha, 0.0..=1.0).text(""));
                            });
                        });
                        ui.add_space(10.0);
                }
                match &self.current_display {
                    Some(weather) => {
                        egui::Frame::none()
                         .fill(ui.visuals().widgets.noninteractive.bg_fill)
                         .rounding(8.0)
                         .inner_margin(8.0)
                         .show(ui, |ui| {
                        ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("📍 {}", weather.city)).size(16.0).strong());
                    
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Ok(tz) = weather.timezone.parse::<Tz>() {
                                let local_time = Utc::now().with_timezone(&tz);
                                ui.label(egui::RichText::new(local_time.format("%H:%M").to_string()).weak());
                                }
                            });
                        });
                        });
                    ui.add_space(10.0);

                    egui::Frame::none()
                        .fill(ui.visuals().window_fill())
                        .rounding(12.0)
                        .inner_margin(16.0)
                        .stroke(egui::Stroke::new(1.0, ui.visuals().extreme_bg_color))
                        .show(ui, |ui| {
                            egui::Grid::new("weather_details")
                            .num_columns(2)
                            .spacing([40.0, 8.0])
                            .show(ui, |ui| {
                                ui.label("t°:");
                                ui.strong(format!("{} °C", weather.weatherdata.current.temperature_2m));
                                ui.end_row();

                                ui.label("💧:");
                                ui.strong(format!("{} %", weather.weatherdata.current.relative_humidity_2m));
                               ui.end_row();

                                ui.label("☁️:");
                                ui.strong(format!("{} %", weather.weatherdata.current.cloud_cover));
                                ui.end_row();
                            });
                        });
                    }
                    None => {
                        ui.spinner();
                        ui.label("Ожидание данных от сервера погоды...");
                    }
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(30));
            });
        });
    }
}