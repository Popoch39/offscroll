use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Native wgpu futures only need to be polled again: nothing here waits on another task.
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        std::thread::yield_now();
    }
}
