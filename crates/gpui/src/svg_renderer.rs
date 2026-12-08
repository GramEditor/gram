use crate::{
    AssetSource, DevicePixels, IsZero, RenderImage, Result, SharedString, Size, font_name_with_fallbacks,
    swap_rgba_pa_to_bgra,
};
use image::Frame;
use resvg::tiny_skia::Pixmap;
use smallvec::SmallVec;
use std::{hash::Hash, sync::Arc};

/// When rendering SVGs, we render them at twice the size to get a higher-quality result.
pub const SMOOTH_SVG_SCALE_FACTOR: f32 = 2.;

#[derive(Clone, PartialEq, Hash, Eq)]
pub(crate) struct RenderSvgParams {
    pub(crate) path: SharedString,
    pub(crate) size: Size<DevicePixels>,
}

#[derive(Clone)]
/// A struct holding everything necessary to render SVGs.
pub struct SvgRenderer {
    asset_source: Arc<dyn AssetSource>,
    fontdb: Arc<usvg::fontdb::Database>,
}

/// The size in which to render the SVG.
pub enum SvgSize {
    /// An absolute size in device pixels.
    Size(Size<DevicePixels>),
    /// A scaling factor to apply to the size provided by the SVG.
    ScaleFactor(f32),
}

impl SvgRenderer {
    /// Creates a new SVG renderer with the provided asset source.
    pub fn new(asset_source: Arc<dyn AssetSource>) -> Self {
        let mut fontdb = usvg::fontdb::Database::new();

        if let Ok(font_paths) = asset_source.list("fonts") {
            for font_path in font_paths {
                if font_path.ends_with(".ttf") {
                    if let Ok(Some(bytes)) = asset_source.load(&font_path) {
                        fontdb.load_font_source(usvg::fontdb::Source::Binary(Arc::new(bytes)));
                    }
                }
            }
        }

        fontdb.set_serif_family(font_name_with_fallbacks(".GramSans", "Fira Sans"));
        fontdb.set_sans_serif_family(font_name_with_fallbacks(".GramSans", "Fira Sans"));
        fontdb.set_monospace_family(font_name_with_fallbacks(".GramMono", "Myna"));

        Self {
            asset_source,
            fontdb: Arc::new(fontdb),
        }
    }

    /// Renders the given bytes into an image buffer.
    pub fn render_single_frame(
        &self,
        bytes: &[u8],
        scale_factor: f32,
        to_bgra: bool,
    ) -> Result<Arc<RenderImage>, usvg::Error> {
        self.render_pixmap(bytes, SvgSize::ScaleFactor(scale_factor * SMOOTH_SVG_SCALE_FACTOR))
            .map(|pixmap| {
                let mut buffer = image::ImageBuffer::from_raw(pixmap.width(), pixmap.height(), pixmap.take()).unwrap();

                if to_bgra {
                    for pixel in buffer.as_chunks_mut::<4>().0 {
                        swap_rgba_pa_to_bgra(pixel);
                    }
                }

                let mut image = RenderImage::new(SmallVec::from_const([Frame::new(buffer)]));
                image.scale_factor = SMOOTH_SVG_SCALE_FACTOR;
                Arc::new(image)
            })
    }

    pub(crate) fn render_alpha_mask(
        &self,
        params: &RenderSvgParams,
        bytes: Option<&[u8]>,
    ) -> Result<Option<(Size<DevicePixels>, Vec<u8>)>> {
        anyhow::ensure!(!params.size.is_zero(), "can't render at a zero size");

        let render_pixmap = |bytes| {
            let pixmap = self.render_pixmap(bytes, SvgSize::Size(params.size))?;

            // Convert the pixmap's pixels into an alpha mask.
            let size = Size::new(
                DevicePixels(pixmap.width() as i32),
                DevicePixels(pixmap.height() as i32),
            );
            let alpha_mask = pixmap.pixels().iter().map(|p| p.alpha()).collect::<Vec<_>>();

            Ok(Some((size, alpha_mask)))
        };

        if let Some(bytes) = bytes {
            render_pixmap(bytes)
        } else if let Some(bytes) = self.asset_source.load(&params.path)? {
            render_pixmap(&bytes)
        } else {
            Ok(None)
        }
    }

    fn render_pixmap(&self, bytes: &[u8], size: SvgSize) -> Result<Pixmap, usvg::Error> {
        let options = usvg::Options::default();

        let fontdb = self.fontdb.clone();
        let resolvers = usvg::Resolvers {
            image_href: usvg::ImageHrefResolver::default(),
            font: &usvg::FontdbResolver::new(move || fontdb),
        };

        let tree = usvg::Tree::from_data(bytes, &options, &resolvers)?;
        let svg_size = tree.size();
        let scale = match size {
            SvgSize::Size(size) => size.width.0 as f32 / svg_size.width(),
            SvgSize::ScaleFactor(scale) => scale,
        };

        // Render the SVG to a pixmap with the specified width and height.
        let mut pixmap =
            resvg::tiny_skia::Pixmap::new((svg_size.width() * scale) as u32, (svg_size.height() * scale) as u32)
                .ok_or(usvg::Error::InvalidSize)?;

        let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);

        resvg::render(&tree, transform, &mut pixmap.as_mut());

        Ok(pixmap)
    }
}
