fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("src/assets/logo.ico");
        res.compile().unwrap();
    }
}