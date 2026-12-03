//! 仅诊断构建使用的当前线程 CPU 时钟，不包含等待或其他线程的工作。
use std::{io, time::Duration};

pub fn thread_cpu_time() -> io::Result<Duration> {
    let mut value = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut value) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Duration::new(value.tv_sec as u64, value.tv_nsec as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_clock_excludes_sleep_and_counts_work() {
        let cpu = thread_cpu_time().unwrap();
        std::thread::sleep(Duration::from_millis(30));
        let sleeping = thread_cpu_time().unwrap() - cpu;
        assert!(sleeping < Duration::from_millis(15));
        let cpu = thread_cpu_time().unwrap();
        let mut value = 1_u64;
        for i in 1..100_000 {
            value = std::hint::black_box(value.wrapping_mul(i).wrapping_add(1));
        }
        assert!(thread_cpu_time().unwrap() > cpu);
        std::hint::black_box(value);
    }
}
