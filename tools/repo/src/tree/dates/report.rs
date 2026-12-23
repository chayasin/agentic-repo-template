use super::plan::Move;
use std::collections::BTreeMap;

fn number(id: &str) -> Option<u64> {
    id.rsplit_once('-').and_then(|(_, n)| n.parse().ok())
}

pub fn print(moves: &[Move]) {
    for m in moves {
        println!("{} -> {}  ({} -> {})", m.from, m.to, m.old, m.new);
    }
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for m in moves.iter().filter(|m| m.task) {
        *kinds.entry(m.kind.as_str()).or_default() += 1;
    }
    if !kinds.is_empty() {
        let shown: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
        println!(
            "kinds chosen: {}; change one with --map <file> (`D-12 docs`)",
            shown.join(", ")
        );
    }
    for m in moves.iter().filter(|m| number(&m.old) != number(&m.new)) {
        println!(
            "renumbered: {} -> {} (the old ID is in alias)",
            m.old, m.new
        );
    }
}
