#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod devices;
mod settings;
mod sim;
mod store;
mod ui;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--check") {
        println!(
            "{}",
            serde_json::json!({"app":"BandOS", "runtime":"Rust",
            "simulator_model":"ZV901"})
        );
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--catalog-check") {
        match store::discover() {
            Ok(plugins) => println!("{}", serde_json::json!({"listings": plugins.len()})),
            Err(error) => {
                eprintln!("Catalog unavailable: {error}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    ui::run()
}
