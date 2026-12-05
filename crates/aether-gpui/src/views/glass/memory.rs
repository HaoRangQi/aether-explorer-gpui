//! 每窗自有 CPU 容量账本；ticket 必须与实际驻留资源同寿命。
use std::sync::{Arc, Mutex};

pub(crate) const WINDOW_CPU_LIMIT: usize = 128 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MemoryUsage {
    pub bytes: usize,
    pub peak: usize,
    pub reservations: usize,
    pub attempts: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct MemoryLedger {
    inner: Arc<Mutex<MemoryUsage>>,
    limit: usize,
}

impl MemoryLedger {
    pub fn new(limit: usize) -> Self {
        Self {
            inner: Arc::default(),
            limit,
        }
    }
    #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
    pub fn usage(&self) -> MemoryUsage {
        *self.inner.lock().expect("Memory ledger poisoned")
    }
    pub fn try_reserve(&self, bytes: usize) -> Option<Reservation> {
        let mut usage = self.inner.lock().expect("Memory ledger poisoned");
        usage.attempts += 1;
        let total = usage.bytes.checked_add(bytes)?;
        if total > self.limit {
            return None;
        }
        usage.bytes = total;
        usage.peak = usage.peak.max(total);
        usage.reservations += 1;
        Some(Reservation {
            ledger: self.clone(),
            bytes,
        })
    }
}

#[derive(Debug)]
pub(crate) struct Reservation {
    ledger: MemoryLedger,
    bytes: usize,
}

impl Reservation {
    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn split(&mut self, bytes: usize) -> Option<Self> {
        self.bytes = self.bytes.checked_sub(bytes)?;
        self.ledger
            .inner
            .lock()
            .expect("Memory ledger poisoned")
            .reservations += 1;
        Some(Self {
            ledger: self.ledger.clone(),
            bytes,
        })
    }
    pub fn shrink_to(&mut self, bytes: usize) -> bool {
        let Some(released) = self.bytes.checked_sub(bytes) else {
            return false;
        };
        self.ledger
            .inner
            .lock()
            .expect("Memory ledger poisoned")
            .bytes -= released;
        self.bytes = bytes;
        true
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut usage = self.ledger.inner.lock().expect("Memory ledger poisoned");
        usage.bytes -= self.bytes;
        usage.reservations -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservation_accepts_exact_limit_and_rejects_one_byte_less_and_overflow() {
        let ledger = MemoryLedger::new(128);
        let ticket = ledger.try_reserve(128).expect("exact budget must fit");
        assert_eq!(ledger.usage().bytes, 128);
        assert!(ledger.try_reserve(1).is_none());
        assert!(ledger.try_reserve(usize::MAX).is_none());
        assert_eq!(ledger.usage().bytes, 128);
        drop(ticket);
        assert_eq!(ledger.usage().bytes, 0);
        assert!(MemoryLedger::new(127).try_reserve(128).is_none());
    }

    #[test]
    fn split_and_shrink_return_only_capacity_whose_owner_has_dropped() {
        let ledger = MemoryLedger::new(100);
        let mut stage = ledger.try_reserve(100).expect("stage ticket");
        let resident = Arc::new(stage.split(40).expect("resident partition"));
        let worker = resident.clone();
        assert_eq!(stage.bytes(), 60);
        assert!(stage.split(61).is_none());
        assert!(!stage.shrink_to(61));
        assert!(stage.shrink_to(10));
        assert_eq!(ledger.usage().bytes, 50);
        drop(stage);
        drop(resident);
        assert_eq!(ledger.usage().bytes, 40);
        drop(worker);
        assert_eq!((ledger.usage().bytes, ledger.usage().reservations), (0, 0));
        assert_eq!(ledger.usage().peak, 100);
    }
}
