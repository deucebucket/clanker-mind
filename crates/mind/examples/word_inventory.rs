//! Aggregate audit of an existing offline copy. Never write weights or print words.
#[cfg(feature = "experimental-presence")]
fn main() {
    let path = std::path::PathBuf::from(std::env::args_os().nth(1).expect("snapshot"));
    assert!(path.is_file());
    let store = clanker_memory::MemoryStore::open(path).expect("load snapshot");
    println!("combined {:?}", store.word_inventory(false));
    println!("fresh {:?}", store.word_inventory(true));
}
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("enable experimental-presence");
}
