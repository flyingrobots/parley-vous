//! A `Run` can move to, and be shared with, another thread whether or not it projects its history
//! stream: the stored transform keeps `Send` and `Sync` (`CodeRabbit` on PR #391).

fn send_and_sync<T: Send + Sync>() {}

#[test]
fn a_run_is_send_and_sync() {
    send_and_sync::<parley_vous_core::write::Run>();
}
