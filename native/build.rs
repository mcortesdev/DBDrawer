fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icons/icon.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/icons/icon.ico")
            .set("ProductName", "DBDrawer")
            .compile()
            .expect("No se pudo añadir el icono");
    }
}
