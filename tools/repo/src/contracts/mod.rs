mod cross;
mod load;
mod schema;

use std::path::Path;

pub fn run(root: &Path) -> i32 {
    let present = |dir: &str| root.join(dir).is_dir();
    if !present("contracts/schemas") && !present("contracts/fixtures") {
        println!("contracts: no contracts/schemas or contracts/fixtures, nothing to check");
        return 0;
    }
    let mut problems = Vec::new();
    let files = load::Files::read(root, &mut problems);
    problems.extend(schema::check(&files));
    problems.extend(cross::check(&files));
    for problem in &problems {
        println!("contracts: {problem}");
    }
    if problems.is_empty() {
        println!(
            "contracts: {} schemas, {} fixtures: ok",
            files.schemas.len(),
            files.fixtures.len()
        );
        0
    } else {
        1
    }
}
