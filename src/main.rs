#![windows_subsystem = "windows"]

mod fonts;
mod icons;
mod layout;
mod palette;
mod renderer;
mod settings;
mod window;

use std::env;

fn main() {
    let mut args = env::args().skip(1);
    if let Some(cmd) = args.next() {
        match cmd.as_str() {
            "off" | "close" | "exit" | "stop" => {
                window::close_running_instance();
                return;
            }
            _ => {}
        }
    }

    if !window::claim_single_instance() {
        return;
    }

    window::run();
}
