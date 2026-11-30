use super::{Code, Import, Symbol};
use regex::Regex;
use std::sync::LazyLock;

static PUB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*pub(?:\([a-z]+\))?\s+(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(fn|struct|enum|trait|const|static|type|mod)\s+([A-Za-z_]\w*)",
    )
    .expect("re")
});
static USE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*use\s+crate::([^;]*);").expect("re"));
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w+$").expect("re"));

fn plain(item: &str) -> Option<String> {
    let name = item.split(" as ").next().unwrap_or("").trim();
    (NAME.is_match(name) && name != "self").then(|| name.to_string())
}

fn split_use(body: &str) -> (String, Vec<String>) {
    if let (Some(open), Some(close)) = (body.find('{'), body.rfind('}')) {
        let names = body[open + 1..close].split(',').filter_map(plain).collect();
        (body[..open].trim_end_matches("::").to_string(), names)
    } else {
        let (prefix, last) = body.rsplit_once("::").unwrap_or(("", body));
        (prefix.to_string(), plain(last).into_iter().collect())
    }
}

fn imports(text: &str) -> Vec<Import> {
    USE.captures_iter(text)
        .filter_map(|found| {
            let whole = found.get(0)?;
            let body = found[1].split_whitespace().collect::<Vec<_>>().join(" ");
            let (prefix, names) = split_use(&body);
            let from = if prefix.is_empty() {
                "crate".to_string()
            } else {
                format!("crate::{prefix}")
            };
            let line = text[..whole.start()].matches('\n').count() + 1;
            (!names.is_empty()).then_some(Import { from, names, line })
        })
        .collect()
}

pub fn read(text: &str) -> Code {
    let symbols = text
        .split('\n')
        .enumerate()
        .filter_map(|(index, raw)| {
            let found = PUB.captures(raw)?;
            Some(Symbol {
                name: found[2].into(),
                kind: found[1].into(),
                line: index + 1,
            })
        })
        .collect();
    Code {
        symbols,
        imports: imports(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "use crate::read::{Parsed, Source as S, parse};\nuse crate::store::remove_file;\nuse std::path::Path;\nuse crate::walk::{\n    Entry,\n    Tree,\n};\npub struct Built {}\npub fn open() {}\npub const fn fixed() {}\nfn hidden() {}\n    pub(crate) fn inner() {}\npub use crate::x::Y;\n";

    #[test]
    fn pub_items_are_symbols_with_their_kind_and_line() {
        let got: Vec<(String, String, usize)> = read(TEXT)
            .symbols
            .into_iter()
            .map(|s| (s.name, s.kind, s.line))
            .collect();
        assert_eq!(
            got,
            vec![
                ("Built".to_string(), "struct".to_string(), 8),
                ("open".to_string(), "fn".to_string(), 9),
                ("fixed".to_string(), "fn".to_string(), 10),
                ("inner".to_string(), "fn".to_string(), 12),
            ]
        );
    }

    #[test]
    fn use_crate_items_are_imports_with_the_module_and_the_names() {
        let got: Vec<(String, Vec<String>, usize)> = read(TEXT)
            .imports
            .into_iter()
            .map(|i| (i.from, i.names, i.line))
            .collect();
        assert_eq!(
            got[0],
            (
                "crate::read".into(),
                vec!["Parsed".into(), "Source".into(), "parse".into()],
                1
            )
        );
        assert_eq!(
            got[1],
            ("crate::store".into(), vec!["remove_file".into()], 2)
        );
        assert_eq!(
            got[2],
            ("crate::walk".into(), vec!["Entry".into(), "Tree".into()], 4)
        );
        assert_eq!(got.len(), 3);
    }
}
