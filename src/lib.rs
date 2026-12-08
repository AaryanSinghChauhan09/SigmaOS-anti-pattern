#![forbid(unsafe_code)]
//! SigmaOS-anti-pattern: Anti-pattern detection model.
//!
//! Real implementation: patterns, detections, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub id: String,
    pub pattern_id: String,
    pub location: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AntiPatternError {
    EmptyPatternName,
    DuplicatePattern(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AntiPatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPatternName => write!(f, "pattern name must not be empty"),
            Self::DuplicatePattern(id) => write!(f, "duplicate pattern {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AntiPatternError {}

pub struct AntiPattern {
    pub name: String,
    patterns: BTreeMap<String, Pattern>,
    detections: BTreeMap<String, Detection>,
}

impl AntiPattern {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            patterns: BTreeMap::new(),
            detections: BTreeMap::new(),
        }
    }

    pub fn add_pattern(&mut self, p: Pattern) -> Result<(), AntiPatternError> {
        if p.name.trim().is_empty() {
            return Err(AntiPatternError::EmptyPatternName);
        }
        let id = p.id.clone();
        if self.patterns.contains_key(&id) {
            return Err(AntiPatternError::DuplicatePattern(id.clone()));
        }
        self.patterns.insert(id, p);
        Ok(())
    }

    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }

    pub fn get_pattern(&self, id: &str) -> Option<&Pattern> {
        self.patterns.get(id)
    }

    pub fn add_detection(&mut self, d: Detection) {
        self.detections.insert(d.id.clone(), d);
    }

    pub fn get_detection(&self, id: &str) -> Option<&Detection> {
        self.detections.get(id)
    }
    /// Iterate all pattern entries in id-sorted order.
    pub fn pattern_items(&self) -> impl Iterator<Item = &Pattern> {
        self.patterns.values()
    }
    /// Iterate all detection entries in id-sorted order.
    pub fn detection_items(&self) -> impl Iterator<Item = &Detection> {
        self.detections.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.patterns.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.description)].join("\t")
            ));
        }
        for e in self.detections.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.pattern_id), flat(&e.location)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AntiPatternError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AntiPatternError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AntiPatternError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_pattern(Pattern {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        description: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_detection(Detection {
                        id: v[0].to_string(),
                        pattern_id: v[1].to_string(),
                        location: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AntiPattern::new("AntiPattern");
        assert_eq!(a.name, "AntiPattern");
        assert_eq!(a.pattern_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AntiPattern::new("AntiPattern");
        let pattern = Pattern {
            id: "p1".into(),
            name: "GodObject".into(),
            description: "Single class doing everything".into(),
        };
        a.add_pattern(pattern).unwrap();
        assert_eq!(a.pattern_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AntiPattern::new("AntiPattern");
        let pattern = Pattern {
            id: "x".into(),
            name: "".into(),
            description: "x".into(),
        };
        assert!(a.add_pattern(pattern).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AntiPattern::new("AntiPattern");
        let pattern = Pattern {
            id: "x".into(),
            name: "X".into(),
            description: "x".into(),
        };
        a.add_pattern(pattern).unwrap();
        let pattern2 = Pattern {
            id: "x".into(),
            name: "X".into(),
            description: "x".into(),
        };
        assert!(a.add_pattern(pattern2).is_err());
    }
}
