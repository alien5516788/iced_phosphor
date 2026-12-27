# iced_phosphor

Phosphor Icons for [Iced](https://iced.rs/), a cross-platform GUI library for Rust.

This crate bundles the Phosphor font files and provides icon functions that return Iced `Text` widgets.

## Features

- Six icon weights: Thin, Light, Regular, Bold, Fill, and Duotone.
- Generated Rust functions for the icons included in the Phosphor selection files.
- Icon functions return `iced::widget::Text` widgets.

![Showcase](./screenshots/showcase.png)

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
iced_phosphor = { git = "https://github.com/alien5516788/iced_phosphor" }
```

By default only the `regular` weight is enabled. The library uses `iced_widget` and leaves the renderer, window system and executor choices to your Iced 0.14 application.

Enable specific weights:

```toml
iced_phosphor = {
    git = "https://github.com/alien5516788/iced_phosphor",
    features = ["fill", "regular"]
}
```

Enable all at once:

```toml
iced_phosphor = {
    git = "https://github.com/alien5516788/iced_phosphor",
    features = ["full"]
}
```

Available features: `thin`, `light`, `regular`, `bold`, `fill`, `duotone`, `full`.

## Usage

```rust
use iced::widget::{column, text};
use iced::{Alignment, Element, Theme, color};

use iced_phosphor::{fill, regular}; // Import weights

fn main() -> iced::Result {
    iced::application(|| (), update, view)
        .title("Phosphor Icons")
        .theme(Theme::Dark)
        .font(iced_phosphor::FONT_FILL) // Register fonts
        .font(iced_phosphor::FONT_REGULAR)
        .run()
}

fn update(_: &mut (), _: ()) {}

fn view(_: &()) -> Element<'_, ()> {
    column![
        text("Regular heart").size(20),
        regular::heart().size(32).color(color!(0xd90166)), // Call icons

        text("Filled heart").size(20),
        fill::heart().size(32).color(color!(0xd90166)),
    ]
    .spacing(12)
    .padding(24)
    .align_x(Alignment::Center)
    .into()
}
```

## Development

Run `cargo test` to test the default weight. Run `cargo test --all-features --all-targets` to test every weight and compile both examples. The examples and tests use the full `iced` crate as a development dependency.

Iced 0.14 requires a renderer for release builds. Applications supply one through their Iced features. For a standalone release build of this library, use `cargo build --release --features iced_widget/wgpu`.

Run `python3 tools/generate.py` after changing the assets. The generator reads the font families, icon names, aliases and codepoints from each weight's `selection.json` and writes all Rust files in `src/` and the icon tests in `tests/icons.rs`. Run `python3 tools/generate.py --check` to verify these files without rewriting them.

## Credits

This crate uses [Phosphor Icons](https://phosphoricons.com/).

Phosphor Icons are distributed under the MIT License.
See [LICENSE](./LICENSE) for the license text.
