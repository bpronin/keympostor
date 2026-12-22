use native_windows_gui::Font;
use std::sync::LazyLock;

pub static INFO_LABEL_FONT: LazyLock<Font> = LazyLock::new(|| {
    let mut font = Font::default();
    Font::builder()
        .family("Consolas")
        .size(28)
        .weight(700)
        .build(&mut font)
        .expect("Failed to build font");
    font
});

pub static BIG_MONO_FONT: LazyLock<Font> = LazyLock::new(|| {
    let mut font = Font::default();
    Font::builder()
        .family("Consolas")
        .size(18)
        .build(&mut font)
        .expect("Failed to build font");
    font
});
