fn main() {
    if let Err(e) = pkg_config::Config::new().probe("tcl") {
        eprintln!("Warning: Failed to find TCL via pkg-config: {}", e);
        eprintln!("TCL linking may fail. Install tcl-dev or tcl-devel package.");
    }
}

