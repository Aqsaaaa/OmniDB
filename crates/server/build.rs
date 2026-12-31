use std::fs;
use std::path::Path;

fn main() {
    // Ensure the React dist directory exists so RustEmbed compiles even on clean checkouts.
    let dist_dir = Path::new("../../apps/web/dist");
    if !dist_dir.exists() {
        let _ = fs::create_dir_all(dist_dir);
    }
    println!("cargo:rerun-if-changed=../../apps/web/dist");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/omnidb.ico")
            .set("ProductName", "OmniDB")
            .set("FileDescription", "OmniDB Web Server")
            .set("CompanyName", "OmniDB")
            .set("OriginalFilename", "omnidb-server.exe")
            .set("LegalCopyright", "Copyright (c) OmniDB");
        res.compile()
            .expect("failed to compile Windows resource metadata");
    }
}
