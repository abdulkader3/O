use log::{info, warn};
use std::sync::Mutex;
use std::sync::OnceLock;

static SAVED_BRIGHTNESS: Mutex<Option<u32>> = Mutex::new(None);

pub fn save_current_brightness() {
    match get_current_brightness() {
        Some(b) => {
            if let Ok(mut saved) = SAVED_BRIGHTNESS.lock() {
                *saved = Some(b);
                info!("Saved brightness: {}", b);
            }
        }
        None => warn!("Could not save current brightness"),
    }
}

pub fn restore_brightness() {
    if let Ok(mut saved) = SAVED_BRIGHTNESS.lock() {
        if let Some(b) = *saved {
            set_brightness(b);
            info!("Restored brightness: {}", b);
            *saved = None;
        }
    }
}

pub fn set_max_brightness() {
    set_brightness(100);
}

pub fn get_current_brightness() -> Option<u32> {
    get_brightness_powershell()
        .or_else(|| get_brightness_ddcci())
}

pub fn set_brightness(percent: u32) -> bool {
    let percent = percent.clamp(0, 100);
    set_brightness_powershell(percent) || set_brightness_ddcci(percent)
}

pub fn brightness_supported() -> bool {
    get_current_brightness().is_some()
}

fn get_brightness_powershell() -> Option<u32> {
    let script = r#"
try {
    $monitors = Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightness -ErrorAction Stop
    if ($monitors) {
        return $monitors[0].CurrentBrightness
    }
} catch {}
try {
    $brightness = Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness -ErrorAction Stop
    if ($brightness) {
        return $brightness[0].CurrentBrightness
    }
} catch {}
return -1
"#;

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();
    trimmed.parse::<u32>().ok().filter(|&v| v <= 100)
}

fn set_brightness_powershell(percent: u32) -> bool {
    let script = format!(
        r#"
try {{
    $delay = 0
    $brightness = {0}
    $methods = Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods -ErrorAction Stop
    if ($methods) {{
        $methods[0].WmiSetBrightness($delay, $brightness) | Out-Null
        exit 0
    }}
}} catch {{}}
try {{
    $delay = 0
    $brightness = {0}
    $methods = Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods -ErrorAction Stop
    if ($methods) {{
        Invoke-CimMethod -InputObject $methods[0] -MethodName WmiSetBrightness -Arguments @{{Timeout=$delay; Brightness=$brightness}} | Out-Null
        exit 0
    }}
}} catch {{}}
exit 1
"#,
        percent
    );

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok();

    match output {
        Some(out) if out.status.success() => {
            info!("Set brightness to {}% via PowerShell/WMI", percent);
            true
        }
        _ => false,
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct PhysicalMonitor {
    h_physical_monitor: isize,
    sz_description: [u16; 128],
}

type GetNumPhysMonitors = unsafe extern "system" fn(isize, *mut u32) -> i32;
type GetPhysMonitors = unsafe extern "system" fn(isize, u32, *mut PhysicalMonitor) -> i32;
type GetMonBrightness = unsafe extern "system" fn(isize, *mut u32, *mut u32, *mut u32) -> i32;
type SetMonBrightness = unsafe extern "system" fn(isize, u32) -> i32;
type DestroyPhysMonitors = unsafe extern "system" fn(u32, *mut PhysicalMonitor) -> i32;

#[derive(Clone, Copy)]
struct DdcciApi {
    get_num_physical_monitors: GetNumPhysMonitors,
    get_physical_monitors: GetPhysMonitors,
    get_monitor_brightness: GetMonBrightness,
    set_monitor_brightness: SetMonBrightness,
    destroy_physical_monitors: DestroyPhysMonitors,
}

fn load_ddcci_api() -> Option<DdcciApi> {
    static API: OnceLock<Option<DdcciApi>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let module = windows::Win32::System::LibraryLoader::LoadLibraryA(
            windows::core::s!("dxva2.dll"),
        )
        .ok()?;

        let get_num = std::mem::transmute::<*mut std::ffi::c_void, GetNumPhysMonitors>(
            windows::Win32::System::LibraryLoader::GetProcAddress(
                module,
                windows::core::s!("GetNumberOfPhysicalMonitorsFromHMONITOR"),
            )? as *mut std::ffi::c_void,
        );

        let get_phys = std::mem::transmute::<*mut std::ffi::c_void, GetPhysMonitors>(
            windows::Win32::System::LibraryLoader::GetProcAddress(
                module,
                windows::core::s!("GetPhysicalMonitorsFromHMONITOR"),
            )? as *mut std::ffi::c_void,
        );

        let get_bright = std::mem::transmute::<*mut std::ffi::c_void, GetMonBrightness>(
            windows::Win32::System::LibraryLoader::GetProcAddress(
                module,
                windows::core::s!("GetMonitorBrightness"),
            )? as *mut std::ffi::c_void,
        );

        let set_bright = std::mem::transmute::<*mut std::ffi::c_void, SetMonBrightness>(
            windows::Win32::System::LibraryLoader::GetProcAddress(
                module,
                windows::core::s!("SetMonitorBrightness"),
            )? as *mut std::ffi::c_void,
        );

        let destroy = std::mem::transmute::<*mut std::ffi::c_void, DestroyPhysMonitors>(
            windows::Win32::System::LibraryLoader::GetProcAddress(
                module,
                windows::core::s!("DestroyPhysicalMonitors"),
            )? as *mut std::ffi::c_void,
        );

        Some(DdcciApi {
            get_num_physical_monitors: get_num,
            get_physical_monitors: get_phys,
            get_monitor_brightness: get_bright,
            set_monitor_brightness: set_bright,
            destroy_physical_monitors: destroy,
        })
    })
    .as_ref()
    .copied()
}

