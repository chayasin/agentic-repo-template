use crate::support::repo;
use std::fs;

#[test]
fn a_folder_left_at_the_old_lock_name_changes_nothing() {
    let r = repo();
    let stray = r.root.join(".git/repo-records.lock");
    fs::create_dir_all(stray.join("pid")).expect("stray");
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    assert!(stray.is_dir());
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn two_starts_of_the_same_task_at_once_claim_it_once() {
    for _ in 0..5 {
        let r = repo();
        let outcomes: Vec<Result<String, String>> = std::thread::scope(|scope| {
            let runs: Vec<_> = (0..2)
                .map(|_| scope.spawn(|| r.repo(&r.root, &["start", "D-1"])))
                .collect();
            runs.into_iter().map(|h| h.join().expect("join")).collect()
        });
        let won = outcomes.iter().filter(|o| o.is_ok()).count();
        assert_eq!(won, 1, "{outcomes:?}");
        for lost in outcomes.iter().filter_map(|o| o.as_ref().err()) {
            let known = ["is claimed", "uncommitted", "exists already"]
                .iter()
                .any(|m| lost.contains(m));
            assert!(known, "{lost}");
        }
        let claims = r
            .subjects("main")
            .iter()
            .filter(|s| *s == "records: D-1 claimed")
            .count();
        assert_eq!(claims, 1);
    }
}
