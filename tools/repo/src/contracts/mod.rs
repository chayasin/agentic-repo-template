pub mod cases;
mod cross;
mod judge;
mod live;
mod load;
mod schema;

pub use judge::Judge;
use std::path::Path;

pub const TOOL: &str = "tools/repo/contracts";
const PLACES: [(&str, bool); 2] = [(TOOL, true), ("contracts", false)];

fn one(root: &Path, dir: &str, tool: bool, problems: &mut Vec<String>) -> Option<String> {
    if root.join(dir).join("fixtures").is_dir() {
        problems.push(format!(
            "{dir}/fixtures: the old layout; each schema now has <schema>.example.json and <schema>.cases.tsv beside it"
        ));
    }
    let files = load::Files::read(root, dir, problems);
    if files.schemas.is_empty() && files.examples.is_empty() && files.cases.is_empty() {
        return None;
    }
    let live = if tool {
        live::read(root, &files, problems)
    } else {
        Vec::new()
    };
    problems.extend(schema::check(&files, &live));
    problems.extend(cross::check(&files, tool));
    let count: usize = files
        .cases
        .iter()
        .filter_map(|c| cases::parse(&c.text).ok())
        .map(|c| c.len())
        .sum();
    let read: String = live.iter().map(|l| format!(", {}", l.doc.name)).collect();
    Some(format!(
        "{}: {} schemas, {} examples, {count} cases{read}",
        files.dir,
        files.schemas.len(),
        files.examples.len()
    ))
}

pub fn run(root: &Path) -> i32 {
    let mut problems = Vec::new();
    let said: Vec<String> = PLACES
        .iter()
        .filter(|(dir, _)| root.join(dir).is_dir())
        .filter_map(|(dir, tool)| one(root, dir, *tool, &mut problems))
        .collect();
    for problem in &problems {
        println!("contracts: {problem}");
    }
    if !problems.is_empty() {
        return 1;
    }
    if said.is_empty() {
        println!("contracts: no JSON contracts in {TOOL} or contracts, nothing to check");
    }
    for line in said {
        println!("contracts: {line}: ok");
    }
    0
}
