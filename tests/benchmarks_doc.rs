//! The benchmark document keeps its table format and the README names the feature `simd`.

#[test]
fn table_has_three_measurements_per_function_and_size() {
    let text = include_str!("../docs/benchmarks.md");
    assert!(text.contains("cargo bench --features simd --bench batch"));
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| l.starts_with("| error_norm_batch |") || l.starts_with("| hermite_batch |"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 6);
    for name in ["error_norm_batch", "hermite_batch"] {
        for n in ["64", "1000", "100000"] {
            let found = rows
                .iter()
                .find(|r| r.first() == Some(&name) && r.get(1) == Some(&n));
            let Some(row) = found else {
                panic!("missing row {name} {n}")
            };
            assert_eq!(row.len(), 5);
            for cell in row.iter().skip(2) {
                assert!(cell.parse::<f64>().is_ok_and(|v| v > 0.0), "{cell}");
            }
        }
    }
}

#[test]
fn readme_shows_feature_and_same_bits() {
    let text = include_str!("../README.md");
    assert!(text.contains("features = [\"simd\"]"));
    assert!(text.contains("same bits as the scalar function"));
}
