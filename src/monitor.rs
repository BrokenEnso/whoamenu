#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point(pub f32, pub f32);
#[derive(Clone, Copy, Debug)]
pub struct MonitorGeometry {
    pub scale: f32,
    pub position: Point,
    pub size: Point,
}

pub fn window_position_for_monitor(
    monitor: &MonitorGeometry,
    width: f32,
    height: f32,
    bottom_align: bool,
    top_align: bool,
) -> Point {
    let centered_x = monitor.position.0 + ((monitor.size.0 - width) * 0.5).max(0.0);
    let relative_y = if top_align {
        0.0
    } else if bottom_align {
        (monitor.size.1 - height).max(0.0)
    } else {
        ((monitor.size.1 - height) * 0.5).max(0.0)
    };
    Point(centered_x, monitor.position.1 + relative_y)
}

#[cfg(test)]
mod tests {
    use super::Point;
    use super::{window_position_for_monitor, MonitorGeometry};

    fn monitor() -> MonitorGeometry {
        MonitorGeometry {
            scale: 1.,
            position: Point(100.0, 50.0),
            size: Point(1000.0, 600.0),
        }
    }

    #[test]
    fn window_position_for_monitor_aligns_top() {
        let pos = window_position_for_monitor(&monitor(), 400.0, 100.0, false, true);
        assert_eq!(pos, Point(400.0, 50.0));
    }

    #[test]
    fn window_position_for_monitor_aligns_center_by_default() {
        let pos = window_position_for_monitor(&monitor(), 400.0, 100.0, false, false);
        assert_eq!(pos, Point(400.0, 300.0));
    }

    #[test]
    fn window_position_for_monitor_aligns_bottom() {
        let pos = window_position_for_monitor(&monitor(), 400.0, 100.0, true, false);
        assert_eq!(pos, Point(400.0, 550.0));
    }
}

#[cfg(windows)]
pub fn detect_monitor(monitor_index: usize) -> Option<MonitorGeometry> {
    use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };

    extern "system" fn enum_proc(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let monitors = unsafe { &mut *(lparam.0 as *mut Vec<HMONITOR>) };
        monitors.push(hmonitor);
        BOOL(1)
    }

    let mut monitors: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_proc),
            LPARAM(&mut monitors as *mut Vec<HMONITOR> as isize),
        );
    }

    let hmonitor = monitors.get(monitor_index)?;

    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let ok = unsafe { GetMonitorInfoW(*hmonitor, &mut info) };
    if !ok.as_bool() {
        return None;
    }

    let rect = info.rcMonitor;
    let width = (rect.right - rect.left) as f32;
    let height = (rect.bottom - rect.top) as f32;
    let scale = monitor_scale_factor(*hmonitor);

    Some(MonitorGeometry {
        scale,
        position: Point(rect.left as f32 / scale, rect.top as f32 / scale),
        size: Point(width / scale, height / scale),
    })
}

#[cfg(windows)]
fn monitor_scale_factor(hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> f32 {
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    let mut dpi_x: u32 = 96;
    let mut dpi_y: u32 = 96;
    unsafe {
        let _ = GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
    }
    dpi_x as f32 / 96.0
}
