use super::*;
use windows::Win32::Graphics::{
    Direct2D::{Common::*, *},
    DirectWrite::*,
    Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
};

pub struct Renderer {
    target: ID2D1DCRenderTarget,
    write: IDWriteFactory,
    format: IDWriteTextFormat,
    brush: ID2D1SolidColorBrush,
    pub family: HSTRING,
    pub prompt_width: i32,
}

fn color([r, g, b, _]: [u8; 4]) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.,
        g: g as f32 / 255.,
        b: b as f32 / 255.,
        a: 1.,
    }
}

impl Renderer {
    pub unsafe fn new(options: &CliOptions, size: f32, width: i32, row: i32) -> Result<Self> {
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.,
            dpiY: 96.,
            ..Default::default()
        })?;
        let brush = target.CreateSolidColorBrush(&color(FG), None)?;
        let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut family = HSTRING::from("Segoe UI");
        if let Some(name) = &options.font_name {
            let mut fonts = None;
            write.GetSystemFontCollection(&mut fonts, false)?;
            let mut found = BOOL::default();
            let requested = HSTRING::from(name.as_str());
            if let Some(fonts) = fonts {
                fonts.FindFamilyName(&requested, &mut 0, &mut found)?;
            }
            if found.as_bool() {
                family = requested;
            } else {
                eprintln!("Configured font '{name}' was not found. Using Segoe UI.");
            }
        }
        let format = write.CreateTextFormat(
            &family,
            None,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!(""),
        )?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        let prompt: Vec<_> = options.prompt.encode_utf16().collect();
        let mut metrics = DWRITE_TEXT_METRICS::default();
        if !prompt.is_empty() {
            write
                .CreateTextLayout(&prompt, &format, width as f32, row as f32)?
                .GetMetrics(&mut metrics)?;
        }
        let prompt_width =
            (metrics.widthIncludingTrailingWhitespace.ceil() as i32 + 6).min(width * 3 / 4);
        Ok(Self {
            target,
            write,
            format,
            brush,
            family,
            prompt_width,
        })
    }

    unsafe fn text(&self, text: &str, rect: D2D_RECT_F, fg: [u8; 4]) {
        if text.is_empty() {
            return;
        }
        self.brush.SetColor(&color(fg));
        self.target.DrawText(
            &text.encode_utf16().collect::<Vec<_>>(),
            &self.format,
            &rect,
            &self.brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    pub unsafe fn input_layout(&self, text: &[u16], row: i32) -> Result<Option<IDWriteTextLayout>> {
        if text.is_empty() {
            return Ok(None);
        }
        self.write
            .CreateTextLayout(text, &self.format, 1_000_000., row as f32)
            .map(Some)
    }

    unsafe fn paint_input(&self, view: &View, edit: HWND) -> Result<()> {
        let (anchor, caret) = view.input.selection(edit);
        let focused = GetFocus() == edit;
        let left = self.prompt_width as f32;
        let width = view.width as f32 - left;
        let height = view.row as f32;
        let mut x = 0.;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        let mut ranges = Vec::new();
        let layout = view.input.layout.borrow();
        if let Some(layout) = layout.as_ref() {
            layout.GetMetrics(&mut metrics)?;
            layout.HitTestTextPosition(
                caret,
                false,
                &mut x,
                &mut 0.,
                &mut DWRITE_HIT_TEST_METRICS::default(),
            )?;
            if focused && anchor != caret {
                // Bidirectional selections can occupy multiple visual rectangles.
                let mut count = 0;
                let start = anchor.min(caret);
                let length = anchor.abs_diff(caret);
                let _ = layout.HitTestTextRange(start, length, 0., 0., None, &mut count);
                ranges.resize(count as usize, DWRITE_HIT_TEST_METRICS::default());
                layout.HitTestTextRange(start, length, 0., 0., Some(&mut ranges), &mut count)?;
            }
        }
        let scroll = crate::input::scroll_offset(
            view.input.scroll.get(),
            x,
            metrics.widthIncludingTrailingWhitespace,
            width,
        );
        view.input.scroll.set(scroll);
        let origin = left - scroll;
        let bounds = D2D_RECT_F {
            left,
            top: 0.,
            right: view.width as f32,
            bottom: height,
        };
        self.target
            .PushAxisAlignedClip(&bounds, D2D1_ANTIALIAS_MODE_ALIASED);
        self.brush.SetColor(&color(
            view.options
                .selected_background
                .unwrap_or([0, 92, 128, 255]),
        ));
        for range in ranges {
            let start = origin + range.left;
            self.target.FillRectangle(
                &D2D_RECT_F {
                    left: start,
                    right: start + range.width,
                    ..bounds
                },
                &self.brush,
            );
        }
        self.brush
            .SetColor(&color(view.options.normal_foreground.unwrap_or(FG)));
        if let Some(layout) = layout.as_ref() {
            self.target.DrawTextLayout(
                D2D_POINT_2F { x: origin, y: 0. },
                layout,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
        }
        if focused && anchor == caret {
            let start = (origin + x).round();
            self.target.FillRectangle(
                &D2D_RECT_F {
                    left: start,
                    right: start + 1.,
                    top: 2.,
                    bottom: height - 2.,
                },
                &self.brush,
            );
        }
        self.target.PopAxisAlignedClip();
        Ok(())
    }

    pub unsafe fn paint(&self, dc: HDC, view: &View, edit: HWND) -> Result<()> {
        let o = &view.options;
        let fg = o.normal_foreground.unwrap_or(FG);
        let rect = RECT {
            right: view.width,
            bottom: view.height,
            ..Default::default()
        };
        self.target.BindDC(dc, &rect)?;
        self.target.BeginDraw();
        self.target
            .Clear(Some(&color(o.normal_background.unwrap_or(BG))));
        self.text(
            &o.prompt,
            D2D_RECT_F {
                left: 2.,
                top: 0.,
                right: self.prompt_width as f32,
                bottom: view.row as f32,
            },
            fg,
        );
        let input_result = self.paint_input(view, edit);
        let menu = view.menu.borrow();
        for (line, (index, value)) in menu.visible().enumerate() {
            let top = view.row + line as i32 * view.pitch;
            let mut bounds = D2D_RECT_F {
                left: 0.,
                top: top as f32,
                right: view.width as f32,
                bottom: (top + view.row) as f32,
            };
            let ink = if index == menu.selected {
                self.brush
                    .SetColor(&color(o.selected_background.unwrap_or([0, 92, 128, 255])));
                self.target.FillRectangle(&bounds, &self.brush);
                o.selected_foreground.unwrap_or([255; 4])
            } else {
                fg
            };
            bounds.left += 2.;
            self.text(value, bounds, ink);
        }
        self.target.EndDraw(None, None)?;
        input_result
    }
}
