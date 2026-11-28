# NeoUltrUI

**NeoUltrUI** is a native GUI framework written in Rust. It aims to provide a small, direct component API while keeping windowing, rendering, widgets, and layout as separate framework layers.

> Current status: 0.1.0 foundation. This repository contains a desktop application architecture and the first built-in widgets. It is an early release, not yet a feature-complete replacement for mature GUI toolkits.

## Quick start

Add NeoUltrUI to a Rust project:

~~~toml
[dependencies]
neoultrui = { git = "https://github.com/RyanGD2026/NeoUltrUI" }
~~~

Create an application:

~~~rust
use neoultrui::prelude::*;

fn main() -> Result<(), NeoUltrUIError> {
    let mut app = App::new();

    app.title("Meu app");
    app.dimension("900x600");
    app.frame_type(FrameType::BORDERLESS);

    app.run(|ui| {
        let text = ui.Text.new("Hello World!");
        text.set(|text| {
            text.set_font(Fonts::CASCADIA_CODE);
            text.size(18.0);
            // Integer colors use ARGB: 0xAARRGGBB.
            text.color(0xFF000000);
        });
        ui.AssetManager.add(text);

        let button = ui.Button.new("Press here");
        button.bounds(24.0, 72.0, 160.0, 44.0);
        button.on_click(|| println!("Button clicked!"));
        ui.AssetManager.add(button);
    })
}
~~~

The public API keeps the naming style proposed for NeoUltrUI: ui.Text.new(...), text.set(...), and ui.AssetManager.add(...). The manager belongs to the UIContent instance, so widgets are registered with ui.AssetManager, not with a process-global mutable singleton.

## Built-in components

| Component | Purpose |
| --- | --- |
| Text | Static text, font family, size, color, and position |
| Button | Clickable rectangular button with callback |
| Panel | Filled rectangular panel |
| AssetManager | Retains widget handles in rendering order |

## Application configuration

- App::new() creates an application.
- title(...) sets the native title.
- dimension("WIDTHxHEIGHT") sets logical window dimensions.
- size(width, height) accepts integer dimensions.
- frame_type(FrameType::NORMAL) uses native decorations.
- frame_type(FrameType::BORDERLESS) removes native decorations.
- run(|ui| { ... }) builds the UI and starts the blocking event loop.

## Rendering and dependencies

The initial desktop backend uses winit for native windows and events, softbuffer for presenting frames, tiny-skia for 2D geometry, and cosmic-text for text shaping and rasterization. The renderer is isolated from the public widget API so a GPU backend can be introduced later.

## Run the examples

~~~sh
cargo run --example hello_world
cargo run --example minimal
~~~

## Project status

See docs/architecture.md for architecture and known limitations. The first implementation intentionally focuses on a reliable foundation. Editable text fields, image widgets, automatic layout, accessibility, themes, and GPU acceleration are not implemented yet.

## License

MIT. See LICENSE.
