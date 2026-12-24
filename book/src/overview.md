# Overview

## What is Rude?

Rude is a retained Rust GUI library.
Elements and events are the low level primitives that make up a Rude app.
Elements are cloneable and reference counted at runtime.
While the code remains safe, this is a tradeoff between Rust's focus on compile time correctness and ease of use.
Styling and layout are roughly based on the web.
Keeping application state and UI tree in sync is left up the developer.
Use `MaterialTheme::global()` to read the application theme and `MaterialTheme::update_global(|theme| ...)` to change colors, typography, or shapes across all windows.
It should be quite easy to add in Elm, reactive diffing, or fine grain reactivity on top.
If you are looking for a simple framework without the borrow checker getting in your way you may find Rude interesting.

## Hello World
A simple app can be setup as follows.
Note rude_main is blocking and will run until all windows have closed.

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2024"

[dependencies]

[dependencies.rude]
git = "https://github.com/Rude/Rude.git"
rev = "c608ee19e89f5f14272caef48a571be90cd75509"
features = ["default"]

[profile.dev.package."*"]
opt-level = 1
```

```rust
use rude::elements::{Element, Text, Window};
use rude::{RudeOptions, rude_main};

fn main() {
    Window::new("Hello World App").push(Text::new("Hello World!"));
    rude_main(RudeOptions::basic("hello_world_app"));
}
```
