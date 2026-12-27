#[cfg(feature = "thin")]
#[test]
fn thin_icon_compiles() {
    let _ = iced_phosphor::thin::acorn();
}

#[cfg(feature = "light")]
#[test]
fn light_icon_compiles() {
    let _ = iced_phosphor::light::acorn();
}

#[cfg(feature = "regular")]
#[test]
fn regular_icon_compiles() {
    let _ = iced_phosphor::regular::acorn();
}

#[cfg(feature = "bold")]
#[test]
fn bold_icon_compiles() {
    let _ = iced_phosphor::bold::acorn();
}

#[cfg(feature = "fill")]
#[test]
fn fill_icon_compiles() {
    let _ = iced_phosphor::fill::acorn();
}

#[cfg(feature = "duotone")]
#[test]
fn duotone_icon_compiles() {
    let _ = iced_phosphor::duotone::acorn();
}

#[test]
fn icon_aliases_have_consistent_names_across_weights() {
    use iced_phosphor::{bold, duotone, fill, light, regular, thin};

    let _: [iced::widget::Text<'_>; 12] = [
        thin::folder(),
        thin::folder_notch(),
        light::folder(),
        light::folder_notch(),
        regular::folder(),
        regular::folder_notch(),
        bold::folder(),
        bold::folder_notch(),
        fill::folder(),
        fill::folder_notch(),
        duotone::folder(),
        duotone::folder_notch(),
    ];
}
