//! The injected popup methods template: two raw text parts concatenated
//! at compile time via `include!` + `concat!`, byte-identical to the single
//! original literal.

/// Popup methods injected before `_clickManager`. Keep the marker comment in
/// sync with [`MARKER`]; a unit test enforces that.
pub(crate) const METHODS_TEMPLATE: &str = concat!(
    include!("template/part1.txt"),
    include!("template/part2.txt")
);
