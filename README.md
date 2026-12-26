# Craft

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-Unlicense-blue.svg" alt="License: Unlicense"></a>
  <a href="https://discord.gg/Atb8nuAub2"><img src="https://img.shields.io/discord/1382383100562243746?logo=discord&logoColor=%23ffffff&labelColor=%236A7EC2&color=%237389D8" alt="Discord"></a>
</p>

## Introduction
Craft is a retained-mode GUI library for building desktop applications in Rust.

## Installation
Install the `craft_gui` package with `cargo add craft_gui`. In Rust, import the library as `craft`.

For the counter example, add these dependencies to `Cargo.toml`.

```toml
[dependencies.craft_gui]
version = "0.2"
default-features = false
features = ["system_fonts", "vello_gpu_renderer"]

[dependencies.craft_builder]
version = "0.2"
```

## Example

```rust
use craft::elements::{Button, Container, Text, Window};
use craft::events::Event;
use craft::style::{AlignItems, JustifyContent};
use craft::{CraftOptions, craft_main, pct, px, rgb};

use craft_builder::{Component, ElementBuilder, TextBuilder};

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

        Container::column()
            .width(pct(100))
            .height(pct(100))
            .align_items(AlignItems::Center)
            .justify_content(JustifyContent::Center)
            .row_gap(px(12))
            .push(&self.count_text)
            .push(
                Container::row()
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
    craft_main(CraftOptions::basic("Counter"));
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

Run `cargo run -p gallery` to open the widget gallery.

<p>
  <img src="./images/gallery.png" alt="The Craft widget gallery." width="40%">
  <img src="./images/counter.png" alt="The Craft counter example." width="40%">
</p>

## FAQ
### 1. Are Android, iOS, and the Web Supported? 
Craft can run on those platforms, but they are not officially supported. We would like to support those platforms, but it requires a lot of platform integration. Please use SwiftUI, Jetpack Compose, Flutter, and etc.

### 2. Why do I have to clone an `Element` into a separate variable before using it in a callback?
`Element` is `Clone`, but not `Copy`, so it requires a clone. Luckily, there is a Rust project goal for improving the ergonomics, so that an explicit clone is not required:
https://github.com/rust-lang/rust-project-goals/issues/107

## License
Distributed under the Unlicense License. See the [LICENSE](./LICENSE) for more information.
