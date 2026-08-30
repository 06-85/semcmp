use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
    pub build: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    input: String,
    reason: &'static str,
}

impl ParseError {
    fn new(input: &str, reason: &'static str) -> Self {
        ParseError {
            input: input.to_string(),
            reason,
        }
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn reason(&self) -> &str {
        self.reason
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot parse {:?}: {}", self.input, self.reason)
    }
}

impl std::error::Error for ParseError {}

impl Version {
    pub fn parse(input: &str) -> Result<Version, ParseError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(ParseError::new(input, "empty input"));
        }
        let (rest, build) = match trimmed.split_once('+') {
            Some((left, right)) => {
                if right.is_empty() || right.split('.').any(|part| part.is_empty()) {
                    return Err(ParseError::new(input, "empty build identifier"));
                }
                (left, Some(right.to_string()))
            }
            None => (trimmed, None),
        };
        let (core, pre) = match rest.split_once('-') {
            Some((left, right)) => (left, parse_prerelease(input, right)?),
            None => (rest, Vec::new()),
        };
        let mut fields = core.split('.');
        let major = parse_number(input, fields.next())?;
        let minor = parse_number(input, fields.next())?;
        let patch = parse_number(input, fields.next())?;
        if fields.next().is_some() {
            return Err(ParseError::new(input, "too many numeric fields"));
        }
        Ok(Version {
            major,
            minor,
            patch,
            pre,
            build,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

fn parse_prerelease(input: &str, raw: &str) -> Result<Vec<String>, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::new(input, "empty prerelease"));
    }
    let mut parts = Vec::new();
    for part in raw.split('.') {
        if part.is_empty() {
            return Err(ParseError::new(input, "empty prerelease identifier"));
        }
        let numeric = part.chars().all(|c| c.is_ascii_digit());
        if numeric && part.len() > 1 && part.starts_with('0') {
            return Err(ParseError::new(input, "leading zero in numeric identifier"));
        }
        if !part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(ParseError::new(input, "invalid identifier character"));
        }
        parts.push(part.to_string());
    }
    Ok(parts)
}

fn parse_number(input: &str, raw: Option<&str>) -> Result<u64, ParseError> {
    let text = raw.ok_or_else(|| ParseError::new(input, "missing numeric field"))?;
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::new(input, "numeric field must be digits"));
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(ParseError::new(input, "leading zero in numeric field"));
    }
    text.parse::<u64>()
        .map_err(|_| ParseError::new(input, "numeric field out of range"))
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        if let Some(build) = &self.build {
            write!(f, "+{build}")?;
        }
        Ok(())
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_prerelease(&self.pre, &other.pre))
    }
}

fn compare_prerelease(left: &[String], right: &[String]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    for (a, b) in left.iter().zip(right.iter()) {
        let ordering = compare_identifier(a, b);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

fn compare_identifier(left: &str, right: &str) -> Ordering {
    match (left.parse::<u64>().ok(), right.parse::<u64>().ok()) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

#[derive(Debug, Default)]
pub struct VersionIndex {
    slots: HashMap<String, Version>,
}

impl VersionIndex {
    pub fn new() -> Self {
        VersionIndex {
            slots: HashMap::new(),
        }
    }

    pub fn insert(&mut self, text: &str) -> Result<&Version, ParseError> {
        let key = text.trim().to_string();
        if !self.slots.contains_key(&key) {
            let parsed = Version::parse(text)?;
            self.slots.insert(key.clone(), parsed);
        }
        Ok(self.slots.get(&key).expect("entry exists after insert"))
    }

    pub fn get(&self, text: &str) -> Option<&Version> {
        self.slots.get(text.trim())
    }

    pub fn greater(&self, left: &str, right: &str) -> Option<Ordering> {
        let a = self.get(left)?;
        let b = self.get(right)?;
        Some(a.cmp(b))
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}
