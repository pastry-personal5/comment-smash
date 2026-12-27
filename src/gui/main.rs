#[cfg(target_os = "macos")]
mod capture;
#[cfg(target_os = "macos")]
mod correct;
#[cfg(target_os = "macos")]
#[path = "../credentials.rs"]
mod credentials;
#[cfg(target_os = "macos")]
mod live;
#[cfg(target_os = "macos")]
mod phrase;
#[cfg(target_os = "macos")]
mod window;

#[cfg(target_os = "macos")]
fn main() -> iced::Result {
    window::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The live GUI prototype requires macOS.");
    std::process::exit(1);
}
