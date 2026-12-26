use std::collections::BTreeMap;

use lopdf::{Document, Object, Stream, dictionary};

/// Normalized (`0.0..=1.0`, top-left origin) annotation or signature placed on a PDF page.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfAnnotation {
    pub id: String,
    /// 1-indexed page number.
    pub page: u32,
    /// Normalized X (`0.0..=1.0` of page width).
    pub x: f32,
    /// Normalized Y (`0.0..=1.0` of page height, from top).
    pub y: f32,
    pub kind: PdfAnnotationKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PdfAnnotationKind {
    Text {
        text: String,
        font_size: f32,
        color: (f32, f32, f32),
    },
    Highlight {
        width: f32,
        height: f32,
        color: (f32, f32, f32),
    },
    Freehand {
        /// Normalized points `(0.0..=1.0)` relative to the page.
        points: Vec<(f32, f32)>,
        stroke_width: f32,
        color: (f32, f32, f32),
    },
    Signature {
        /// Strokes in normalized `[0.0, 1.0]` coordinates inside `(width, height)`.
        strokes: Vec<Vec<(f32, f32)>>,
        typed: Option<String>,
        /// Normalized box width & height relative to page.
        width: f32,
        height: f32,
        color: (f32, f32, f32),
    },
}

/// Read `(width, height)` in PDF points for each page in `bytes`.
pub fn get_pdf_page_sizes(bytes: &[u8]) -> Result<Vec<(f32, f32)>, String> {
    let doc = Document::load_mem(bytes).map_err(|e| format!("Failed to parse PDF: {e}"))?;
    let pages = doc.get_pages();
    let mut sizes = Vec::with_capacity(pages.len());
    for (_page_num, page_id) in pages {
        let (w, h) = page_media_box(&doc, page_id).unwrap_or((612.0, 792.0));
        sizes.push((w, h));
    }
    if sizes.is_empty() {
        sizes.push((612.0, 792.0));
    }
    Ok(sizes)
}

fn page_media_box(doc: &Document, page_id: lopdf::ObjectId) -> Option<(f32, f32)> {
    let page_dict = doc.get_dictionary(page_id).ok()?;
    let media_box = page_dict.get(b"MediaBox").ok()?;
    let arr = match media_box {
        Object::Array(a) => a,
        Object::Reference(r) => match doc.get_object(*r).ok()? {
            Object::Array(a) => a,
            _ => return None,
        },
        _ => return None,
    };
    if arr.len() < 4 {
        return None;
    }
    let num = |o: &Object| -> f32 {
        match o {
            Object::Integer(i) => *i as f32,
            Object::Real(f) => *f,
            _ => 0.0,
        }
    };
    let w = (num(&arr[2]) - num(&arr[0])).abs().max(100.0);
    let h = (num(&arr[3]) - num(&arr[1])).abs().max(100.0);
    Some((w, h))
}

fn escape_pdf_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\r' | '\n' => out.push(' '),
            c if c.is_ascii() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

