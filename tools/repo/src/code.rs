mod resolve;
mod rust;
mod ts;

pub use resolve::resolve_import;

#[derive(Debug, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub kind: String,
    pub line: usize,
}

#[derive(Debug, PartialEq)]
pub struct Import {
    pub from: String,
    pub names: Vec<String>,
    pub line: usize,
}

#[derive(Default)]
pub struct Code {
    pub symbols: Vec<Symbol>,
    pub imports: Vec<Import>,
}

pub fn read_code(path: &str, text: &str) -> Code {
    if path.ends_with(".rs") {
        rust::read(text)
    } else {
        ts::read(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_picks_the_reader() {
        assert_eq!(read_code("a.rs", "pub fn go() {}").symbols.len(), 1);
        assert_eq!(read_code("a.ts", "export const go = 1;").symbols.len(), 1);
        assert!(read_code("a.ts", "pub fn go() {}").symbols.is_empty());
    }
}
