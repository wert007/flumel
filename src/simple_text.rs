use std::sync::Arc;

use fontique::CollectionOptions;
use parley::{AlignmentOptions, FontWeight, StyleProperty};
use vello::Scene;
use vello::kurbo::{Affine, Vec2};
use vello::peniko::{Blob, Brush, Fill, FontData, StyleRef};

pub struct SimpleText {
    font: FontData,
    layout_ctx: parley::LayoutContext<Brush>,
    font_ctx: parley::FontContext,
}

impl SimpleText {
    pub fn new() -> Self {
        let mut collection = fontique::Collection::new(CollectionOptions::default());
        let font = collection
            .generic_families(parley::GenericFamily::SystemUi)
            .next()
            .unwrap();
        let font = FontData::new(
            to_blob(
                collection
                    .family(font)
                    .unwrap()
                    .default_font()
                    .unwrap()
                    .source()
                    .kind(),
            ),
            0,
        );

        Self {
            font,
            layout_ctx: parley::LayoutContext::new(),
            font_ctx: parley::FontContext::new(),
        }
    }

    pub fn render(
        &mut self,
        text: impl AsRef<str>,
        color: vello::peniko::Color,
        font_size: f32,
        // line_height: f32,
        origin: Vec2,
        width: Option<f32>,
        alignment: parley::Alignment,
        // height: Option<f32>,
        scene: &mut Scene,
    ) {
        let text = text.as_ref();
        let mut builder = self
            .layout_ctx
            .ranged_builder(&mut self.font_ctx, text, 1.0, true);
        builder.push_default(StyleProperty::Brush(Brush::Solid(color)));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::NORMAL));
        builder.push_default(StyleProperty::FontFamily(parley::FontFamily::Single(
            parley::FontFamilyName::Generic(parley::GenericFamily::SystemUi),
        )));
        let mut layout = builder.build(text);
        layout.break_all_lines(width);
        layout.align(width, alignment, AlignmentOptions::default());
        let h = layout.height();
        for line in layout.lines() {
            for item in line.items() {
                match item {
                    parley::PositionedLayoutItem::GlyphRun(glyph_run) => {
                        scene
                            .draw_glyphs(&self.font)
                            .transform(Affine::translate(origin))
                            .font_size(font_size)
                            .draw(
                                StyleRef::Fill(Fill::NonZero),
                                glyph_run.positioned_glyphs().map(|g| vello::Glyph {
                                    id: g.id,
                                    x: g.x,
                                    y: g.y - h * 0.5,
                                }),
                            );
                    }
                    parley::PositionedLayoutItem::InlineBox(_positioned_inline_box) => {
                        //
                        todo!("?")
                    }
                }
            }
        }
    }
}

fn to_blob(kind: &fontique::SourceKind) -> Blob<u8> {
    match kind {
        fontique::SourceKind::Memory(blob) => blob.clone(),
        fontique::SourceKind::Path(path) => Blob::new(Arc::new(std::fs::read(path).unwrap())),
    }
}

impl Default for SimpleText {
    fn default() -> Self {
        Self::new()
    }
}
