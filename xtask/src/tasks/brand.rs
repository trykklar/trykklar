pub fn brand() -> anyhow::Result<()> {
    trykklar_brand::generate_brand_assets()?;
    println!("Exported to brand/assets folder.");
    Ok(())
}
