fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/omnidb.ico")
            .set("ProductName", "OmniDB")
            .set("FileDescription", "OmniDB Universal Database Client")
            .set("CompanyName", "OmniDB")
            .set("OriginalFilename", "omnidb-native.exe")
            .set("LegalCopyright", "Copyright (c) OmniDB");
        res.compile()
            .expect("failed to compile Windows resource metadata");
    }
}

