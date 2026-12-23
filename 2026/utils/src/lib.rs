use std::fs;

pub fn get_input(day: u32, test: bool) -> String {
    let path = format!(
        "{}/../inputs/day{day:02}/{}.txt",
        env!("CARGO_MANIFEST_DIR"),
        if test { "test" } else { "input" }
    );
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("couldn't read {path}: {e}"))
}
