use anyhow::{Error, Result};
use hayro::hayro_interpret::InterpreterSettings;
use hayro_svg::{RenderCache, SvgRenderSettings, convert};
use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};
use std::ffi::OsString;
use std::fs::File;
use std::io::prelude::*;
use std::path::{Path, PathBuf};
use trykklar::pdf::content::write_operator::{
    RestoreGraphicsState, SaveGraphicsState, WriteOperation, WriteOperations,
};
use trykklar::{BackgroundColor, Dpi, Pdf, Renderer, RendererSettings};

fn rotate(degree: f32) -> WriteOperation {
    let degree = degree.to_radians();
    WriteOperation::Raw(
        Operation::new(
            "cm",
            vec![
                degree.cos().into(),
                degree.sin().into(),
                (-degree.sin()).into(),
                degree.cos().into(),
                0.0.into(),
                0.0.into(),
            ],
        )
        .into(),
    )
}

fn icon_check_line_construction() -> WriteOperations {
    vec![
        Operation::new("w", vec![0.618.into()]),
        Operation::new("m", vec![0.into(), 0.into()]),
        Operation::new("l", vec![1.into(), 0.into()]),
        Operation::new("l", vec![1.into(), 1.618.into()]),
    ]
    .into_iter()
    .map(|op| WriteOperation::Raw(op.into()))
    .collect()
}

fn icon_ops() -> WriteOperations {
    let mut ops = vec![];
    ops.push(rotate(-45.));
    ops.push(WriteOperation::Raw(
        Operation::new("J", vec![2.into()]).into(),
    ));
    ops.push(WriteOperation::Raw(
        Operation::new("j", vec![2.into()]).into(),
    ));
    for i in 0..4 {
        ops.push(WriteOperation::new(SaveGraphicsState));
        ops.push(WriteOperation::Raw(
            Operation::new(
                "K",
                vec![0.0, 0.0, 0.0, 0.0]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, v)| if idx == i { 1.0.into() } else { v.into() })
                    .collect(),
            )
            .into(),
        ));
        ops.push(WriteOperation::Raw(
            Operation::new(
                "cm",
                vec![
                    1.0.into(),
                    0.0.into(),
                    0.0.into(),
                    1.0.into(),
                    (1. + i as f32 * 0.0618).into(),
                    (1. + i as f32 * 0.0618).into(),
                ],
            )
            .into(),
        ));
        ops.extend(icon_check_line_construction());
        ops.push(WriteOperation::Raw(Operation::new("S", vec![]).into()));
        ops.push(WriteOperation::new(RestoreGraphicsState));
    }
    ops
}

fn icon_pdf() -> Result<Pdf> {
    let mut raw_pdf = raw_pdf(31.5, 31.5);

    let mut ops = vec![];
    ops.push(WriteOperation::new(SaveGraphicsState));
    ops.push(WriteOperation::Raw(
        Operation::new(
            "cm",
            vec![
                8.0.into(),
                0.0.into(),
                0.0.into(),
                8.0.into(),
                (-4.06).into(),
                (16.2).into(),
            ],
        )
        .into(),
    ));
    ops.extend(icon_ops());
    ops.push(WriteOperation::new(RestoreGraphicsState));

    raw_pdf.page_mut(0)?.set_content(ops)?;
    Ok(raw_pdf)
}

fn logo_word() -> WriteOperations {
    vec![
        Operation::new("Tf", vec!["F1".into(), 16.into()]),
        Operation::new("k", vec![0.into(), 0.into(), 0.into(), 1.into()]),
        Operation::new("BT", vec![]),
        Operation::new("Td", vec![0.into(), 0.into()]),
        Operation::new("Tj", vec![Object::string_literal("trykklar")]),
        Operation::new("ET", vec![]),
    ]
    .into_iter()
    .map(|op| WriteOperation::Raw(op.into()))
    .collect()
}

