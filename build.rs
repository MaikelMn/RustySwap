fn main() {
    println!("cargo:rerun-if-changed=icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("icon.ico")
            .set("ProductName", "RustySwap")
            .set("FileDescription", "RustySwap")
            .compile()
            .expect("Kunne ikke bygge programikonet");
    }
}
