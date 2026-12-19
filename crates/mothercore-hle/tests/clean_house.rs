use std::fs;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if matches!(name.as_ref(), ".git" | "target" | "backup" | "node_modules") {
                continue;
            }
            walk(&path, files);
        } else if path.is_file() {
            files.push(path);
        }
    }
}

#[test]
fn clean_house_forbidden_literals_stay_out_of_tracked_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let mut files = Vec::new();
    walk(&root, &mut files);

    let forbidden = [
        ("retail executable", concat!("game_scarlett", "_master.exe")),
        ("retail archive", concat!("appdata0", ".rpf")),
        ("old build label", concat!("1.0.", "2.1")),
        ("old label", concat!("Ditto", "SR")),
        ("old label", concat!("MV", "FG")),
        ("classic menu style key", concat!("look.menu_style", ".classic")),
    ];

    let mut hits = Vec::new();
    for path in files {
        let Ok(meta) = fs::metadata(&path) else { continue };
        if meta.len() > 8 * 1024 * 1024 {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else { continue };
        let Ok(text) = String::from_utf8(bytes) else { continue };
        for (line_no, line) in text.lines().enumerate() {
            for &(label, literal) in &forbidden {
                if line.contains(literal) {
                    let rel = path.strip_prefix(&root).unwrap_or(&path).display();
                    hits.push(format!("{rel}:{}: {label}", line_no + 1));
                }
            }
        }
    }

    assert!(
        hits.is_empty(),
        "forbidden clean-house text remains:\n{}",
        hits.join("\n")
    );
}
