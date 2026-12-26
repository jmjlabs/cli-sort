use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    #[default]
    Standard,
    Merge,
    Quick,
    Heap,
    Random,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SortOptions {
    pub unique: bool,
    pub reverse: bool,
    pub numeric: bool,
    pub ignore_case: bool,
    pub key_field: Option<usize>,
    pub delimiter: Option<char>,
    pub algorithm: Algorithm,
}

pub fn sort_lines(lines: &mut Vec<String>, opts: SortOptions) {
    if opts.algorithm == Algorithm::Random {
        lines.sort_by_cached_key(|s| {
            let mut h = DefaultHasher::new();
            s.hash(&mut h);
            h.finish()
        });
    } else {
        let cmp = |a: &String, b: &String| compare_lines(a, b, opts);
        match opts.algorithm {
            Algorithm::Standard => lines.sort_by(cmp),
            Algorithm::Merge => merge_sort(lines, &cmp),
            Algorithm::Quick => quick_sort(lines, &cmp),
            Algorithm::Heap => heap_sort(lines, &cmp),
            Algorithm::Random => unreachable!(),
        }
    }

    if opts.unique {
        lines.dedup_by(|a, b| compare_lines(a, b, opts) == Ordering::Equal);
    }
}

fn extract_key(line: &str, opts: SortOptions) -> &str {
    match opts.key_field {
        None => line,
        Some(field) => {
            let idx = field.saturating_sub(1);
            match opts.delimiter {
                Some(d) => line.split(d).nth(idx).unwrap_or(""),
                None => line.split_whitespace().nth(idx).unwrap_or(""),
            }
        }
    }
}

fn parse_leading_number(s: &str) -> f64 {
    let trimmed = s.trim_start();
    let end = trimmed
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(trimmed.len());
    trimmed[..end].parse::<f64>().unwrap_or(0.0)
}

pub fn compare_lines(a: &str, b: &str, opts: SortOptions) -> Ordering {
    let ka = extract_key(a, opts);
    let kb = extract_key(b, opts);

    let ord = if opts.numeric {
        let na = parse_leading_number(ka);
        let nb = parse_leading_number(kb);
        na.total_cmp(&nb).then_with(|| ka.cmp(kb))
    } else if opts.ignore_case {
        ka.to_lowercase().cmp(&kb.to_lowercase())
    } else {
        ka.cmp(kb)
    };

    if opts.reverse { ord.reverse() } else { ord }
}

fn merge_sort<T: Clone, F: Fn(&T, &T) -> Ordering>(slice: &mut [T], cmp: &F) {
    let n = slice.len();
    if n <= 1 {
        return;
    }
    let mid = n / 2;
    merge_sort(&mut slice[..mid], cmp);
    merge_sort(&mut slice[mid..], cmp);

    let mut merged = Vec::with_capacity(n);
    let (mut i, mut j) = (0, mid);
    while i < mid && j < n {
        if cmp(&slice[i], &slice[j]) != Ordering::Greater {
            merged.push(slice[i].clone());
            i += 1;
        } else {
            merged.push(slice[j].clone());
            j += 1;
        }
    }
    merged.extend_from_slice(&slice[i..mid]);
    merged.extend_from_slice(&slice[j..n]);
    slice.clone_from_slice(&merged);
}

fn quick_sort<T, F: Fn(&T, &T) -> Ordering>(slice: &mut [T], cmp: &F) {
    if slice.len() <= 1 {
        return;
    }
    let pivot = partition(slice, cmp);
    quick_sort(&mut slice[..pivot], cmp);
    quick_sort(&mut slice[pivot + 1..], cmp);
}

fn partition<T, F: Fn(&T, &T) -> Ordering>(slice: &mut [T], cmp: &F) -> usize {
    let mid = slice.len() / 2;
    let last = slice.len() - 1;
    slice.swap(mid, last);
    let mut store = 0;
    for i in 0..last {
        if cmp(&slice[i], &slice[last]) != Ordering::Greater {
            slice.swap(i, store);
            store += 1;
        }
    }
    slice.swap(store, last);
    store
}

fn heap_sort<T, F: Fn(&T, &T) -> Ordering>(slice: &mut [T], cmp: &F) {
    let n = slice.len();
    if n <= 1 {
        return;
    }
    for start in (0..n / 2).rev() {
        sift_down(slice, start, n, cmp);
    }
    for end in (1..n).rev() {
        slice.swap(0, end);
        sift_down(slice, 0, end, cmp);
    }
}

fn sift_down<T, F: Fn(&T, &T) -> Ordering>(slice: &mut [T], mut root: usize, end: usize, cmp: &F) {
    loop {
        let left = 2 * root + 1;
        if left >= end {
            break;
        }
        let right = left + 1;
        let mut largest = root;
        if cmp(&slice[left], &slice[largest]) == Ordering::Greater {
            largest = left;
        }
        if right < end && cmp(&slice[right], &slice[largest]) == Ordering::Greater {
            largest = right;
        }
        if largest == root {
            break;
        }
        slice.swap(root, largest);
        root = largest;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_algorithms_produce_identical_sorted_output() {
        let base = vec!["delta", "alpha", "charlie", "bravo", "alpha"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let expected = vec!["alpha", "alpha", "bravo", "charlie", "delta"];

        for algo in [
            Algorithm::Standard,
            Algorithm::Merge,
            Algorithm::Quick,
            Algorithm::Heap,
        ] {
            let mut v = base.clone();
            sort_lines(
                &mut v,
                SortOptions {
                    algorithm: algo,
                    ..Default::default()
                },
            );
            assert_eq!(v, expected, "failed for {algo:?}");
        }
    }

    #[test]
    fn numeric_reverse_and_unique_key_sort() {
        let mut lines = vec!["a,10", "b,2", "c,100", "d,2"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let opts = SortOptions {
            numeric: true,
            reverse: true,
            unique: true,
            key_field: Some(2),
            delimiter: Some(','),
            ..Default::default()
        };
        sort_lines(&mut lines, opts);
        assert_eq!(lines, vec!["c,100", "a,10", "b,2"]);
    }
}
