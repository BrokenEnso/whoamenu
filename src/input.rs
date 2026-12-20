// EM_GETSEL returns sorted UTF-16 offsets. Keep the fixed endpoint when
// selecting backwards, including across multi-unit emoji.
pub fn endpoints(previous_anchor: u32, start: u32, end: u32) -> (u32, u32) {
    if previous_anchor == end {
        (end, start)
    } else {
        (start, end)
    }
}

pub fn scroll_offset(previous: f32, caret: f32, text_width: f32, width: f32) -> f32 {
    let available = (width - 2.).max(0.);
    let last = (text_width.max(caret) - available).max(0.);
    previous.min(caret).max(caret - available).clamp(0., last)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverse_selection_retains_utf16_anchor() {
        let end = "a👩🏽‍💻".encode_utf16().count() as u32;
        assert_eq!(endpoints(end, 1, end), (end, 1));
        assert_eq!(endpoints(1, 1, end), (1, end));
        assert_eq!(endpoints(end, 1, 1), (1, 1));
    }
    #[test]
    fn scroll_follows_caret_and_resets_when_text_shrinks() {
        assert_eq!(scroll_offset(0., 150., 180., 102.), 50.);
        assert_eq!(scroll_offset(50., 30., 180., 102.), 30.);
        assert_eq!(scroll_offset(30., 30., 60., 102.), 0.);
    }
}
