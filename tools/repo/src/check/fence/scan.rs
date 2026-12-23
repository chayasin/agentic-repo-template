use regex::Regex;
use std::sync::LazyLock;

const SCRIPT: [&str; 10] = [
    ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".vue", ".svelte",
];

static SCRIPT_SPEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:\bfrom|\bimport|\brequire|\bimport\s*\()\s*\(?\s*["'`]([^"'`\n]+)["'`]"#)
        .expect("re")
});

static RUST_SPEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r##"(?:#\[\s*path\s*=|\binclude(?:_str|_bytes)?!\s*\()\s*(?:"([^"\n]+)"|r"([^"\n]+)"|r#+"([^"\n]+)"#+)"##,
    )
    .expect("re")
});

static PACKAGE_SPEC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""(?:file|link|portal):([^"\n]+)""#).expect("re"));

pub fn pattern(path: &str) -> Option<&'static Regex> {
    if SCRIPT.iter().any(|e| path.ends_with(e)) {
        Some(&SCRIPT_SPEC)
    } else if path.ends_with(".rs") {
        Some(&RUST_SPEC)
    } else if path == "package.json" || path.ends_with("/package.json") {
        Some(&PACKAGE_SPEC)
    } else {
        None
    }
}

fn target(path: &str, spec: &str, place: &str) -> Option<String> {
    let relative = spec.starts_with("./") || spec.starts_with("../") || spec == "." || spec == "..";
    let into = |t: &str| t == place || t.starts_with(&format!("{place}/"));
    if relative || path.ends_with("package.json") || path.ends_with(".rs") {
        let resolved = crate::build::resolve(path, spec);
        return into(&resolved).then_some(resolved);
    }
    let bare = spec.trim_start_matches('/');
    into(bare).then(|| bare.to_owned())
}

fn anchored(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|c| !(c.is_alphanumeric() || "_$'\"`".contains(c)))
}

pub fn specs(path: &str, text: &str, place: &str) -> Vec<(i64, String)> {
    let Some(re) = pattern(path) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(c) = re.captures_at(text, at) {
        let whole = c.get(0).map_or(at, |m| m.start());
        let Some(m) = c.iter().skip(1).flatten().next() else {
            break;
        };
        if anchored(text, whole) {
            if let Some(to) = target(path, m.as_str(), place) {
                let line = text[..m.start()].matches('\n').count() + 1;
                found.push((i64::try_from(line).unwrap_or(1), to));
            }
            at = m.start();
        } else {
            at = whole + text[whole..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(path: &str, text: &str) -> Vec<String> {
        specs(path, text, "poc")
            .into_iter()
            .map(|(l, t)| format!("{l}:{t}"))
            .collect()
    }

    #[test]
    fn every_script_import_form_into_poc_is_found() {
        let text = "import { a } from '../poc/p/a';\nimport * as m from \"../poc/p/m\";\nimport d from \"../poc/p/d\";\nexport { x } from \"../poc/p/x\";\nimport {\n  y,\n} from \"../poc/p/y\";\nimport \"../poc/p/side\";\nconst r = require(\"../poc/p/r\");\nconst i = await import(\"../poc/p/i\");\nimport ok from \"./fine\";\nimport bare from \"poc/p/bare\";\n";
        assert_eq!(
            found("src/main.ts", text),
            vec![
                "1:poc/p/a",
                "2:poc/p/m",
                "3:poc/p/d",
                "4:poc/p/x",
                "7:poc/p/y",
                "8:poc/p/side",
                "9:poc/p/r",
                "10:poc/p/i",
                "12:poc/p/bare"
            ]
        );
        assert_eq!(found("src/a.cjs", "require('../poc/q')"), vec!["1:poc/q"]);
        assert!(found("src/a.md", "import a from '../poc/q'").is_empty());
    }

    #[test]
    fn a_rust_path_attribute_an_include_and_a_package_file_dependency_are_found() {
        let rust = "#[path = \"../../poc/p/m.rs\"]\nmod m;\nconst T: &str = include_str!(\"../../poc/p/t.txt\");\nconst S: &str = \"poc/not-an-import\";\n";
        assert_eq!(
            found("tools/a/x.rs", rust),
            vec!["1:poc/p/m.rs", "3:poc/p/t.txt"]
        );
        let package = "{ \"dependencies\": { \"m\": \"file:../poc/p\", \"n\": \"^1.0.0\" } }";
        assert_eq!(found("web/package.json", package), vec!["1:poc/p"]);
    }

    #[test]
    fn a_quoted_keyword_hides_no_import_on_its_line() {
        for text in [
            "const m = 'from'; import x from '../poc/y';",
            "const m = \"import\"; import x from \"../poc/y\";",
            "const m = `require`; const r = require('../poc/y');",
            "const s = \"a from\"; import x from '../poc/y';",
            "const fromage = 1; import x from '../poc/y';",
        ] {
            assert_eq!(found("src/a.js", text), vec!["1:poc/y"], "{text}");
        }
    }

    #[test]
    fn rust_raw_strings_count_and_every_rust_path_is_file_relative() {
        let raw = "#[path = r\"../../poc/p/m.rs\"]\nmod m;\nconst T: &str = include_str!(r#\"../../poc/p/t\"#);\n";
        assert_eq!(
            found("tools/a/x.rs", raw),
            vec!["1:poc/p/m.rs", "3:poc/p/t"]
        );
        let hop = "const T: &str = include_str!(\"sub/../../../poc/x\");\n";
        assert_eq!(found("tools/a/x.rs", hop), vec!["1:poc/x"]);
        let near = "const T: &str = include_str!(\"poc/x\");\n";
        assert!(found("tools/a/x.rs", near).is_empty());
        assert_eq!(found("x.rs", near), vec!["1:poc/x"]);
    }
}
