//! What NSH offers that the app's screens may not use as it comes. Source checks, since a headless run
//! cannot see the real window.
//!
//! - The app draws its own modals inside the window (`ui::modal`); the native dialog layer of NSH
//!   (`nsh_base::dialog()`) does not paint on Windows.
//! - Since NSH 0.11 Windows corrects the spelling in every input by default, which would rewrite symbols,
//!   the names of setups and Vietnamese words.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// Every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("the source folder is readable") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The app's source files, each with its code.
fn app_code() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    assert!(files.len() > 20, "the source files were found");
    files
        .into_iter()
        .map(|file| {
            let code = fs::read_to_string(&file).expect("the file is readable");
            (file, code)
        })
        .collect()
}

#[test]
fn no_screen_presents_the_native_dialog_layer() {
    for (file, code) in app_code() {
        for (number, line) in code.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }
            // `alert_dialog()` (the system's alert, for destructive questions) and `file_dialog()` (the
            // system's file picker) are allowed.
            let native = line
                .match_indices("dialog()")
                .any(|(at, _)| !["alert_", "file_", "pending_"].iter().any(|kind| line[..at].ends_with(kind)));
            assert!(!native, "{}:{} uses nsh_base::dialog(): use ui::modal", file.display(), number + 1);
        }
    }
}

#[test]
fn no_input_lets_the_system_correct_what_is_typed() {
    let mut inputs = 0;
    for (file, code) in app_code() {
        let lines: Vec<&str> = code.lines().map(str::trim).collect();
        for (number, _) in lines.iter().enumerate().filter(|(_, line)| **line == "input()") {
            inputs += 1;
            let mut chain = lines[number + 1..].iter().take_while(|line| line.starts_with('.'));
            assert!(
                chain.any(|call| *call == ".auto_correct(false)"),
                "{}:{} makes an input that Windows corrects: add .auto_correct(false)",
                file.display(),
                number + 1
            );
        }
    }
    assert!(inputs >= 3, "the inputs of ui::controls and ui::date_picker were found: {inputs}");
}
