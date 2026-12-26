# Overview

## What is Craft?

Craft is a retained Rust GUI library.
Elements and events are the low level primitives that make up a Craft app.
Elements are cloneable and reference counted at runtime.
While the code remains safe, this is a tradeoff between Rust's focus on compile time correctness and ease of use.
Styling and layout are roughly based on the web.
Keeping application state and UI tree in sync is left up the developer.
Use `MaterialTheme::global()` to read the application theme and `MaterialTheme::update_global(|theme| ...)` to change colors, typography, or shapes across all windows.
It should be quite easy to add in Elm, reactive diffing, or fine grain reactivity on top.
If you are looking for a simple framework without the borrow checker getting in your way you may find Craft interesting.

## Hello World
A simple app can be setup as follows.
Note craft_main is blocking and will run until all windows have closed.

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2024"

[dependencies]
craft_gui = "0.2"

[profile.dev.package."*"]
opt-level = 1
```

```rust
use craft::elements::{Element, Text, Window};
use craft::{CraftOptions, craft_main};

fn main() {
    Window::new("Hello World App").push_child(Text::new("Hello World!"));
    craft_main(CraftOptions::basic("hello_world_app"));
}
```
