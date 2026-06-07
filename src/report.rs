use std::fmt::Write;

use crate::DiffStats;

pub fn render(left_name: &str, right_name: &str, stats: &DiffStats) -> String {
    let mut output = String::new();
    let _ = writeln!(&mut output, "{left_name} -> {right_name}");
    let _ = writeln!(&mut output, "  added:     {}", stats.added);
    let _ = writeln!(&mut output, "  removed:   {}", stats.removed);
    let _ = writeln!(&mut output, "  unchanged: {}", stats.unchanged);
    output
}
