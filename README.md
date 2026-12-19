<p align="center"><img src="./images/retgui_logo.svg" alt="The RetGui logo" width="40%"></p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-Unlicense-blue.svg" alt="License: Unlicense"></a>
  <a href="https://discord.gg/Atb8nuAub2"><img src="https://img.shields.io/discord/1382383100562243746?logo=discord&logoColor=%23ffffff&labelColor=%236A7EC2&color=%237389D8" alt="Discord"></a>
</p>

## Introduction
RetGui is a Rust library for creating desktop user interfaces.

## Installation
Add the following to your `Cargo.toml`:
```toml
[dependencies.retgui]
git = "https://github.com/RetGui/RetGui"
default-features = false
features = ["system_fonts", "vello_gpu_renderer"]

[dependencies.retgui_builder]
git = "https://github.com/RetGui/RetGui"
```

## Example

```rust
use retgui::elements::{Button, Container, Text, Window};
use retgui::events::Event;
use retgui::style::{AlignItems, FlexDirection, JustifyContent};
use retgui::{RetGuiOptions, pct, px, retgui_main, rgb};

use retgui_builder::{Component, ElementBuilder, TextBuilder};

struct Counter {
    count: i64,
    count_text: Text,
}

impl Counter {
    fn new() -> Self {
        Self {
            count: 0,
            count_text: Text::new("Count: 0"),
        }
    }
}

#[derive(Clone, Copy)]
enum CounterMessage {
    Increment,
    Decrement,
}

impl Component<Container> for Counter {
    type Message = CounterMessage;

    fn view(&self) -> Container {
        let create_button = |label: &str, background, message: CounterMessage| {
            Button::new()
                .padding_all(px(6))
                .background_color(background)
                .on_click(move |event| {
                    event.stop_propagation();
                    message
                })
                .push(Text::new(label).color(rgb(32, 41, 46)).selectable(false))
        };

        Container::new()
            .width(pct(100))
            .height(pct(100))
            .flex_direction(FlexDirection::Column)
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .row_gap(px(12))
            .push(&self.count_text)
            .push(
                Container::new()
                    .column_gap(px(8))
                    .push(create_button(
                        "Decrement",
                        rgb(255, 226, 216),
                        CounterMessage::Decrement,
                    ))
                    .push(create_button(
                        "Increment",
                        rgb(212, 241, 229),
                        CounterMessage::Increment,
                    )),
            )
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            CounterMessage::Increment => self.count += 1,
            CounterMessage::Decrement => self.count -= 1,
        }
        self.count_text.set_text(&format!("Count: {}", self.count));
    }
}

pub fn main() {
    Window::new("Counter").push(Counter::new());
    retgui_main(RetGuiOptions::basic("Counter"));
}
```

## Supported Platforms
| Platform | Status                             | Accessibility Status |
|----------|------------------------------------|----------------------|
| Windows  | Officially supported               | In Progress          |
| macOS    | Officially supported               | Planned              |
| Linux    | Officially supported               | Planned              |
| Web      | Runs, but not officially supported | TBD                  |
| Android  | Runs, but not officially supported | TBD                  |
| iOS      | Runs, but not officially supported | TBD                  |

## Features
| Feature               | Description                                                                 | Platforms Not Supported |
|-----------------------|-----------------------------------------------------------------------------|-------------------------|
| audio                 | Plays audio with MiniAudio on desktop and HTML audio on the web.            | Android and iOS         |
| video                 | Enables MP4 playback via GStreamer.                                      | Android and iOS         |
| clipboard             | Enables clipboard support in text elements.                                 |                         |
| vello_cpu_renderer    | Enables the Vello CPU renderer.                                             |                         |
| vello_gpu_renderer | Enables the Vello Hybrid renderer.                                          |                         |
| http_client           | Enables the HTTP client, which allows loading resources from URLs and more. |                         |
| system_fonts          | Tells the font engine to load system fonts automatically.                   |                         |
| png                   | Enables decoding PNG images.                                                |                         |
| jpeg                  | Enables decoding JPEG images                                                |                         |
| markdown              | Provides the ability to render markdown via an element.                     |                         |
| link                  | Allows opening links with your default browser.                             |                         |

## Showcase

Run `cargo run -p gallery` to open the widget gallery. The **Theme studio** page lets you edit the global palette, type scale, and corner shapes. Use **Switch theme** at the top right from any page. Run `cargo run -p theme_studio` for the standalone example.

<p>
  <img src="./images/gallery.png" alt="The RetGui gallery example." width="40%">
  <img src="./images/counter.png" alt="The RetGui counter example." width="40%">
</p>

## FAQ
### 1. Are Android, iOS, and the Web Supported? 
RetGui can run on those platforms, but they are not officially supported. We would like to support those platforms, but it requires a lot of platform integration. Please use SwiftUI, Jetpack Compose, Flutter, and etc.

### 2. Why do I have to clone an `Element` into a separate variable before using it in a callback?
`Element` is `Clone`, but not `Copy`, so it requires a clone. Luckily, there is a Rust project goal for improving the ergonomics, so that an explicit clone is not required:
https://github.com/rust-lang/rust-project-goals/issues/107

## License
Distributed under the Unlicense License. See the [LICENSE](./LICENSE) for more information.
