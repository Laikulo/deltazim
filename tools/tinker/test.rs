use std::path::Path;

use zim::Zim;

fn main() {
    let zim = Zim::new(Path::new("/home/aaron/z/zim/devdocs_en_click_2026-01.zim"));
    println!("Found clusters: {}", zim.num_clusters.len());
}

