//! From the message loop of Windows, where GPUI must not be used, to a task of GPUI.

use std::{
    collections::VecDeque,
    future::poll_fn,
    sync::{Arc, Mutex, PoisonError},
    task::{Poll, Waker},
};

struct Waiting<T> {
    items: VecDeque<T>,
    waker: Option<Waker>,
}

pub struct Mailbox<T>(Arc<Mutex<Waiting<T>>>);

impl<T> Clone for Mailbox<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Default for Mailbox<T> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Waiting {
            items: VecDeque::new(),
            waker: None,
        })))
    }
}

impl<T> Mailbox<T> {
    pub fn send(&self, item: T) {
        let waker = {
            let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            waiting.items.push_back(item);
            waiting.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Waits without looking again and again. For one task only.
    pub async fn next(&self) -> T {
        poll_fn(|cx| {
            let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(item) = waiting.items.pop_front() {
                return Poll::Ready(item);
            }
            waiting.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}
