use std::io;
#[cfg(windows)]
use winres::WindowsResource;

fn main() -> io::Result<()> {
    #[cfg(windows)]
    {
        WindowsResource::new()
            .set_icon("assets/icon/icon.ico")
            .set("ProductName", "Breakout")
            .set("CompanyName", "The Mindful Pug")
            .set("FileDescription", "Classic Breakout Arcade Game")
            .set("FileVersion", "1.0.0")
            .set("ProductVersion", "1.0.0")
            .set("LegalCopyright", "Copyright (c) 2025 The Mindful Pug")
            .set("OriginalFilename", "breakout.exe")
            .compile()?;
    }
    Ok(())
}
