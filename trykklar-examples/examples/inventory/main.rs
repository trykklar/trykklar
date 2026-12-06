use anyhow::Result;
use clap::Parser;
use trykklar::inventory::page::{ColorSpacesInventory, ImagesInventory};
use trykklar::inventory::step::ColorSpaceColorantNames;
use trykklar::pdf::Mm;
use trykklar::{PageWalker, PaintedImageKind, Pdf};

#[derive(Parser)]
struct Args {
    path: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let pdf = Pdf::load(&args.path)?;

    let pages = pdf.pages();

    println!("Processing {} pages on {}", pages.len(), args.path);
    println!("Collecting ColorSpaces painted on...");

    for (idx, page) in pages.into_iter().enumerate() {
        let page = page?;
        let mut colorspaces_inventory = ColorSpacesInventory::new();
        let mut images_inventory = ImagesInventory::new();

        let mut walker = PageWalker::new();
        walker.add_processor(&mut colorspaces_inventory);
        walker.add_processor(&mut images_inventory);
        walker.run(&page)?;

        println!(
            "\n=====================\nColorSpaces on Page {}\nTotal: {}, Errors: \
             {}\n======================\n",
            idx,
            colorspaces_inventory.color_spaces().len(),
            colorspaces_inventory.inderterminate()
        );
        for cs in colorspaces_inventory.color_spaces() {
            println!("- {:?}", cs);
        }
        println!("\nThe following colorant names were used:\n");
        for colorant_name in colorspaces_inventory.color_spaces().colorant_names() {
            println!("- {:?}", colorant_name);
        }

        println!(
            "\n=====================\nImages on Page {}\nTotal: {}, Errors: \
             {}\n=====================",
            idx,
            images_inventory.painted_images().len(),
            images_inventory.inderterminate()
        );
        for img in images_inventory.painted_images().iter() {
            let dpi = img.dpi();

            let image_kind = match img.kind() {
                PaintedImageKind::XObject(_) => "image xobject",
                PaintedImageKind::Inline { .. } => "inline image",
            };
            println!("\n- {}:", image_kind);
            println!("  dpi (x, y): ({:.0}, {:.0})", dpi.x(), dpi.y());
            if let Some(bbox) = img.bbox::<Mm>() {
                println!(
                    "  bbox (mm): origin ({:.2}, {:.2}), width x height ({:.2} x {:.2})",
                    bbox.origin.x.get(),
                    bbox.origin.y.get(),
                    bbox.size.width.get(),
                    bbox.size.height.get(),
                );
            }

            match img.kind() {
                PaintedImageKind::XObject(xobject) => {
                    println!(
                        "  pixel width x height: {:?} x {:?}",
                        xobject.width()?.get(),
                        xobject.height()?.get()
                    );
                    println!("  kind: {:?}", xobject.kind()?);
                    println!("  bpc: {:?}", xobject.bits_per_component()?);
                    println!("  stream filter: {:?}", xobject.filter()?);
                    println!("  has soft mask: {}", xobject.soft_mask().is_some());
                    println!("  id: {:?} ", xobject.id());
                }
                PaintedImageKind::Inline { image, .. } => {
                    println!(
                        "  pixel width x height: {:?} x {:?}",
                        image.width()?.get(),
                        image.height()?.get()
                    );
                    println!("  kind: {:?}", image.kind()?);
                    println!("  bpc: {:?}", image.bits_per_component()?);
                    println!("  stream filter: {:?}", image.filter()?);
                }
            }
        }
    }
    Ok(())
}
