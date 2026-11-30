use crate::build::resolve;
use std::collections::HashSet;

fn typescript(present: &HashSet<&str>, from: &str, spec: &str) -> String {
    if !spec.starts_with('.') {
        return spec.into();
    }
    let base = resolve(from, spec);
    [
        format!("{base}.ts"),
        format!("{base}.tsx"),
        format!("{base}/index.ts"),
    ]
    .into_iter()
    .find(|candidate| present.contains(candidate.as_str()))
    .unwrap_or(base)
}

fn rust(present: &HashSet<&str>, from: &str, spec: &str) -> String {
    let root = from.find("src/").map_or("src", |at| &from[..at + 3]);
    let segments: Vec<&str> = spec.split("::").skip(1).collect();
    for count in (1..=segments.len()).rev() {
        let base = format!("{root}/{}", segments[..count].join("/"));
        for candidate in [format!("{base}.rs"), format!("{base}/mod.rs")] {
            if present.contains(candidate.as_str()) {
                return candidate;
            }
        }
    }
    spec.into()
}

pub fn resolve_import(present: &HashSet<&str>, from: &str, spec: &str) -> String {
    if from.ends_with(".rs") {
        rust(present, from, spec)
    } else {
        typescript(present, from, spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_typescript_import_finds_its_file_and_a_package_stays_a_name() {
        let present: HashSet<&str> = ["src/zip.ts", "src/ui/index.ts"].into();
        assert_eq!(
            resolve_import(&present, "src/main.ts", "./zip"),
            "src/zip.ts"
        );
        assert_eq!(
            resolve_import(&present, "src/main.ts", "./ui"),
            "src/ui/index.ts"
        );
        assert_eq!(
            resolve_import(&present, "src/main.ts", "@repo/store"),
            "@repo/store"
        );
        assert_eq!(
            resolve_import(&present, "src/main.ts", "./gone"),
            "src/gone"
        );
    }

    #[test]
    fn a_crate_import_finds_the_deepest_module_file() {
        let present: HashSet<&str> = [
            "tools/repo/src/read.rs",
            "tools/repo/src/check/mod.rs",
            "tools/repo/src/check/links.rs",
        ]
        .into();
        let from = "tools/repo/src/main.rs";
        assert_eq!(
            resolve_import(&present, from, "crate::read"),
            "tools/repo/src/read.rs"
        );
        assert_eq!(
            resolve_import(&present, from, "crate::check"),
            "tools/repo/src/check/mod.rs"
        );
        assert_eq!(
            resolve_import(&present, from, "crate::check::links"),
            "tools/repo/src/check/links.rs"
        );
        assert_eq!(
            resolve_import(&present, from, "crate::check::Repo"),
            "tools/repo/src/check/mod.rs"
        );
        assert_eq!(
            resolve_import(&present, from, "crate::nothing"),
            "crate::nothing"
        );
    }
}
