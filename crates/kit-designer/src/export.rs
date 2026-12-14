use crate::ui::ViewportPreset;
use gxml_render::{GxmlDocument, GxmlRuntime};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AppContext as _, AsyncApp, Bounds, Context, IntoElement, ParentElement as _, Pixels, Point,
    Render, Size, Styled as _, Window, WindowBounds, WindowKind, WindowOptions, div, open_window,
    px, size,
};
use image::{ExtendedColorType, ImageEncoder as _, RgbaImage, codecs::png::PngEncoder};
use std::path::Path;

const DEFAULT_EXPORT_FILENAME: &str = "design.png";
const FALLBACK_EXPORT_WIDTH: f32 = 1280.0;
const FALLBACK_EXPORT_HEIGHT: f32 = 800.0;
const MIN_EXPORT_DIM: f32 = 16.0;

struct ExportCanvasView {
    runtime: GxmlRuntime,
}

impl ExportCanvasView {
    fn new(document: GxmlDocument, base_dir: Option<&Path>) -> Self {
        let mut runtime = GxmlRuntime::new(document);
        runtime.set_base_dir(base_dir.map(Path::to_path_buf));
        Self { runtime }
    }
}

impl Render for ExportCanvasView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .overflow_hidden()
            .child(self.runtime.render(window, cx))
    }
}

/// Derive a default PNG export filename from the active `.gxml` path.
pub fn default_png_filename(current_file: Option<&Path>) -> String {
    current_file
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map(|stem| format!("{stem}.png"))
        .unwrap_or_else(|| DEFAULT_EXPORT_FILENAME.to_owned())
}

/// Resolve the logical export size from the selected viewport preset or live artboard bounds.
pub fn resolve_export_size(
    viewport: ViewportPreset,
    artboard_bounds: Option<Bounds<Pixels>>,
) -> Size<Pixels> {
    if let Some((w, h)) = viewport.dimensions() {
        return size(px(w.max(MIN_EXPORT_DIM)), px(h.max(MIN_EXPORT_DIM)));
    }
    if let Some(bounds) = artboard_bounds {
        let w = bounds.size.width.as_f32().round();
        let h = bounds.size.height.as_f32().round();
        if w >= MIN_EXPORT_DIM && h >= MIN_EXPORT_DIM {
            return size(px(w), px(h));
        }
    }
    size(px(FALLBACK_EXPORT_WIDTH), px(FALLBACK_EXPORT_HEIGHT))
}

/// Encode an RGBA raster buffer into PNG bytes.
pub fn encode_rgba_to_png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    if image.width() == 0 || image.height() == 0 {
        return Err("Cannot export an empty 0×0 image.".to_owned());
    }
    let mut bytes = Vec::new();
    let encoder = PngEncoder::new(&mut bytes);
    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|err| format!("Failed to encode PNG: {err}"))?;
    Ok(bytes)
}

/// Crop a region specified in logical pixels from a physical-pixel window screenshot.
pub fn crop_rgba_image(
    image: &RgbaImage,
    bounds: Bounds<Pixels>,
    scale_factor: f32,
) -> Result<RgbaImage, String> {
    let scale = scale_factor.max(1.0);
    let img_w = image.width();
    let img_h = image.height();
    if img_w == 0 || img_h == 0 {
        return Err("Captured window image is empty.".to_owned());
    }

    let x0 = (bounds.origin.x.as_f32() * scale).round().max(0.0) as u32;
    let y0 = (bounds.origin.y.as_f32() * scale).round().max(0.0) as u32;
    let w = (bounds.size.width.as_f32() * scale).round().max(1.0) as u32;
    let h = (bounds.size.height.as_f32() * scale).round().max(1.0) as u32;

    if x0 >= img_w || y0 >= img_h {
        return Err("Artboard bounds lie outside the captured window.".to_owned());
    }
    let clamped_w = w.min(img_w - x0);
    let clamped_h = h.min(img_h - y0);
    if clamped_w == 0 || clamped_h == 0 {
        return Err("Artboard crop region is empty.".to_owned());
    }
    Ok(image::imageops::crop_imm(image, x0, y0, clamped_w, clamped_h).to_image())
}

/// Render `document` cleanly into a hidden offscreen window at `logical_size`.
pub async fn render_document_to_rgba(
    document: &GxmlDocument,
    logical_size: Size<Pixels>,
    cx: &mut AsyncApp,
) -> Result<RgbaImage, String> {
    render_document_to_rgba_with_base_dir(document, None, logical_size, cx).await
}

