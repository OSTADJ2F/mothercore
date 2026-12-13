//! Standalone Mothercore Launcher binary wrapper.
#![windows_subsystem = "windows"]

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    mothercore_launcher::run_launcher(&args)
}
