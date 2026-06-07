use std::fs;
use std::io;
use std::path::Path;

pub mod report;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

impl DiffStats {
    pub fn new(added: usize, removed: usize, unchanged: usize) -> Self {
        Self {
            added,
            removed,
            unchanged,
        }
    }
}

pub fn lcs_len(left: &[&str], right: &[&str]) -> usize {
    let (short, long) = if left.len() <= right.len() {
        (left, right)
    } else {
        (right, left)
    };

    let mut previous = vec![0usize; short.len() + 1];
    let mut current = vec![0usize; short.len() + 1];

    for line in long {
        for (index, candidate) in short.iter().enumerate() {
            current[index + 1] = if candidate == line {
                previous[index] + 1
            } else {
                previous[index + 1].max(current[index])
            };
        }
        std::mem::swap(&mut previous, &mut current);
        current.fill(0);
    }

    previous[short.len()]
}

pub fn compare_text(left: &str, right: &str) -> DiffStats {
    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();
    let shared = lcs_len(&left_lines, &right_lines);

    DiffStats::new(
        right_lines.len() - shared,
        left_lines.len() - shared,
        shared,
    )
}

pub fn compare_files(left: &Path, right: &Path) -> io::Result<DiffStats> {
    let left_text = fs::read_to_string(left)?;
    let right_text = fs::read_to_string(right)?;
    Ok(compare_text(&left_text, &right_text))
}
