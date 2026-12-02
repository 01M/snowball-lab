mod model;
mod prepare;

#[cfg(windows)]
mod uia;

fn main() {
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
