use std::fs;
use std::path::Path;

pub const MAX_LISTING_ENTRIES: usize = 200;
const INDENT: &str = "  ";
const TRUNCATION_LINE: &str = "- ...";

struct Listing {
    lines: Vec<String>,
    count: usize,
}

fn visible_entries(path: &Path) -> Vec<fs::DirEntry> {
    let Ok(read) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut entries: Vec<fs::DirEntry> = read
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .collect();
    entries.sort_by_key(|entry| {
        (
            !entry.path().is_dir(),
            entry.file_name().to_string_lossy().to_string(),
        )
    });
    entries
}

fn walk(path: &Path, depth: usize, listing: &mut Listing) {
    for entry in visible_entries(path) {
        if listing.count >= MAX_LISTING_ENTRIES {
            return;
        }
        listing.count += 1;
        let indent = INDENT.repeat(depth);
        let name = entry.file_name().to_string_lossy().to_string();
        let entry_path = entry.path();
        if entry_path.is_dir() {
            listing.lines.push(format!("{indent}- {name}/"));
            walk(&entry_path, depth + 1, listing);
            continue;
        }
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        listing
            .lines
            .push(format!("{indent}- {name} ({size} bytes)"));
    }
}

pub fn build_folder_listing(path: &Path, shown: &str) -> String {
    let mut listing = Listing {
        lines: vec![format!("{shown}/")],
        count: 0,
    };
    walk(path, 0, &mut listing);
    if listing.count >= MAX_LISTING_ENTRIES {
        listing.lines.push(TRUNCATION_LINE.to_string());
    }
    listing.lines.join("\n")
}
