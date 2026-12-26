use craft::elements::{Button, Container, Text};
use craft::events::Event;
use craft::theme::ColorRole;
use craft::{CraftRuntime, Role, fit_content, px};
use craft_builder::{Component, ElementBuilder, TextBuilder};
use serde::Deserialize;

use super::title;

pub(super) struct AsyncWeatherDemo {
    status: Text,
}

pub(super) struct RefreshWeather;

#[derive(Deserialize)]
struct WeatherResponse {
    current: CurrentWeather,
}

#[derive(Deserialize)]
struct CurrentWeather {
    time: String,
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: u8,
    weather_code: u8,
    wind_speed_10m: f64,
}

impl Component<Container> for AsyncWeatherDemo {
    type Message = RefreshWeather;

    fn view(&self) -> Container {
        let button = Button::new()
            .padding(px(5.0), px(15.0), px(5.0), px(15.0))
            .border_radius_all((4.0, 4.0))
            .background_role(ColorRole::Primary)
            .push(Text::new("Refresh Weather").selectable(false))
            .on_click(|event| {
                event.stop_propagation();
                RefreshWeather
            });

        Container::column()
            .row_gap(px(8.0))
            .push(title("Amsterdam Weather"))
            .push(button)
            .push(&self.status)
            .push(Text::new("Weather data by Open-Meteo").font_size(12.0))
    }

    fn update(&mut self, _: RefreshWeather) {
        self.status.set_text("Loading...");
        let status = self.status.downgrade();
        CraftRuntime::spawn_local(async move {
            let result = fetch_amsterdam_weather().await;
            let Some(status) = status.upgrade() else { return };
            let message = match result {
                Ok(weather) => format!(
                    "{}\n{:.1} °C (feels like {:.1} °C)\nHumidity: {}%\nWind: {:.1} km/h\nUpdated: {}",
                    weather_description(weather.weather_code),
                    weather.temperature_2m,
                    weather.apparent_temperature,
                    weather.relative_humidity_2m,
                    weather.wind_speed_10m,
                    weather.time,
                ),
                Err(error) => format!("Request failed: {error}"),
            };
            status.set_text(&message);
        });
    }
}

impl AsyncWeatherDemo {
    pub(super) fn new() -> Self {
        Self {
            status: Text::new("Click the button for the current conditions.")
                .accessibility_role(Role::Status)
                .width(fit_content())
                .max_width(px(280.0))
                .font_size(14.0),
        }
    }
}

async fn fetch_amsterdam_weather() -> Result<CurrentWeather, String> {
    let response = reqwest::get(
        "https://api.open-meteo.com/v1/forecast?latitude=52.374&longitude=4.8897&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m&timezone=Europe%2FAmsterdam",
    )
    .await
    .map_err(|error| error.to_string())?
    .error_for_status()
    .map_err(|error| error.to_string())?;

    let weather = response
        .json::<WeatherResponse>()
        .await
        .map_err(|error| error.to_string())?;

    Ok(weather.current)
}

fn weather_description(code: u8) -> &'static str {
    match code {
        0 => "Clear sky",
        1..=3 => "Partly cloudy",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "Unknown conditions",
    }
}
