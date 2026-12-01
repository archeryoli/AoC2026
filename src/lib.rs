pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("couldn't read {path}: {e} (did you fetch it?)"))
}

/// Parse a character grid, a recurring AoC theme
pub fn grid(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.bytes().collect()).collect()
}
