// Prevents an extra console window in release builds on non-macOS targets.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    wordpop_studio_lib::run();
}
