mod input;
mod render;
use crate::{cli::CliOptions, menu::Menu, monitor::*};
use render::Renderer;
use std::cell::RefCell;
use windows::{
    core::{w, Error, Result, HSTRING},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::EM_SETSEL, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

const BG: [u8; 4] = [27, 27, 27, 255];
const FG: [u8; 4] = [220, 220, 220, 255];

struct View {
    options: CliOptions,
    menu: RefCell<Menu>,
    renderer: Renderer,
    input: input::Input,
    width: i32,
    height: i32,
    row: i32,
    pitch: i32,
    failure: RefCell<Option<Error>>,
}

struct Window {
    hwnd: HWND,
    font: HFONT,
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
            if !self.font.is_invalid() {
                let _ = DeleteObject(self.font);
            }
        }
    }
}

pub fn run(options: CliOptions, items: Vec<String>) -> Result<Option<String>> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let monitor = detect_monitor(options.monitor)
            .or_else(|| detect_monitor(0))
            .ok_or_else(Error::from_win32)?;
        let scale = monitor.scale;
        let size = (options.font_size as f32 * scale).clamp(1., monitor.size.1 * scale / 3.);
        let row = (size * 1.5 + 4. * scale).ceil() as i32;
        let width = (720_f32.min(monitor.size.0) * scale).round() as i32;
        let screen = (monitor.size.1 * scale).round() as i32;
        let spacing = (options.vertical_spacing as f32 * scale)
            .min(screen as f32)
            .round() as i32;
        let pitch = row + spacing;
        let rows = if items.is_empty() {
            0
        } else {
            options.lines.min(((screen - row + spacing) / pitch).max(1))
        };
        let height = row + rows * pitch - if rows > 0 { spacing } else { 0 };
        let Point(x, y) = window_position_for_monitor(
            &monitor,
            width as f32 / scale,
            height as f32 / scale,
            options.bottom,
            options.top,
        );
        let renderer = Renderer::new(&options, size, width, row)?;
        let menu = RefCell::new(Menu::new(
            items,
            options.case_sensitive,
            rows.max(1) as usize,
        ));
        let view = View {
            options,
            menu,
            renderer,
            input: input::Input::default(),
            width,
            height,
            row,
            pitch,
            failure: RefCell::default(),
        };
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: w!("WhoaMenu"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_win32());
        }
        let opacity = view.options.transparency.unwrap_or(1.);
        let mut flags = WS_EX_TOPMOST;
        if opacity < 1. {
            flags |= WS_EX_LAYERED;
        }
        let hwnd = CreateWindowExW(
            flags,
            class.lpszClassName,
            w!("whoamenu"),
            WS_POPUP | WS_CLIPCHILDREN,
            (x * scale).round() as i32,
            (y * scale).round() as i32,
            width,
            height,
            None,
            None,
            instance,
            None,
        )?;
        // The window is destroyed before the stack-owned view on every exit path.
        let mut window = Window {
            hwnd,
            font: HFONT::default(),
        };
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &view as *const View as isize);
        if opacity < 1. {
            SetLayeredWindowAttributes(
                hwnd,
                COLORREF(0),
                (opacity * 255.).round() as u8,
                LWA_ALPHA,
            )?;
        }
        let diameter = (view.options.corner_radius.unwrap_or_default() * 2. * scale).round() as i32;
        if diameter > 0 {
            let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, diameter, diameter);
            if SetWindowRgn(hwnd, region, false) == 0 {
                let _ = DeleteObject(region);
            }
        }
        let left = view.renderer.prompt_width;
        let inset = ((row as f32 - size * 1.3) / 2.).max(0.) as i32;
        let edit = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("EDIT"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            left,
            inset,
            width - left,
            row - inset,
            hwnd,
            None,
            instance,
            None,
        )?;
        // Keep native keyboard, IME and clipboard handling. An empty window
        // region lets the parent paint and hit-test the entire input row.
        let region = CreateRectRgn(0, 0, 0, 0);
        if region.is_invalid() || SetWindowRgn(edit, region, false) == 0 {
            let err = Error::from_win32();
            let _ = DeleteObject(region);
            return Err(err);
        }
        window.font = CreateFontW(
            -(size.round() as i32),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            0,
            0,
            0,
            0,
            &view.renderer.family,
        );
        SendMessageW(edit, WM_SETFONT, WPARAM(window.font.0 as usize), LPARAM(1));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(edit);
        // Finish the themed first frame before waiting for input.
        let _ = InvalidateRect(hwnd, None, false);
        let _ = UpdateWindow(hwnd);
        event_loop(&view, hwnd, edit)
    }
}

