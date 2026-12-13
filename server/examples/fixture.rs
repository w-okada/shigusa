#[allow(dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;
fn main() {
    common::generate(std::path::Path::new("assets/test"));
}
