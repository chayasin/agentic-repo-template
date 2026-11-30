use regex::Regex;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub rc: Option<u32>,
}

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let c = Regex::new(r"^v?([0-9]+)\.([0-9]+)\.([0-9]+)(?:-rc\.([0-9]+))?$")
            .expect("pattern")
            .captures(text)?;
        let number = |i: usize| c.get(i).and_then(|m| m.as_str().parse().ok());
        Some(Version {
            major: number(1)?,
            minor: number(2)?,
            patch: number(3)?,
            rc: number(4),
        })
    }

    pub fn tag(&self) -> String {
        let rc = self.rc.map_or(String::new(), |n| format!("-rc.{n}"));
        format!("v{}.{}.{}{rc}", self.major, self.minor, self.patch)
    }

    pub fn line(&self) -> String {
        format!("{}.{}", self.major, self.minor)
    }

    fn key(&self) -> (u32, u32, u32, (u8, u32)) {
        let rc = self.rc.map_or((1, 0), |n| (0, n));
        (self.major, self.minor, self.patch, rc)
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_read_with_or_without_the_v_and_a_candidate_comes_before_its_release() {
        let mut order: Vec<Version> = ["1.10.0", "1.2.1", "1.2.0", "v1.2.0-rc.2", "1.2.0-rc.1"]
            .iter()
            .map(|t| Version::parse(t).expect("version"))
            .collect();
        order.sort();
        let tags: Vec<String> = order.iter().map(Version::tag).collect();
        assert_eq!(
            tags,
            ["v1.2.0-rc.1", "v1.2.0-rc.2", "v1.2.0", "v1.2.1", "v1.10.0"]
        );
        assert!(Version::parse("1.2").is_none());
        assert!(Version::parse("1.2.0-beta").is_none());
    }
}
