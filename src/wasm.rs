use wasm_bindgen::prelude::*;

use crate::{Algorithm, SortOptions, sort_lines};

/// Sorts lines with selectable algorithm, numeric/case/reverse/unique options, and key field.
#[wasm_bindgen]
pub fn run_sort(
    input: &str,
    algo: &str,
    numeric: bool,
    reverse: bool,
    unique: bool,
    ignore_case: bool,
    key_field: usize,
    delimiter: &str,
) -> String {
    let algorithm = match algo {
        "merge" => Algorithm::Merge,
        "quick" => Algorithm::Quick,
        "heap" => Algorithm::Heap,
        "random" => Algorithm::Random,
        _ => Algorithm::Standard,
    };
    let opts = SortOptions {
        unique,
        reverse,
        numeric,
        ignore_case,
        key_field: if key_field > 0 { Some(key_field) } else { None },
        delimiter: delimiter.chars().next(),
        algorithm,
    };
    let mut lines: Vec<String> = input.lines().map(String::from).collect();
    sort_lines(&mut lines, opts);
    if lines.is_empty() {
        String::new()
    } else {
        let mut out = lines.join("\n");
        out.push('\n');
        out
    }
}
