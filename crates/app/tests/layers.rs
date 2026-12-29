//! The layers of AGENTS.md, and colours that only the theme may name.

use std::{collections::BTreeMap, path::Path, process::Command};

/// What each crate may use of ours.
fn allowed(package: &str) -> &'static [&'static str] {
    match package {
        "app" => &["audio", "dsp", "ui", "updater", "win"],
        "ui" => &["audio", "dsp", "updater", "win"],
        "audio" => &["dsp", "win"],
        _ => &[],
    }
}

#[test]
fn crates_only_use_the_layers_below() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version=1", "--no-deps", "--offline"])
        .output()
        .unwrap();
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let packages: BTreeMap<&str, &Vec<serde_json::Value>> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| {
            (
                package["name"].as_str().unwrap(),
                package["dependencies"].as_array().unwrap(),
            )
        })
        .collect();
    assert!(packages.contains_key("app"));
    for (package, dependencies) in &packages {
        for dependency in *dependencies {
            let name = dependency["name"].as_str().unwrap();
            let is_ours = packages.contains_key(name);
            assert!(
                !is_ours || allowed(package).contains(&name),
                "{package} must not use {name}"
            );
            // Its other parts come through `gpui-kit`.
            let draws = ["app", "ui"].contains(package);
            assert!(draws || !name.starts_with("gpui"), "{package} must not use GPUI");
        }
    }
}

#[test]
fn views_take_their_colours_from_the_theme() {
    fn visit(folder: &Path) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().unwrap() != "examples" {
                    visit(&path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && path.file_name().unwrap() != "theme.rs"
            {
                let text = std::fs::read_to_string(&path).unwrap();
                for line in text.lines() {
                    let names_one = ["rgb(0x", "rgba(0x", "hsla(0"].iter().any(|call| line.contains(call));
                    assert!(!names_one, "{}: {line}", path.display());
                }
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"));
    visit(&crates.join("../ui"));
    visit(&crates.join("src"));
}
