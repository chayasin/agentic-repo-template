use crate::lists::tasks::{Task, by_number};
use std::collections::HashMap;

const DEEPEST: usize = 8;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Counts {
    pub done: usize,
    pub total: usize,
    pub steps_done: i64,
    pub steps: i64,
}

impl Counts {
    fn add(&mut self, other: Counts) {
        self.done += other.done;
        self.total += other.total;
        self.steps_done += other.steps_done;
        self.steps += other.steps;
    }

    pub fn open(&self) -> usize {
        self.total - self.done
    }
}

pub struct Forest<'a> {
    all: &'a [Task],
    kids: HashMap<&'a str, Vec<&'a Task>>,
}

impl<'a> Forest<'a> {
    pub fn new(all: &'a [Task]) -> Self {
        let mut kids: HashMap<&str, Vec<&Task>> = HashMap::new();
        for t in all
            .iter()
            .filter(|t| !t.parent.is_empty() && t.parent != t.id)
        {
            kids.entry(t.parent.as_str()).or_default().push(t);
        }
        for list in kids.values_mut() {
            list.sort_by(|a, b| by_number(a, b));
        }
        Self { all, kids }
    }

    pub fn all(&self) -> &'a [Task] {
        self.all
    }

    pub fn kids(&self, id: &str) -> &[&'a Task] {
        self.kids.get(id).map_or(&[], Vec::as_slice)
    }

    pub fn is_goal(&self, t: &Task) -> bool {
        !self.kids(&t.id).is_empty()
    }

    pub fn roots(&self, milestone: &str) -> Vec<&'a Task> {
        let known = |id: &str| self.all.iter().any(|t| t.id == id);
        let mut found: Vec<&Task> = self
            .all
            .iter()
            .filter(|t| t.milestone == milestone)
            .filter(|t| t.parent.is_empty() || t.parent == t.id || !known(&t.parent))
            .collect();
        found.sort_by(|a, b| by_number(a, b));
        found
    }

    pub fn counts(&self, t: &Task) -> Counts {
        self.counted(t, 0)
    }

    fn counted(&self, t: &Task, depth: usize) -> Counts {
        let mut sum = Counts {
            steps_done: t.steps_done,
            steps: t.steps,
            ..Counts::default()
        };
        let kids = if depth < DEEPEST {
            self.kids(&t.id)
        } else {
            &[]
        };
        if kids.is_empty() && t.state != "dropped" {
            sum.total = 1;
            sum.done = usize::from(t.state == "done");
        }
        for kid in kids {
            sum.add(self.counted(kid, depth + 1));
        }
        sum
    }

    pub fn walk(&self, t: &'a Task) -> Vec<(usize, &'a Task)> {
        let mut found = Vec::new();
        self.descend(t, 0, &mut found);
        found
    }

    fn descend(&self, t: &'a Task, depth: usize, found: &mut Vec<(usize, &'a Task)>) {
        found.push((depth, t));
        if depth < DEEPEST {
            for kid in self.kids(&t.id) {
                self.descend(kid, depth + 1, found);
            }
        }
    }

    pub fn leaves<'s>(&'s self, scope: &[&'a Task]) -> Vec<&'a Task> {
        let mut found = Vec::new();
        for root in scope {
            for (_, t) in self.walk(root) {
                if !self.is_goal(t) {
                    found.push(t);
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests;
