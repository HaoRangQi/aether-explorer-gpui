//! Current-thread CPU clock for opt-in UI profiling builds.
use std::{io, time::Duration};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::Threading::{GetCurrentThread, GetThreadTimes},
};

pub fn thread_cpu_time() -> io::Result<Duration> {
    let (mut creation, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    if unsafe {
        GetThreadTimes(
            GetCurrentThread(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }

    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    let ticks = ticks(kernel).saturating_add(ticks(user));
    Ok(Duration::new(
        ticks / 10_000_000,
        ((ticks % 10_000_000) * 100) as u32,
    ))
}

#[cfg(test)]
mod tests {
    use super::thread_cpu_time;
    use std::time::Duration;

    #[test]
    fn thread_clock_excludes_sleep_and_counts_work() {
        let cpu = thread_cpu_time().unwrap();
        std::thread::sleep(Duration::from_millis(30));
        assert!(thread_cpu_time().unwrap() - cpu < Duration::from_millis(15));

        let cpu = thread_cpu_time().unwrap();
        let mut value = 1_u64;
        for index in 1..100_000 {
            value = std::hint::black_box(value.wrapping_mul(index).wrapping_add(1));
        }
        assert!(thread_cpu_time().unwrap() > cpu);
        std::hint::black_box(value);
    }
}
