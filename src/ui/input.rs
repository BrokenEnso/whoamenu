use super::*;
use std::cell::Cell;
use windows::Win32::{
    Graphics::DirectWrite::{IDWriteTextLayout, DWRITE_HIT_TEST_METRICS},
    UI::Controls::EM_GETSEL,
};

// Win32 and DirectWrite both use UTF-16 offsets, including for surrogate pairs.
#[derive(Default)]
pub(super) struct Input {
    pub layout: RefCell<Option<IDWriteTextLayout>>,
    pub scroll: Cell<f32>,
    anchor: Cell<u32>,
}

impl Input {
    pub unsafe fn selection(&self, edit: HWND) -> (u32, u32) {
        let (mut start, mut end) = (0u32, 0u32);
        SendMessageW(
            edit,
            EM_GETSEL,
            WPARAM(&mut start as *mut _ as usize),
            LPARAM(&mut end as *mut _ as isize),
        );
        let (anchor, caret) = crate::input::endpoints(self.anchor.get(), start, end);
        self.anchor.set(anchor);
        (anchor, caret)
    }

    pub unsafe fn select_at(&self, edit: HWND, x: f32, extend: bool) -> Result<()> {
        let mut hit = DWRITE_HIT_TEST_METRICS::default();
        let mut trailing = BOOL::default();
        if let Some(layout) = self.layout.borrow().as_ref() {
            layout.HitTestPoint(
                x + self.scroll.get(),
                0.,
                &mut trailing,
                &mut BOOL::default(),
                &mut hit,
            )?;
        }
        let pos = hit.textPosition + if trailing.as_bool() { hit.length } else { 0 };
        let anchor = if extend { self.selection(edit).0 } else { pos };
        self.anchor.set(anchor);
        SendMessageW(
            edit,
            EM_SETSEL,
            WPARAM(anchor as usize),
            LPARAM(pos as isize),
        );
        Ok(())
    }
}
