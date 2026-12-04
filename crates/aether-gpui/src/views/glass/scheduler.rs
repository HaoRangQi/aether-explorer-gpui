/// 每窗只保留一个真实 running 和一个轻量 pending。
#[derive(Default, Debug)]
pub(crate) struct LatestOnly {
    pub current: u64,
    pub running: Option<u64>,
    pub pending: Option<u64>,
    pub closed: bool,
}

impl LatestOnly {
    /// ID 由窗口 owner 按 generation 递增分配；入队本身不预留内存。
    pub fn request_with_permit(&mut self, id: u64, permit: bool) -> Option<u64> {
        if self.closed {
            return None;
        }
        self.current = id;
        self.pending = Some(id);
        self.start_pending(permit)
    }

    /// 成功、失败和取消都由真实回调调用；布尔值只表示结果仍属于当前代。
    /// 生产回调先传 false，处理结果与退休，再由窗口 owner 统一准入。
    pub fn complete_with_permit(&mut self, id: u64, permit: bool) -> (bool, Option<u64>) {
        if self.running != Some(id) {
            return (false, None);
        }
        self.running = None;
        let current = !self.closed && self.current == id;
        let next = self.start_pending(permit);
        (current, next)
    }

    /// permit 由窗口可见性、内存 ticket 和 paint 退休状态共同决定。
    pub fn start_pending(&mut self, permit: bool) -> Option<u64> {
        if !permit || self.closed || self.running.is_some() {
            return None;
        }
        let next = self.pending.take();
        self.running = next;
        next
    }

    /// 来源切换只使旧代过期；真实 worker 返回前仍占用 running。
    pub fn invalidate(&mut self, id: u64) {
        if self.closed {
            return;
        }
        self.current = id;
        self.pending = None;
    }

    pub fn close(&mut self) {
        self.closed = true;
        self.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_job_never_commits() {
        let mut queue = LatestOnly::default();
        assert_eq!(queue.request_with_permit(1, true), Some(1));
        assert_eq!(queue.request_with_permit(2, true), None);
        assert_eq!(queue.request_with_permit(3, true), None);
        assert_eq!(queue.complete_with_permit(1, true), (false, Some(3)));
        assert_eq!(queue.complete_with_permit(3, true), (true, None));
    }

    #[test]
    fn close_discards_pending_and_never_commits() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.request_with_permit(2, false);
        queue.close();
        assert!(queue.closed);
        assert_eq!(queue.pending, None);
        assert_eq!(queue.complete_with_permit(1, true), (false, None));
        assert_eq!(queue.request_with_permit(3, true), None);
    }

    #[test]
    fn incorrect_callback_does_not_advance_queue() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.request_with_permit(2, false);
        assert_eq!(queue.complete_with_permit(99, true), (false, None));
        assert_eq!(queue.running, Some(1));
        assert_eq!(queue.pending, Some(2));
    }

    #[test]
    fn permit_keeps_only_latest_without_starting() {
        let mut queue = LatestOnly::default();
        assert_eq!(queue.request_with_permit(1, false), None);
        assert_eq!(queue.request_with_permit(2, false), None);
        assert_eq!(queue.running, None);
        assert_eq!(queue.pending, Some(2));
        assert_eq!(queue.start_pending(true), Some(2));
        assert_eq!(queue.start_pending(true), None);
    }

    #[test]
    fn completion_can_wait_for_paint_retirement() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.request_with_permit(2, false);
        assert_eq!(queue.complete_with_permit(1, false), (false, None));
        assert_eq!(queue.running, None);
        assert_eq!(queue.pending, Some(2));
        assert_eq!(queue.start_pending(false), None);
        assert_eq!(queue.start_pending(true), Some(2));
    }

    #[test]
    fn closed_queue_never_reopens_when_permit_arrives() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, false);
        queue.close();
        assert_eq!(queue.start_pending(true), None);
        assert_eq!(queue.pending, None);
    }

    #[test]
    fn worker_failure_releases_running_before_dispatch() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        // worker 返回 Ok 或 Err 都走同一完成入口，不由结果类型决定释放。
        assert_eq!(queue.complete_with_permit(1, false), (true, None));
        assert_eq!(queue.running, None);
        assert_eq!(queue.request_with_permit(2, false), None);
        assert_eq!(queue.start_pending(true), Some(2));
    }

    #[test]
    fn source_switch_invalidates_results_without_freeing_a_live_worker() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.request_with_permit(2, false);
        queue.invalidate(3);
        assert_eq!(queue.current, 3);
        assert_eq!(queue.pending, None);
        assert_eq!(queue.running, Some(1));
        assert_eq!(queue.start_pending(true), None);

        assert_eq!(queue.request_with_permit(4, true), None);
        assert_eq!(queue.running, Some(1));
        assert_eq!(queue.pending, Some(4));
        assert_eq!(queue.complete_with_permit(1, false), (false, None));
        assert_eq!(queue.running, None);
        assert_eq!(queue.start_pending(true), Some(4));
        assert_eq!(queue.complete_with_permit(4, false), (true, None));
    }

    #[test]
    fn running_queue_retains_only_the_latest_of_a_thousand_requests() {
        let mut queue = LatestOnly::default();
        assert_eq!(queue.request_with_permit(1, true), Some(1));
        for id in 2..=1001 {
            assert_eq!(queue.request_with_permit(id, true), None);
            assert_eq!(queue.running, Some(1));
            assert_eq!(queue.pending, Some(id));
        }
        assert_eq!(queue.current, 1001);
        assert_eq!(queue.complete_with_permit(1, false), (false, None));
        assert_eq!(queue.start_pending(true), Some(1001));
    }

    #[test]
    fn duplicate_callback_cannot_release_the_next_worker() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.request_with_permit(2, false);
        assert_eq!(queue.complete_with_permit(1, false), (false, None));
        assert_eq!(queue.start_pending(true), Some(2));
        assert_eq!(queue.complete_with_permit(1, true), (false, None));
        assert_eq!(queue.running, Some(2));
    }

    #[test]
    fn close_keeps_running_until_the_real_callback() {
        let mut queue = LatestOnly::default();
        queue.request_with_permit(1, true);
        queue.close();
        queue.invalidate(2);
        assert_eq!(queue.running, Some(1));
        assert_eq!(queue.complete_with_permit(1, false), (false, None));
        assert_eq!(queue.running, None);
    }
}
