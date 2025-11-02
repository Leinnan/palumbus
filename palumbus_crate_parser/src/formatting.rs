/// Converts bytes (as usize) to a human-readable format
/// Returns a tuple of (value, unit) for flexible formatting
pub fn format_bytes_detailed(bytes: u64) -> (f64, &'static str) {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    const THRESHOLD: f64 = 1024.0;

    if bytes == 0 {
        return (0.0, "B");
    }

    let bytes_f64 = bytes as f64;
    let unit_index = bytes_f64.log(THRESHOLD).floor() as usize;
    let unit_index = unit_index.min(UNITS.len() - 1);

    let value = bytes_f64 / THRESHOLD.powi(unit_index as i32);
    (value, UNITS[unit_index])
}

/// Converts bytes (as usize) to a simplified human-readable string
/// Examples: "1.5 GB", "256 MB", "1.2 TB"
pub fn format_bytes_simple(bytes: u64) -> String {
    let (value, unit) = format_bytes_detailed(bytes);

    if value >= 100.0 {
        format!("{value:.0} {unit}")
    } else if value >= 10.0 {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.2} {unit}")
    }
}

#[allow(dead_code)]
/// Converts bytes to a compact format (shorter strings)
/// Examples: "1.5G", "256M", "1.2T"
pub fn format_bytes_compact(bytes: u64) -> String {
    let (value, unit) = format_bytes_detailed(bytes);
    let short_unit = match unit {
        "B" => "B",
        "KB" => "K",
        "MB" => "M",
        "GB" => "G",
        "TB" => "T",
        "PB" => "P",
        _ => unit,
    };

    if value >= 100.0 {
        format!("{value:.0}{short_unit}")
    } else if value >= 10.0 {
        format!("{value:.1}{short_unit}")
    } else {
        format!("{value:.2}{short_unit}")
    }
}