/// Bake annotations and signatures into a PDF document and return the updated PDF bytes.
pub fn apply_pdf_annotations(
    bytes: &[u8],
    annotations: &[PdfAnnotation],
) -> Result<Vec<u8>, String> {
    if annotations.is_empty() {
        return Ok(bytes.to_vec());
    }

    let mut doc = Document::load_mem(bytes).map_err(|e| format!("Failed to parse PDF: {e}"))?;
    let pages = doc.get_pages();

    // Group annotations by 1-indexed page number.
    let mut by_page: BTreeMap<u32, Vec<&PdfAnnotation>> = BTreeMap::new();
    for ann in annotations {
        by_page.entry(ann.page).or_default().push(ann);
    }

    // Create shared Helvetica font and translucent ExtGState for highlights.
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let gs_alpha_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "ca" => 0.35_f32,
        "CA" => 0.35_f32,
    });

    for (page_num, page_anns) in by_page {
        let Some(&page_id) = pages.get(&page_num) else {
            continue;
        };
        let (pw, ph) = page_media_box(&doc, page_id).unwrap_or((612.0, 792.0));

        // Ensure page Resources has our font & ExtGState.
        ensure_page_resources(&mut doc, page_id, font_id, gs_alpha_id)?;

        let mut ops = String::new();
        for ann in page_anns {
            match &ann.kind {
                PdfAnnotationKind::Highlight {
                    width,
                    height,
                    color,
                } => {
                    let rx = ann.x * pw;
                    let rw = width * pw;
                    let rh = height * ph;
                    let ry = (1.0 - ann.y) * ph - rh;
                    ops.push_str(&format!(
                        "q /GS_ORY gs {:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f Q\n",
                        color.0, color.1, color.2, rx, ry, rw, rh
                    ));
                }
                PdfAnnotationKind::Text {
                    text,
                    font_size,
                    color,
                } => {
                    let tx = ann.x * pw;
                    let ty = (1.0 - ann.y) * ph - *font_size;
                    let safe = escape_pdf_literal(text);
                    ops.push_str(&format!(
                        "q BT /F_ORY 1 Tf {:.2} Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm ({safe}) Tj ET Q\n",
                        font_size, color.0, color.1, color.2, tx, ty
                    ));
                }
                PdfAnnotationKind::Freehand {
                    points,
                    stroke_width,
                    color,
                } => {
                    if points.len() >= 2 {
                        ops.push_str(&format!(
                            "q 1 J 1 j {:.2} w {:.3} {:.3} {:.3} RG ",
                            stroke_width, color.0, color.1, color.2
                        ));
                        let (x0, y0) = points[0];
                        ops.push_str(&format!("{:.2} {:.2} m ", x0 * pw, (1.0 - y0) * ph));
                        for &(px, py) in &points[1..] {
                            ops.push_str(&format!("{:.2} {:.2} l ", px * pw, (1.0 - py) * ph));
                        }
                        ops.push_str("S Q\n");
                    }
                }
                PdfAnnotationKind::Signature {
                    strokes,
                    typed,
                    width,
                    height,
                    color,
                } => {
                    let bx = ann.x * pw;
                    let bw = width * pw;
                    let bh = height * ph;
                    let by_top = (1.0 - ann.y) * ph;

                    if !strokes.is_empty() {
                        ops.push_str(&format!(
                            "q 1 J 1 j 1.8 w {:.3} {:.3} {:.3} RG ",
                            color.0, color.1, color.2
                        ));
                        for stroke in strokes {
                            if stroke.len() >= 2 {
                                let (sx0, sy0) = stroke[0];
                                ops.push_str(&format!(
                                    "{:.2} {:.2} m ",
                                    bx + sx0 * bw,
                                    by_top - sy0 * bh
                                ));
                                for &(sx, sy) in &stroke[1..] {
                                    ops.push_str(&format!(
                                        "{:.2} {:.2} l ",
                                        bx + sx * bw,
                                        by_top - sy * bh
                                    ));
                                }
                            }
                        }
                        ops.push_str("S Q\n");
                    } else if let Some(sig_text) = typed {
                        let safe = escape_pdf_literal(sig_text);
                        let fs = (bh * 0.55).clamp(12.0, 32.0);
                        let ty = by_top - bh * 0.68;
                        ops.push_str(&format!(
                            "q BT /F_ORY {:.2} Tf {:.3} {:.3} {:.3} rg 1 0 -0.22 1 {:.2} {:.2} Tm ({safe}) Tj ET Q\n",
                            fs, color.0, color.1, color.2, bx + 4.0, ty
                        ));
                    }
                }
            }
        }

        if !ops.is_empty() {
            let stream = Stream::new(dictionary! {}, ops.into_bytes());
            let stream_id = doc.add_object(stream);
            append_content_stream(&mut doc, page_id, stream_id)?;
        }
    }

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| format!("Failed to save PDF: {e}"))?;
    Ok(out)
}

