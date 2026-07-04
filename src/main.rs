#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::Deserialize;
use reqwest::Error;
use std::{sync::{Arc, Mutex}, time::Duration};

pub mod gui;

#[derive(Deserialize, Debug)]
pub struct GeoLoc {
    status: String,
    country: String,
    city: String,
    lat: f32,
    lon: f32,
    timezone: String,
    query: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct WeatherData {
    pub current: CurrentWeather,
}
#[derive(Deserialize, Debug, Clone)]
pub struct CurrentWeather {
    pub temperature_2m: f64,
    pub relative_humidity_2m: i32,
    pub cloud_cover: i32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct FullData {
    pub city: String,
    pub timezone: String,
    pub weatherdata: WeatherData,
}

pub async fn weather_update() -> Result<FullData, Box<dyn std::error::Error>> {
        let vpn_proxy = reqwest::Proxy::all("sock5://127.0.0.1:10808")?;
        let client = reqwest::Client::builder()
            .proxy(vpn_proxy).hickory_dns(true).build()?;
        let geo_req_url = format!("http://ip-api.com/json/?fields=status,country,city,lat,lon,timezone,query");

        let geo_resp = client.get(&geo_req_url).send().await?.json::<GeoLoc>().await?;

        let weather_url = format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,cloud_cover&forecast_days=1", geo_resp.lat, geo_resp.lon);
        let weather_resp = client.get(&weather_url).send().await?.json::<WeatherData>().await?;

        let cloud_status =  match weather_resp.current.cloud_cover {
             0..25 => "light cloudy",
             26..75 => "cloudy",
             76..100 => "completely cloudy",
             _ => "unknown"
        };
   Ok(FullData {
    city: geo_resp.city,
    timezone: geo_resp.timezone,
    weatherdata: weather_resp
   })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let weather = Arc::new(Mutex::new(None::<FullData>));
    let weather_for_task  = Arc::clone(&weather);
    let weather_for_gui = Arc::clone(&weather);
    let handle = tokio::spawn(async move {
        loop {
            match weather_update().await {
                Ok(weather) => {
                    let mut guard = weather_for_task.lock().unwrap();
                    *guard = Some(weather);
                }
                Err(err) => {
                    eprintln!("{err}");
                }
            }
            tokio::time::sleep(Duration::from_mins(1));
        }
    });
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_transparent(true)
            .with_decorations(false)
            .with_inner_size([300.0, 250.0]),
        ..Default::default()
    };
    eframe::run_native("Погода", native_options, Box::new(|_cc| {Ok(Box::new(gui::WeatherApp::new(weather_for_gui)))}));
    Ok(())
}