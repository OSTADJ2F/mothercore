//! Standalone Fathercore Launcher binary wrapper.
#![windows_subsystem = "windows"]

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    fathercore_launcher::run_launcher(&args)
}
