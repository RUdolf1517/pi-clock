pub mod clock;
pub mod display;
/// Библиотечный корень: экспортирует модули для использования в tray-бинарнике.
pub mod fraction;
#[cfg(feature = "tray-app")]
pub mod tray;
pub mod tui;