fn logo_pdf() -> Result<Pdf> {
    let mut raw_pdf = raw_pdf(131., 28.2);

    let mut ops = vec![];
    ops.push(WriteOperation::new(SaveGraphicsState));
    ops.push(WriteOperation::Raw(
        Operation::new(
            "cm",
            vec![
                9.725.into(),
                0.0.into(),
                0.0.into(),
                9.725.into(),
                (-6.81).into(),
                (17.0).into(),
            ],
        )
        .into(),
    ));
    ops.extend(icon_ops());
    ops.push(WriteOperation::new(RestoreGraphicsState));
    ops.push(WriteOperation::new(SaveGraphicsState));
    ops.push(WriteOperation::Raw(
        Operation::new(
            "cm",
            vec![
                1.618.into(),
                0.0.into(),
                0.0.into(),
                1.618.into(),
                (35.1).into(),
                (8).into(),
            ],
        )
        .into(),
    ));
    ops.extend(logo_word());
    ops.push(WriteOperation::new(RestoreGraphicsState));

    raw_pdf.page_mut(0)?.set_content(ops)?;
    Ok(raw_pdf)
}

fn raw_pdf(width: f32, height: f32) -> Pdf {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let content = Content { operations: vec![] };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Times-Bold",
        "Encoding" => "WinAnsiEncoding",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let page = dictionary! {"Type" => "Page", "Parent" => pages_id, "Contents" => content_id, "Resources" => resources_id};
    let page_id = doc.add_object(page);
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
        "MediaBox" => vec![0.into(), 0.into(), width.into(), height.into()],
    };

    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });

    doc.trailer.set("Root", catalog_id);
    Pdf::from_doc(doc)
}

fn pdf_to_renderer_pdf(pdf: &mut Pdf) -> Result<hayro::hayro_syntax::Pdf> {
    let mut pdf_data = Vec::new();
    pdf.save_to(&mut pdf_data)?;
    hayro::hayro_syntax::Pdf::new(pdf_data).map_err(|_| Error::msg("hayro could not parse the PDF"))
}

pub fn generate_brand_assets() -> Result<()> {
    pdf_to_assets(icon_pdf()?, "icon")?;
    pdf_to_assets(logo_pdf()?, "logo")?;
    Ok(())
}

pub fn assets_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn pdf_to_assets(mut pdf: Pdf, name: &str) -> Result<()> {
    let out = assets_dir();
    std::fs::create_dir_all(&out)?;
    let file_path = out.join(name);

    let pdf_path = file_path.with_extension("pdf");
    pdf.save(pdf_path)?;
    pdf_to_svg(&mut pdf, &file_path)?;
    pdf_to_png(&mut pdf, &file_path)?;

    Ok(())
}

fn pdf_to_svg(pdf: &mut Pdf, path: &Path) -> Result<()> {
    let renderer_pdf = pdf_to_renderer_pdf(pdf)?;

    let page = renderer_pdf
        .pages()
        .first()
        .ok_or(Error::msg("trykklar to hayro pdf conversion failed"))?;
    let cache = RenderCache::new();
    let interpreter_settings = InterpreterSettings::default();

    for (bg_name, bg) in [("white", Some("#ffffff")), ("transparent", None)] {
        let path = with_suffix(path, &format!("-{}-bg.svg", bg_name));
        let render_settings = SvgRenderSettings::default();
        let raw_svg = convert(page, &cache, &interpreter_settings, &render_settings);
        let svg_start_tag_end = raw_svg
            .find("<svg")
            .and_then(|i| raw_svg[i..].find('>').map(|j| i + j + 1))
            .unwrap();
        let mut svg = String::new();
        svg.push_str(&raw_svg[..svg_start_tag_end]);
        if let Some(bg) = bg {
            svg.push_str(&format!("<rect width='100%' height='100%' fill='{bg}'/>"));
        }
        svg.push_str(&raw_svg[svg_start_tag_end..]);
        std::fs::write(path, svg).unwrap();
    }
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.file_name().unwrap().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

fn pdf_to_png(pdf: &mut Pdf, path: &Path) -> Result<()> {
    for (bg_name, bg) in [
        ("white", BackgroundColor::WHITE),
        ("transparent", BackgroundColor::TRANSPARENT),
    ] {
        let renderer = Renderer::try_new(pdf.clone())?
            .with_settings(RendererSettings::new(Dpi::new(3200., 3200.), bg));
        let page_pixmap = renderer.page(0)?;
        let png_path = with_suffix(path, &format!("-{}-bg.png", bg_name));
        let mut file = File::create(png_path)?;
        file.write_all(page_pixmap.to_png()?.as_slice())?;
    }
    Ok(())
}
