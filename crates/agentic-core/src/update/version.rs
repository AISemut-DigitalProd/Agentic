use std::cmp::Ordering;

const VERSION_PREFIX: char = 'v';
const PRE_RELEASE_SEPARATOR: char = '-';
const BUILD_SEPARATOR: char = '+';
const PART_SEPARATOR: char = '.';
const PART_COUNT: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    parts: [u64; PART_COUNT],
    pre_release: Option<String>,
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.parts
            .cmp(&other.parts)
            .then_with(|| match (&self.pre_release, &other.pre_release) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn parse_version(text: &str) -> Result<Version, String> {
    let invalid = || format!("Invalid version '{text}'");
    let trimmed = text.trim().trim_start_matches(VERSION_PREFIX);
    let without_build = trimmed.split(BUILD_SEPARATOR).next().unwrap_or_default();
    let (core, pre_release) = match without_build.split_once(PRE_RELEASE_SEPARATOR) {
        Some((core, pre)) => (core, Some(pre.to_string())),
        None => (without_build, None),
    };
    let numbers: Vec<u64> = core
        .split(PART_SEPARATOR)
        .map(|part| part.parse::<u64>().map_err(|_| invalid()))
        .collect::<Result<_, _>>()?;
    let parts: [u64; PART_COUNT] = numbers.try_into().map_err(|_| invalid())?;
    Ok(Version { parts, pre_release })
}
