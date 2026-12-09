mod model;
mod prepare;
mod plan;
mod cycle;
mod template;
#[cfg(any(windows,test))]
mod session_health;
#[cfg(windows)]
mod clipboard;
mod bridge;
#[path = "../../wasm/src/bridge_protocol.rs"]
mod bridge_protocol;

#[cfg(windows)]
mod uia;
#[cfg(windows)]
mod focused_read;

#[cfg(test)]
mod stability_tests;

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
        if std::env::args().nth(1).as_deref()==Some("--read-focused") {
            if let Err(error)=focused_read::run(std::env::args().skip(2)){
                eprintln!("Native read diagnostic: {error}");
                std::process::exit(1);
            }
            return;
        }
        if std::env::args().nth(1).as_deref()==Some("--read-menu") {
            if let Err(error)=focused_read::run_menu(std::env::args().skip(2)){
                eprintln!("Native menu diagnostic: {error}");
                std::process::exit(1);
            }
            return;
        }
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
