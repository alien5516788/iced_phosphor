# iced_phosphor

[crates.io](https://crates.io/crates/iced_phosphor) · [API documentation](https://docs.rs/iced_phosphor/)

Phosphor Icons for [Iced](https://iced.rs/), a cross-platform GUI library for Rust.

This crate bundles the Phosphor font files and provides icon functions that return Iced `Text` widgets.

## Features

- Six icon weights: Thin, Light, Regular, Bold, Fill, and Duotone.
- Generated Rust functions for the icons included in the Phosphor selection files.
- Icon functions return `iced::widget::Text` widgets.

![Phosphor icons in all six weights](./screenshots/showcase.png)

## Installation

Add `iced_phosphor` from crates.io to your Iced 0.14 project.

```sh
cargo add iced_phosphor
```

Or add the dependency directly to `Cargo.toml`.

```toml
[dependencies]
iced_phosphor = "0.2.0"
```

The library uses `iced_widget` and leaves the renderer, window system and executor choices to your application.

### Icon weights

Only `regular` is enabled by default. Use `features` to add weights. To use just `thin` and `bold`, disable the default weight as shown below.

```toml
iced_phosphor = { version = "0.2.0", default-features = false, features = ["thin", "bold"] }
```

Use `full` to enable all six weights.

```toml
iced_phosphor = { version = "0.2.0", features = ["full"] }
```

Individual weight features are `thin`, `light`, `regular`, `bold`, `fill`, and `duotone`.

## Usage

This example uses the default `regular` weight and adds `fill`. Register both fonts before calling their icon functions.

```toml
[dependencies]
iced = "0.14"
iced_phosphor = { version = "0.2.0", features = ["fill"] }
```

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
