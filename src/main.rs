mod config;
mod server;
mod renderer;
mod api;
mod health;
mod logger;
use config::BLAIR;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("\x1b[1m\x1b[33mB-LAIR - The entry point to the Breadcat's Lair\x1b[0m");
    logger::init_logging();
    
    println!(
        "- Version: \x1b[1m{}\x1b[0m\n- Mode: {}\n",
        env!("CARGO_PKG_VERSION"),
        match &BLAIR.running_mode {
            crate::config::RunningMode::Debug      => "\x1b[1m\x1b[31mDebug (°o°)\x1b[0m",
            crate::config::RunningMode::Production => "\x1b[1m\x1b[32mRelease (^_^)\x1b[0m",
        }
    );

    println!("🐱 \x1b[1m\x1b[34mReady!\x1b[0m\n🌐 \x1b[1m{}\x1b[0m\n", &BLAIR.current_base_url);
    crate::server::launch()?.await?;
    Ok(())
}