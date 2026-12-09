#[path = "delegation/worker.rs"]
mod worker;

fn main() -> std::io::Result<()> {
    worker::main()
}
