use rustensor::{ModelCheckpoint, ModelMetadata, WeightLayer, save_checkpoint};

fn main() -> rustensor::Result<()> {
    let metadata = ModelMetadata::new(
        "demo-model".to_string(),
        "linear".to_string(),
        "0.1.0".to_string(),
    )?;

    let layer = WeightLayer::f32(
        "dense.weight".to_string(),
        vec![2, 2],
        vec![0.1, 0.2, 0.3, 0.4],
    )?;

    let mut checkpoint = ModelCheckpoint::new(metadata);
    checkpoint.add_layer(layer)?;

    save_checkpoint("demo_model.rten", &checkpoint)?;

    println!("Saved demo_model.rten");

    Ok(())
}
