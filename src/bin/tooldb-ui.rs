//! Launch the tooldb web UI: `tooldb-ui [FOLDER] [PORT]`
//!
//! FOLDER is the directory of database files to manage (default: the current directory).
//! PORT defaults to 8717. The browser opens itself; the server binds to 127.0.0.1 only.
//!
//! Native only: wasm32-wasip2 has no sockets and no browser, and the build sweeps this file up
//! anyway — there the CLI (`tooldb`) is the whole product.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::path::PathBuf;
    use std::process::ExitCode;
    const USAGE: &str = "usage: tooldb-ui [FOLDER] [PORT]   (FOLDER: default the current directory; PORT: default 8717)";
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.len() > 2 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let dir = match args.first() {
        Some(d) => PathBuf::from(d),
        None => match std::env::current_dir() {
            Ok(d) => d,
            Err(e) => {
                eprintln!("tooldb-ui: can't work out the current directory: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    let port = match args.get(1) {
        None => 8717,
        Some(p) => match p.parse::<u16>() {
            Ok(p) => p,
            Err(_) => {
                eprintln!("tooldb-ui: '{p}' is not a port number\n{USAGE}");
                return ExitCode::from(2);
            }
        },
    };
    if let Err(e) = tooldb::server::run(dir, port, true) {
        eprintln!("tooldb-ui: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(target_arch = "wasm32")]
fn main() {
    eprintln!("tooldb-ui is the native web UI; on wasm, use the tooldb CLI");
    std::process::exit(1);
}
