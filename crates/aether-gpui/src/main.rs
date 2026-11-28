fn main() -> std::process::ExitCode {
    match aether_gpui::app::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Aether Explorer: {error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}