fn get_brightness_ddcci() -> Option<u32> {
    let api = load_ddcci_api()?;

    unsafe {
        let hdc = windows::Win32::Graphics::Gdi::GetDC(None);
        if hdc.is_invalid() {
            return None;
        }

        let h_monitor = windows::Win32::Graphics::Gdi::MonitorFromWindow(
            windows::Win32::Foundation::HWND(std::ptr::null_mut()),
            windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTOPRIMARY,
        );

        let mut count: u32 = 0;
        if (api.get_num_physical_monitors)(h_monitor.0 as isize, &mut count) == 0 || count == 0 {
            let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
            return None;
        }

        let mut monitors: Vec<PhysicalMonitor> = (0..count)
            .map(|_| PhysicalMonitor {
                h_physical_monitor: 0,
                sz_description: [0u16; 128],
            })
            .collect();

        if (api.get_physical_monitors)(h_monitor.0 as isize, count, monitors.as_mut_ptr()) == 0 {
            let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
            return None;
        }

        let monitor_handle = monitors[0].h_physical_monitor;

        let mut min_b: u32 = 0;
        let mut cur_b: u32 = 0;
        let mut max_b: u32 = 0;

        let result = if (api.get_monitor_brightness)(monitor_handle, &mut min_b, &mut cur_b, &mut max_b) == 0
        {
            None
        } else if max_b > 0 {
            let pct = (cur_b as f64 / max_b as f64 * 100.0).round() as u32;
            Some(pct.min(100))
        } else {
            None
        };

        (api.destroy_physical_monitors)(count, monitors.as_mut_ptr());
        let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
        result
    }
}

fn set_brightness_ddcci(percent: u32) -> bool {
    let api = match load_ddcci_api() {
        Some(a) => a,
        None => return false,
    };

    unsafe {
        let hdc = windows::Win32::Graphics::Gdi::GetDC(None);
        if hdc.is_invalid() {
            return false;
        }

        let h_monitor = windows::Win32::Graphics::Gdi::MonitorFromWindow(
            windows::Win32::Foundation::HWND(std::ptr::null_mut()),
            windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTOPRIMARY,
        );

        let mut count: u32 = 0;
        if (api.get_num_physical_monitors)(h_monitor.0 as isize, &mut count) == 0 || count == 0 {
            let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
            return false;
        }

        let mut monitors: Vec<PhysicalMonitor> = (0..count)
            .map(|_| PhysicalMonitor {
                h_physical_monitor: 0,
                sz_description: [0u16; 128],
            })
            .collect();

        if (api.get_physical_monitors)(h_monitor.0 as isize, count, monitors.as_mut_ptr()) == 0 {
            let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
            return false;
        }

        let monitor_handle = monitors[0].h_physical_monitor;

        let mut min_b: u32 = 0;
        let mut max_b: u32 = 0;
        let result = if (api.get_monitor_brightness)(monitor_handle, &mut min_b, std::ptr::null_mut(), &mut max_b) == 0
        {
            false
        } else if max_b == 0 {
            false
        } else {
            let target = min_b + ((max_b - min_b) * percent / 100);
            (api.set_monitor_brightness)(monitor_handle, target) != 0
        };

        (api.destroy_physical_monitors)(count, monitors.as_mut_ptr());
        let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc);
        result
    }
}

