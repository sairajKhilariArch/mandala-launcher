fn main() {
    if let Err(error) = mandala_launcher::run() {
        eprintln!("Mandala stopped: {error}");
    }
}
