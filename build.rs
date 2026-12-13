// Icône de l'exe : icon/app.res (fait par icon/make_icon.py avec llvm-rc), liée par link.exe sous MSVC.
fn main() {
    println!("cargo:rerun-if-changed=icon/app.res");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let res = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("icon").join("app.res");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
