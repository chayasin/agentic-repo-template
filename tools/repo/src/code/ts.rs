use super::{Code, Import, Symbol};
use regex::Regex;
use std::sync::LazyLock;

static EXPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^export\s+(?:async\s+)?(function|const|let|type|interface|class)\s+([A-Za-z_$][\w$]*)",
    )
    .expect("re")
});
static IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^import\s+(?:type\s+)?\{([^}]*)\}\s+from\s+"([^"]+)""#).expect("re")
});
static TYPE_PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^type\s+").expect("re"));
static AS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+as\s+").expect("re"));

fn names(list: &str) -> Vec<String> {
    list.split(',')
        .map(|name| {
            let bare = TYPE_PREFIX.replace(name.trim(), "");
            AS.split(&bare).next().unwrap_or("").to_string()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

pub fn read(text: &str) -> Code {
    let mut code = Code::default();
    for (index, raw) in text.split('\n').enumerate() {
        let line = index + 1;
        if let Some(found) = EXPORT.captures(raw) {
            code.symbols.push(Symbol {
                name: found[2].into(),
                kind: found[1].into(),
                line,
            });
        }
        if let Some(found) = IMPORT.captures(raw) {
            code.imports.push(Import {
                from: found[2].into(),
                names: names(&found[1]),
                line,
            });
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "import { connect } from \"@repo/store\";\nimport { readDoc, type Doc } from \"./markdown\";\nexport function buildIndex() {}\nexport const settings = {};\nexport type Row = { a: 1 };\nexport interface Store {}\nexport async function find() {}\nfunction hidden() {}";

    #[test]
    fn exported_functions_constants_types_and_interfaces_are_symbols_with_their_line() {
        let got: Vec<(String, String, usize)> = read(TEXT)
            .symbols
            .into_iter()
            .map(|s| (s.name, s.kind, s.line))
            .collect();
        let want = [
            ("buildIndex", "function", 3),
            ("settings", "const", 4),
            ("Row", "type", 5),
            ("Store", "interface", 6),
            ("find", "function", 7),
        ];
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert_eq!((g.0.as_str(), g.1.as_str(), g.2), w);
        }
    }

    #[test]
    fn imports_keep_where_they_come_from_and_the_names_they_bring() {
        assert_eq!(
            read(TEXT).imports,
            vec![
                Import {
                    from: "@repo/store".into(),
                    names: vec!["connect".into()],
                    line: 1
                },
                Import {
                    from: "./markdown".into(),
                    names: vec!["readDoc".into(), "Doc".into()],
                    line: 2
                },
            ]
        );
    }
}
