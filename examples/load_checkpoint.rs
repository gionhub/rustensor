use rustensor::load_checkpoint;
use std::path::Path;

fn main() -> rustensor::Result<()> {
    let path = "demo_model.rten";

    if !Path::new(path).exists() {
        eprintln!("demo_model.rten not found. Run save_checkpoint first.");
        std::process::exit(1);
    }

    let checkpoint = load_checkpoint(path)?;

    println!("Loaded checkpoint: {}", checkpoint.metadata.model_name);
    println!("Architecture: {}", checkpoint.metadata.architecture);
    println!("Model version: {}", checkpoint.metadata.model_version);
    println!("Layers: {}", checkpoint.layers.len());

    Ok(())
}
