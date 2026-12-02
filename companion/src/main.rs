mod model;
mod prepare;
mod plan;
mod cycle;
mod template;
#[cfg(windows)]
mod clipboard;
mod bridge;
#[path = "../../wasm/src/bridge_protocol.rs"]
mod bridge_protocol;

#[cfg(windows)]
mod uia;

fn main() {
    if std::env::args().nth(1).as_deref()==Some("--bridge") {
        if let Err(error)=bridge::run() {
            eprintln!("Bridge: {error}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(windows)]
    {
        if let Err(error) = uia::run() {
            eprintln!("Companion: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("Snowball Companion requires Windows.");
        std::process::exit(1);
    }
}
