//! Comparison of free-form version strings.

use std::cmp::Ordering;

use semver::Version;

/// Compares two versions of the same scheme.
///
/// The schemes are ISO dates such as `2025-10-31`, SemVer, and any number of
/// dot-separated integers such as `2025.10`, where missing trailing components
/// count as zero. Returns `None` if the versions have no common scheme.
pub fn compare(left: &str, right: &str) -> Option<Ordering> {
    if let (Some(left), Some(right)) = (parse_iso_date(left), parse_iso_date(right)) {
        return Some(left.cmp(&right));
    }
    if let (Ok(left), Ok(right)) = (Version::parse(left), Version::parse(right)) {
        return Some(left.cmp(&right));
    }
    let mut left = parse_components(left)?;
    let mut right = parse_components(right)?;
    let len = left.len().max(right.len());
    left.resize(len, 0);
    right.resize(len, 0);
    Some(left.cmp(&right))
}

/// Parses a version of the form `YYYY-MM-DD`.
fn parse_iso_date(version: &str) -> Option<[u32; 3]> {
    let parts = version
        .trim()
        .split('-')
        .map(|part| part.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let [year, month @ 1..=12, day @ 1..=31] = parts[..] else {
        return None;
    };
    Some([year, month, day])
}

/// Parses a version consisting of dot-separated integers.
fn parse_components(version: &str) -> Option<Vec<u64>> {
    version
        .trim()
        .split('.')
        .map(|component| component.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Versions of the same scheme are ordered, and others are incomparable.
    #[test]
    fn compares_versions() {
        for (left, right, ordering) in [
            ("1.4.0", "2.0.0", Some(Ordering::Less)),
            ("2.0.0-beta.1", "2.0.0", Some(Ordering::Less)),
            ("2025-10-31", "2025-09-30", Some(Ordering::Greater)),
            ("2025.10", "2025.9.1", Some(Ordering::Greater)),
            ("2025.10", "2025.10.0", Some(Ordering::Equal)),
            ("2025-10-31", "2.0.0", None),
            ("2025-13-01", "2025-10-31", None),
            ("next", "1.0.0", None),
            ("", "1", None),
        ] {
            assert_eq!(compare(left, right), ordering, "{left} vs {right}");
            let reversed = ordering.map(Ordering::reverse);
            assert_eq!(compare(right, left), reversed, "{right} vs {left}");
        }
    }
}
