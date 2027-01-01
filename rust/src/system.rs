use std::io;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemSnapshot {
    pub cpu_load_percent: f64,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
}

#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug)]
struct CpuTimes {
    idle: u64,
    kernel: u64,
    user: u64,
}

#[cfg(any(windows, test))]
fn cpu_load(before: CpuTimes, after: CpuTimes) -> Option<f64> {
    // GetSystemTimes includes idle time in the kernel count.
    let idle = after.idle.checked_sub(before.idle)?;
    let kernel = after.kernel.checked_sub(before.kernel)?;
    let user = after.user.checked_sub(before.user)?;
    let total = kernel.checked_add(user)?;
    let busy = kernel.checked_sub(idle)?.checked_add(user)?;
    (total != 0).then(|| busy as f64 * 100.0 / total as f64)
}

#[cfg(windows)]
pub fn sample() -> io::Result<SystemSnapshot> {
    use std::time::Duration;

    let before = windows::cpu_times()?;
    std::thread::sleep(Duration::from_millis(250));
    let after = windows::cpu_times()?;
    let cpu_load_percent = cpu_load(before, after)
        .ok_or_else(|| io::Error::other("invalid Windows CPU counters"))?;
    let (ram_used_bytes, ram_total_bytes) = windows::physical_memory()?;
    Ok(SystemSnapshot { cpu_load_percent, ram_used_bytes, ram_total_bytes })
}

#[cfg(not(windows))]
pub fn sample() -> io::Result<SystemSnapshot> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "system sampling requires Windows"))
}

#[cfg(windows)]
mod windows {
    use super::CpuTimes;
    use std::io;

    #[derive(Default)]
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn ticks(&self) -> u64 {
            (u64::from(self.high) << 32) | u64::from(self.low)
        }
    }

    #[derive(Default)]
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }

    pub(super) fn cpu_times() -> io::Result<CpuTimes> {
        let mut idle = FileTime::default();
        let mut kernel = FileTime::default();
        let mut user = FileTime::default();
        // All three pointers refer to initialized, writable FILETIME values.
        if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(CpuTimes { idle: idle.ticks(), kernel: kernel.ticks(), user: user.ticks() })
    }

    pub(super) fn physical_memory() -> io::Result<(u64, u64)> {
        let mut status = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            ..MemoryStatusEx::default()
        };
        // The buffer has the MEMORYSTATUSEX layout and its length is initialized.
        if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let used = status.total_phys.checked_sub(status.avail_phys)
            .ok_or_else(|| io::Error::other("invalid Windows physical memory counters"))?;
        Ok((used, status.total_phys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtracts_idle_ticks_from_kernel_ticks() {
        let before = CpuTimes { idle: 100, kernel: 300, user: 200 };
        let after = CpuTimes { idle: 150, kernel: 375, user: 225 };
        assert_eq!(cpu_load(before, after), Some(50.0));
    }

    #[test]
    fn rejects_reset_stalled_and_inconsistent_counters() {
        let before = CpuTimes { idle: 100, kernel: 300, user: 200 };
        assert_eq!(cpu_load(before, before), None);
        assert_eq!(cpu_load(before, CpuTimes { user: 199, ..before }), None);
        assert_eq!(cpu_load(before, CpuTimes { idle: 101, ..before }), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_reports_live_cpu_and_ram() {
        let snapshot = sample().unwrap();
        assert!((0.0..=100.0).contains(&snapshot.cpu_load_percent));
        assert!(snapshot.ram_total_bytes > 0);
        assert!(snapshot.ram_used_bytes <= snapshot.ram_total_bytes);
    }
}
