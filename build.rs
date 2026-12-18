fn main() {
    winresource::WindowsResource::new()
        .set_icon("icons/icon.ico")
        .set("ProductName", "Svara")
        .set("FileDescription", "Svara")
        .compile()
        .unwrap();
}