pub async fn render_document_to_rgba_with_base_dir(
    document: &GxmlDocument,
    base_dir: Option<&Path>,
    logical_size: Size<Pixels>,
    cx: &mut AsyncApp,
) -> Result<RgbaImage, String> {
    let doc = document.clone();
    let base_dir_owned = base_dir.map(Path::to_path_buf);
    let bounds = Bounds::new(Point::default(), logical_size);
    let (handle, _) = cx
        .update(|cx| {
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: None,
                    focus: false,
                    show: false,
                    kind: WindowKind::PopUp,
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| ExportCanvasView::new(doc, base_dir_owned.as_deref())),
            )
        })
        .await
        .map_err(|err| format!("Failed to create export surface: {err}"))?;

    let capture_res = cx.update_window(handle, |_, window, cx| {
        window.resize(logical_size);
        // Two draws allow prepaint-sized widgets (e.g. Resizable, List, Table) to settle.
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
        let result = window.render_to_image();
        window.remove_window();
        result
    });

    match capture_res {
        Ok(Ok(img)) => Ok(img),
        Ok(Err(err)) => Err(format!("Failed to render UI to image: {err}")),
        Err(err) => Err(format!("Failed to update export surface: {err}")),
    }
}

/// Export `document` as a clean PNG image file at `path`, returning `(width, height)` in pixels.
pub async fn export_document_to_png_file(
    document: &GxmlDocument,
    logical_size: Size<Pixels>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<(u32, u32), String> {
    export_document_to_png_file_with_base_dir(document, None, logical_size, path, cx).await
}

/// Export `document` as a clean PNG image file at `path` with optional `base_dir` for resolving
/// relative `stylesheets` paths.
pub async fn export_document_to_png_file_with_base_dir(
    document: &GxmlDocument,
    base_dir: Option<&Path>,
    logical_size: Size<Pixels>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<(u32, u32), String> {
    let rgba = render_document_to_rgba_with_base_dir(document, base_dir, logical_size, cx).await?;
    write_rgba_as_png(&rgba, path)
}

/// Encode `rgba` to PNG and write it to `path`, returning `(width, height)`.
pub fn write_rgba_as_png(rgba: &RgbaImage, path: &Path) -> Result<(u32, u32), String> {
    let dims = (rgba.width(), rgba.height());
    let png_bytes = encode_rgba_to_png(rgba)?;
    std::fs::write(path, png_bytes)
        .map_err(|err| format!("Failed to write PNG {}: {err}", path.display()))?;
    Ok(dims)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn default_png_filename_handles_none_and_gxml_paths() {
        assert_eq!(default_png_filename(None), "design.png");
        assert_eq!(
            default_png_filename(Some(Path::new("/tmp/samples/analytics_suite.gxml"))),
            "analytics_suite.png"
        );
        assert_eq!(
            default_png_filename(Some(Path::new("login.xml"))),
            "login.png"
        );
    }

    #[test]
    fn resolve_export_size_uses_presets_and_artboard_bounds() {
        assert_eq!(
            resolve_export_size(ViewportPreset::Desktop, None),
            size(px(1280.), px(800.))
        );
        assert_eq!(
            resolve_export_size(ViewportPreset::Tablet, None),
            size(px(1024.), px(768.))
        );
        assert_eq!(
            resolve_export_size(ViewportPreset::Mobile, None),
            size(px(390.), px(844.))
        );

        let artboard = Bounds::new(gpui_kit::point(px(280.), px(120.)), size(px(842.4), px(611.6)));
        assert_eq!(
            resolve_export_size(ViewportPreset::Responsive, Some(artboard)),
            size(px(842.), px(612.))
        );
        assert_eq!(
            resolve_export_size(ViewportPreset::Responsive, None),
            size(px(1280.), px(800.))
        );
    }

    #[test]
    fn encode_and_crop_rgba_roundtrip_png() {
        let mut src = RgbaImage::from_pixel(40, 20, Rgba([240, 240, 240, 255]));
        for y in 4..14 {
            for x in 10..30 {
                src.put_pixel(x, y, Rgba([79, 70, 229, 255]));
            }
        }
        let cropped = crop_rgba_image(
            &src,
            Bounds::new(gpui_kit::point(px(5.), px(2.)), size(px(10.), px(5.))),
            2.0,
        )
        .expect("crop at 2x scale");
        assert_eq!((cropped.width(), cropped.height()), (20, 10));
        assert_eq!(*cropped.get_pixel(5, 5), Rgba([79, 70, 229, 255]));

        let bytes = encode_rgba_to_png(&cropped).expect("encode png");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let decoded = image::load_from_memory(&bytes).expect("decode exported png");
        assert_eq!((decoded.width(), decoded.height()), (20, 10));
    }
}