fn ensure_page_resources(
    doc: &mut Document,
    page_id: lopdf::ObjectId,
    font_id: lopdf::ObjectId,
    gs_id: lopdf::ObjectId,
) -> Result<(), String> {
    let res_obj = doc
        .get_dictionary(page_id)
        .map_err(|e| e.to_string())?
        .get(b"Resources")
        .cloned()
        .ok();

    let mut res_dict = match res_obj {
        Some(Object::Dictionary(d)) => d,
        Some(Object::Reference(r)) => doc
            .get_dictionary(r)
            .cloned()
            .unwrap_or_else(|_| dictionary! {}),
        _ => dictionary! {},
    };

    let mut font_dict = match res_dict.get(b"Font").ok() {
        Some(Object::Dictionary(d)) => d.clone(),
        Some(Object::Reference(r)) => doc
            .get_dictionary(*r)
            .cloned()
            .unwrap_or_else(|_| dictionary! {}),
        _ => dictionary! {},
    };
    font_dict.set("F_ORY", Object::Reference(font_id));
    res_dict.set("Font", Object::Dictionary(font_dict));

    let mut gs_dict = match res_dict.get(b"ExtGState").ok() {
        Some(Object::Dictionary(d)) => d.clone(),
        Some(Object::Reference(r)) => doc
            .get_dictionary(*r)
            .cloned()
            .unwrap_or_else(|_| dictionary! {}),
        _ => dictionary! {},
    };
    gs_dict.set("GS_ORY", Object::Reference(gs_id));
    res_dict.set("ExtGState", Object::Dictionary(gs_dict));

    if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
        page_dict.set("Resources", Object::Dictionary(res_dict));
    }
    Ok(())
}

fn append_content_stream(
    doc: &mut Document,
    page_id: lopdf::ObjectId,
    new_stream_id: lopdf::ObjectId,
) -> Result<(), String> {
    let existing = doc
        .get_dictionary(page_id)
        .map_err(|e| e.to_string())?
        .get(b"Contents")
        .cloned()
        .ok();

    let next_contents = match existing {
        Some(Object::Reference(r)) => Object::Array(vec![
            Object::Reference(r),
            Object::Reference(new_stream_id),
        ]),
        Some(Object::Array(mut arr)) => {
            arr.push(Object::Reference(new_stream_id));
            Object::Array(arr)
        }
        _ => Object::Reference(new_stream_id),
    };

    if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
        page_dict.set("Contents", next_contents);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::content::Content;

    #[test]
    fn applies_text_highlight_and_signature_to_pdf() {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(Stream::new(dictionary! {}, Content { operations: vec![] }.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Contents" => content_id,
        });
        let pages = dictionary! {
            "Type" => "Pages",
            "Count" => 1,
            "Kids" => vec![page_id.into()],
        };
        doc.objects.insert(pages_id, Object::Dictionary(pages));
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        let mut raw = Vec::new();
        doc.save_to(&mut raw).unwrap();

        let sizes = get_pdf_page_sizes(&raw).unwrap();
        assert_eq!(sizes, vec![(612.0, 792.0)]);

        let anns = vec![
            PdfAnnotation {
                id: "a1".into(),
                page: 1,
                x: 0.1,
                y: 0.2,
                kind: PdfAnnotationKind::Text {
                    text: "Approved".into(),
                    font_size: 14.0,
                    color: (0.0, 0.0, 0.0),
                },
            },
            PdfAnnotation {
                id: "a2".into(),
                page: 1,
                x: 0.5,
                y: 0.7,
                kind: PdfAnnotationKind::Signature {
                    strokes: vec![vec![(0.0, 0.5), (0.5, 0.2), (1.0, 0.6)]],
                    typed: None,
                    width: 0.25,
                    height: 0.08,
                    color: (0.07, 0.1, 0.5),
                },
            },
        ];
        let edited = apply_pdf_annotations(&raw, &anns).unwrap();
        assert!(edited.len() > raw.len());
        let reloaded = Document::load_mem(&edited).unwrap();
        assert_eq!(reloaded.get_pages().len(), 1);
    }
}
