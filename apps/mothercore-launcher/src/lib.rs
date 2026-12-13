//! The Mothercore animated Cyber-Glass launcher library (embeddable inside `mothercore.exe`
//! or built standalone as `mothercore-launcher.exe`).

mod deps;
mod mods;
mod optiscaler;
mod options;
mod paths;
mod play;
mod services;
mod settings;
mod system;
mod texts;
mod theme_fx;
mod ui;
mod update;

/// Runs the native animated Mothercore Launcher window (or its CLI flags `--dry-run`, `--update`,
/// `--get-deps`).
pub fn run_launcher(args: &[String]) -> eframe::Result<()> {
    let lang = args.iter().position(|a| a == "--lang").and_then(|i| args.get(i + 1)).cloned();
    let page = args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<usize>().ok());
    let root = paths::Root::find();
    if args.iter().any(|a| a == "--dry-run") {
        std::process::exit(dry_run(&root));
    }
    if args.iter().any(|a| a == "--update") {
        std::process::exit(update_now(&root));
    }
    if args.iter().any(|a| a == "--get-deps") {
        std::process::exit(get_deps(&root));
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 760.0])
            .with_min_inner_size([840.0, 580.0])
            .with_title("Mothercore Launcher")
            .with_icon(std::sync::Arc::new(ui::window_icon())),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Mothercore Launcher",
        options,
        Box::new(move |cc| {
            let app = ui::App::new(root, lang, page);
            ui::fonts(&cc.egui_ctx, app.chinese());
            ui::style(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

/// Entrypoint when embedded inside `mothercore.exe` and double-clicked with no arguments:
/// detaches any auto-spawned Explorer console window so only the animated Cyber-Glass UI appears.
pub fn run_embedded() -> anyhow::Result<()> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{
            FreeConsole, GetConsoleProcessList, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
        };
        let mut pids = [0u32; 4];
        // SAFETY: queries how many processes share this console; if only we own it (double-click
        // from Explorer), free it and clear the now-detached standard handles so child spawns
        // never fail DuplicateHandle with ERROR_NOT_SUPPORTED (os error 50).
        let count = unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) };
        if count <= 1 {
            // SAFETY: detaching our own unshared console and nulling stale handles.
            unsafe {
                FreeConsole();
                SetStdHandle(STD_INPUT_HANDLE, std::ptr::null_mut());
                SetStdHandle(STD_OUTPUT_HANDLE, std::ptr::null_mut());
                SetStdHandle(STD_ERROR_HANDLE, std::ptr::null_mut());
            }
        }
    }
    run_launcher(&[]).map_err(|e| anyhow::anyhow!("launcher window failed: {e}"))
}

fn dry_run(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    let s = settings::Settings::load(&root.ini());
    let Some(layer) = &root.layer else {
        println!("mothercore.exe not found (bin\\mothercore.exe, or mothercore.exe beside the launcher)");
        return 1;
    };
    if paths::game_exe(s.get("game_dir")) != paths::GameExe::Ok {
        println!("game folder not set or wrong in {}", root.ini().display());
        return 1;
    }
    if let Some(id) = paths::title_id(s.get("game_dir")) {
        let (file, menu) = play::menu_choices(&s, Some(layer));
        let data = layer.home.join("data").join(&id);
        for (name, values) in [("settings.ini", &file), ("menu_style.ini", &menu)] {
            for (k, v) in values {
                println!("{}: {k} = {v}", data.join(name).display());
            }
        }
    }
    let id = paths::title_id(s.get("game_dir"));
    for (k, v) in play::environment(&s, layer, id.is_some(), &paths::stamp_now()) {
        println!("{k}={v}");
    }
    println!("{} {}", layer.exe.display(), play::arguments(&s).join(" "));
    println!("log: {}", layer.home.join("logs").join("play.log").display());
    0
}

fn update_now(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    if !root.packaged {
        println!("not a release folder (no bin\\mothercore.exe beside the launcher)");
        return 1;
    }
    let release = match update::latest() {
        Ok(Some(r)) => r,
        Ok(None) => {
            println!("no release found");
            return 1;
        }
        Err(e) => {
            println!("check failed: {e:#}");
            return 1;
        }
    };
    let mine = update::order_of(&root.version);
    println!("installed {}, latest {}", root.version, release.version_text());
    if !mine.is_some_and(|m| release.order > m) {
        println!("up to date");
        return 0;
    }
    let progress: update::Progress = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    match update::install(root, &release, &progress) {
        Ok(()) => {
            println!("updated to {}", release.version_text());
            0
        }
        Err(e) => {
            println!("update failed: {e:#}");
            1
        }
    }
}

fn get_deps(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    let Some(layer) = &root.layer else {
        println!("mothercore.exe not found");
        return 1;
    };
    let mut sets = vec![deps::Set::Agility, deps::Set::Fsr];
    if system::has_nvidia() {
        sets.push(deps::Set::Dlss);
    }
    let progress: update::Progress = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let mut failed = 0;
    for set in sets {
        match deps::install(&layer.bin, set, &progress) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(e) => {
                failed += 1;
                println!("{set:?}: FAILED - {e:#}");
            }
        }
    }
    i32::from(failed > 0)
}
