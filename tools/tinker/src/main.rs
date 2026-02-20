use std::path::Path;

use zim::Zim;

fn main() {
    let zim = Zim::new(Path::new("/home/aaron/z/zim/devdocs_en_click_2026-01.zim")).unwrap();
    zim.verify_checksum().expect("ZIM Checksum did not verify");
    let zheader = zim.header;
    println!("ZIM: v{}.{} {}", zheader.version_major, zheader.version_major, zheader.uuid);
    println!("     {} articles, {} clusters", zheader.article_count, zheader.cluster_count);
    for cluster in zim.cluster_list {
        println!("Cluster at offset {}", cluster);
    }
}

