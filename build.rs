use ico::{IconDir, IconDirEntry, ResourceType};
use std::{fs::File, path::PathBuf};

fn main() {
    // Use the original arrow's alpha mask at every Windows icon resolution.
    println!("cargo:rerun-if-changed=icons/icon.ico");
    let source = IconDir::read(File::open("icons/icon.ico").unwrap()).unwrap();
    let mut windows = IconDir::new(ResourceType::Icon);
    for entry in source.entries() {
        let mut image = entry.decode().unwrap();
        for pixel in image.rgba_data_mut().chunks_exact_mut(4) {
            pixel[..3].fill(255);
        }
        windows.add_entry(IconDirEntry::encode_as_png(&image).unwrap());
    }
    let path = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("white.ico");
    windows.write(File::create(&path).unwrap()).unwrap();
    let attrs = tauri_build::WindowsAttributes::new().window_icon_path(path);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(attrs)).unwrap()
}