unsafe fn event_loop(view: &View, hwnd: HWND, edit: HWND) -> Result<Option<String>> {
    let mut msg = MSG::default();
    loop {
        let status = GetMessageW(&mut msg, None, 0, 0).0;
        if status < 0 {
            return Err(Error::from_win32());
        }
        if status == 0 {
            return match view.failure.take() {
                Some(e) => Err(e),
                None => Ok(None),
            };
        }
        match msg.message {
            WM_KEYDOWN if msg.hwnd == edit => match VIRTUAL_KEY(msg.wParam.0 as u16) {
                VK_A if GetKeyState(VK_CONTROL.0 as i32) < 0 => {
                    SendMessageW(edit, EM_SETSEL, WPARAM(0), LPARAM(-1));
                    let _ = InvalidateRect(hwnd, None, false);
                    continue;
                }
                VK_ESCAPE => return Ok(None),
                VK_RETURN => break,
                VK_UP | VK_DOWN => {
                    view.menu
                        .borrow_mut()
                        .navigate(if msg.wParam.0 == VK_UP.0 as usize {
                            -1
                        } else {
                            1
                        });
                    let _ = InvalidateRect(hwnd, None, false);
                    continue;
                }
                _ => {}
            },
            WM_MOUSEWHEEL => {
                let delta = (msg.wParam.0 >> 16) as i16;
                view.menu.borrow_mut().scroll(-3 * delta.signum() as isize);
                let _ = InvalidateRect(hwnd, None, false);
                continue;
            }
            WM_LBUTTONUP if GetCapture() == hwnd => {
                let _ = ReleaseCapture();
                continue;
            }
            WM_MOUSEMOVE if GetCapture() == hwnd => {
                let x = msg.lParam.0 as i16 as i32 - view.renderer.prompt_width;
                view.input.select_at(edit, x as f32, true)?;
                let _ = InvalidateRect(hwnd, None, false);
                continue;
            }
            WM_LBUTTONDOWN if msg.hwnd == hwnd => {
                let y = (msg.lParam.0 >> 16) as i16 as i32 - view.row;
                let x = msg.lParam.0 as i16 as i32 - view.renderer.prompt_width;
                if y < 0 && x >= 0 {
                    let _ = SetFocus(edit);
                    SetCapture(hwnd);
                    view.input
                        .select_at(edit, x as f32, GetKeyState(VK_SHIFT.0 as i32) < 0)?;
                    let _ = InvalidateRect(hwnd, None, false);
                    continue;
                }
                if y >= 0 && y % view.pitch < view.row {
                    let index = view
                        .menu
                        .borrow()
                        .visible()
                        .nth((y / view.pitch) as usize)
                        .map(|(i, _)| i);
                    if let Some(i) = index {
                        view.menu.borrow_mut().selected = i;
                        break;
                    }
                }
                let _ = SetFocus(edit);
                continue;
            }
            _ => {}
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
        // Moving the caret or changing the selection does not send EN_CHANGE.
        if msg.hwnd == edit && matches!(msg.message, WM_KEYDOWN | WM_CHAR | WM_IME_COMPOSITION) {
            let _ = InvalidateRect(hwnd, None, false);
        }
    }
    let value = view.menu.borrow().accept();
    if let Some(s) = value.as_ref().filter(|_| view.options.clip) {
        SetWindowTextW(edit, &HSTRING::from(s.as_str()))?;
        SendMessageW(edit, EM_SETSEL, WPARAM(0), LPARAM(-1));
        SendMessageW(edit, WM_COPY, WPARAM(0), LPARAM(0));
    }
    Ok(value)
}

fn rgb([r, g, b, _]: [u8; 4]) -> COLORREF {
    COLORREF(u32::from_le_bytes([r, g, b, 0]))
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Creation messages arrive before run installs the view.
    let Some(view) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const View).as_ref() else {
        return DefWindowProcW(hwnd, msg, w, l);
    };
    match msg {
        WM_CTLCOLOREDIT => {
            // The edit can erase its own background on initial focus before
            // the parent has painted the DirectWrite input row.
            let dc = HDC(w.0 as _);
            let background = rgb(view.options.normal_background.unwrap_or(BG));
            SetBkColor(dc, background);
            SetTextColor(dc, rgb(view.options.normal_foreground.unwrap_or(FG)));
            SetDCBrushColor(dc, background);
            return LRESULT(GetStockObject(DC_BRUSH).0 as isize);
        }
        WM_SETFOCUS => {
            if let Ok(edit) = GetWindow(hwnd, GW_CHILD) {
                let _ = SetFocus(edit);
            }
        }
        WM_ACTIVATE => {
            let _ = InvalidateRect(hwnd, None, false);
        }
        WM_CLOSE => PostQuitMessage(0),
        WM_COMMAND if (w.0 >> 16) as u32 == EN_CHANGE => {
            let edit = HWND(l.0 as _);
            let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
            let len = GetWindowTextW(edit, &mut buf) as usize;
            match view.renderer.input_layout(&buf[..len], view.row) {
                Ok(layout) => {
                    view.input.layout.replace(layout);
                }
                Err(err) => {
                    view.failure.replace(Some(err));
                    PostQuitMessage(1);
                }
            }
            view.menu
                .borrow_mut()
                .filter(String::from_utf16_lossy(&buf[..len]));
            let _ = InvalidateRect(hwnd, None, false);
        }
        WM_CONTEXTMENU if w.0 == hwnd.0 as usize && l.0 != -1 => {
            let mut point = POINT {
                x: l.0 as i16 as i32,
                y: (l.0 >> 16) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut point);
            if point.y < view.row && point.x >= view.renderer.prompt_width {
                if let Ok(edit) = GetWindow(hwnd, GW_CHILD) {
                    SendMessageW(edit, WM_CONTEXTMENU, WPARAM(edit.0 as usize), l);
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            let result =
                GetWindow(hwnd, GW_CHILD).and_then(|edit| view.renderer.paint(dc, view, edit));
            let _ = EndPaint(hwnd, &paint);
            if let Err(err) = result {
                view.failure.replace(Some(err));
                PostQuitMessage(1);
            }
        }
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    LRESULT(0)
}
