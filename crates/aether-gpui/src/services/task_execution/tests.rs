use super::*;
use aether_core::transfer::TransferManager;
use std::{
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::Duration,
};
use tokio::sync::{Semaphore, broadcast};

#[tokio::test]
async fn queued_cancellation_does_not_wait_for_blocked_disk_or_call_work() {
    let tasks = Arc::new(TransferManager::new());
    let slots = Arc::new(Semaphore::new(1));
    let held = slots.clone().acquire_owned().await.unwrap();
    let cancel = CancelToken::new();
    tasks.register("queued", "Copy", cancel.clone());
    let called = Arc::new(AtomicBool::new(false));
    let observed = called.clone();
    let (events, _) = broadcast::channel(8);
    let running = tokio::spawn(execute_queued(
        tasks.clone(),
        slots,
        events,
        "queued".into(),
        cancel,
        move |_| {
            called.store(true, Ordering::SeqCst);
            unreachable!()
        },
    ));
    tasks.cancel("queued").unwrap();
    let result = tokio::time::timeout(Duration::from_secs(1), running)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
    assert!(!observed.load(Ordering::SeqCst));
    drop(held);
}

#[tokio::test]
async fn accepted_io_interruption_is_not_repeated_during_cleanup() {
    let cancel = CancelToken::new();
    cancel.cancel();
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = calls.clone();
    let (send, receive) = tokio::sync::oneshot::channel();
    let (accepted, wait_accepted) = tokio::sync::oneshot::channel();
    let mut accepted = Some(accepted);
    let running = tokio::spawn(wait_for_worker(
        receive,
        cancel,
        Some(Duration::from_millis(5)),
        move || {
            let call = calls.fetch_add(1, Ordering::SeqCst);
            if call == 0 {
                return Ok(false);
            }
            if let Some(accepted) = accepted.take() {
                accepted.send(()).unwrap();
            }
            Ok(true)
        },
    ));
    tokio::time::timeout(Duration::from_secs(1), wait_accepted)
        .await
        .unwrap()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert!(!running.is_finished(), "cleanup has not returned yet");
    let calls_before_cleanup = observed.load(Ordering::SeqCst);
    send.send(Ok(OperationResult {
        operation_id: "cleanup".into(),
        state: TaskState::Cancelled,
        effects: vec![],
        warnings: vec![],
    }))
    .unwrap();
    assert_eq!(running.await.unwrap().unwrap().state, TaskState::Cancelled);
    assert_eq!(
        calls_before_cleanup, 2,
        "only retry until I/O cancellation is accepted"
    );
}

#[tokio::test]
async fn stopping_keeps_execution_slot_until_cleanup_finishes() {
    let tasks = Arc::new(TransferManager::new());
    let slots = Arc::new(Semaphore::new(1));
    let cancel = CancelToken::new();
    tasks.register("running", "Copy", cancel.clone());
    let (started, wait_started) = tokio::sync::oneshot::channel();
    let (release, wait_release) = std::sync::mpsc::channel();
    let (events, _) = broadcast::channel(8);
    let running = tokio::spawn(execute_queued(
        tasks.clone(),
        slots.clone(),
        events,
        "running".into(),
        cancel,
        move |context| {
            started.send(()).unwrap();
            wait_release.recv_timeout(Duration::from_secs(3)).unwrap();
            assert!(context.cancel.is_cancelled());
            Ok(OperationResult {
                operation_id: "running".into(),
                state: TaskState::Cancelled,
                effects: vec![],
                warnings: vec![],
            })
        },
    ));
    wait_started.await.unwrap();
    tasks.cancel("running").unwrap();
    tokio::task::yield_now().await;
    assert_eq!(slots.available_permits(), 0);
    assert_eq!(tasks.task("running").unwrap().state, TaskState::Cancelling);
    assert!(!running.is_finished());
    release.send(()).unwrap();
    let result = tokio::time::timeout(Duration::from_secs(1), running)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    tasks.finish("running", result);
    assert_eq!(slots.available_permits(), 1);
    assert_eq!(tasks.task("running").unwrap().state, TaskState::Cancelled);
}

#[tokio::test]
async fn failed_io_interruption_waits_for_cleanup_and_preserves_the_warning() {
    let cancel = CancelToken::new();
    cancel.cancel();
    let (send, receive) = tokio::sync::oneshot::channel();
    let (attempted, wait_attempted) = tokio::sync::oneshot::channel();
    let mut attempted = Some(attempted);
    let running = tokio::spawn(wait_for_worker(
        receive,
        cancel,
        Some(Duration::from_millis(5)),
        move || {
            attempted
                .take()
                .expect("failed interruption must not loop")
                .send(())
                .unwrap();
            Err(AppError::internal("I/O cancellation unavailable"))
        },
    ));
    tokio::time::timeout(Duration::from_secs(1), wait_attempted)
        .await
        .unwrap()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!running.is_finished());
    send.send(Ok(OperationResult {
        operation_id: "cleanup".into(),
        state: TaskState::Cancelled,
        effects: vec![],
        warnings: vec![],
    }))
    .unwrap();
    let result = running.await.unwrap().unwrap();
    assert_eq!(result.state, TaskState::Cancelled);
    assert_eq!(result.warnings.len(), 1);
}
