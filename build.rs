fn main() {
    windows_reactor_setup::as_framework_dependent();

    if cfg!(target_os = "windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/MSPCManagerHelper.ico");
        res.compile().unwrap();
    }
}
