pub use tokio::*;
pub use tokio::sync::mpsc::{Receiver, Sender, channel};

use std::future::Future;
#[cfg(not(target_arch = "wasm32"))]
use std::{cell::RefCell, future::pending, task::{Context, Waker}};

thread_local! {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) static LOCAL_SET: task::LocalSet = task::LocalSet::new();
    #[cfg(not(target_arch = "wasm32"))]
    static LOCAL_TASK_WAKER: RefCell<Option<Waker>> = const { RefCell::new(None) };
}

pub struct RetGuiRuntime {
    #[cfg(not(target_arch = "wasm32"))]
    tokio_runtime: runtime::Runtime,
}

#[derive(Clone)]
pub struct RetGuiRuntimeHandle {
    #[cfg(not(target_arch = "wasm32"))]
    tokio_runtime: runtime::Handle,
}

#[allow(clippy::derivable_impls)]
impl Default for RetGuiRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// A cross-platform runtime for executing asynchronous tasks.
///
/// On non-WASM targets, it uses a Tokio runtime.
/// On WASM targets, it uses `wasm-bindgen-futures` to spawn local tasks.
///
/// To create a GUI that works on all platforms only use the spawn function.
/// For more advanced cases get the underlying runtime and downcast.
impl RetGuiRuntime {
    pub fn new() -> Self {
        cfg_select! {
            target_arch = "wasm32" => Self {},
            _ => Self {
                tokio_runtime: runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .enable_all()
                    .build()
                    .expect("Failed to create Tokio runtime."),
            },
        }
    }

    pub fn handle(&self) -> RetGuiRuntimeHandle {
        cfg_select! {
            target_arch = "wasm32" => RetGuiRuntimeHandle {},
            _ => RetGuiRuntimeHandle {
                tokio_runtime: self.tokio_runtime.handle().clone(),
            },
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_local_task_waker<R>(waker: Waker, run: impl FnOnce() -> R) -> R {
        let previous = LOCAL_TASK_WAKER.replace(Some(waker));
        let _restore = std::mem::DropGuard::new(previous, |previous| {
            LOCAL_TASK_WAKER.replace(previous);
        });
        run()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_local_tasks(&self) {
        let Some(waker) = LOCAL_TASK_WAKER.with_borrow(Clone::clone) else {
            return;
        };
        let _guard = self.tokio_runtime.enter();
        LOCAL_SET.with(|local_set| {
            let mut tasks = std::pin::pin!(local_set.run_until(pending::<()>()));
            let _ = tasks.as_mut().poll(&mut Context::from_waker(&waker));
        });
    }

    pub fn poll_local_tasks_without_waker(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if LOCAL_TASK_WAKER.with_borrow(Option::is_none) {
            self.handle().update_local_set();
        }
    }

    /// Queue an async io bound task to be run on the gui thread.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_local<F>(future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        LOCAL_SET.with(|local_set| {
            local_set.spawn_local(future);
        });
    }

    /// Queue an async io bound task to be run on the gui thread.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn_local<F>(future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future);
    }

    #[allow(dead_code)]
    #[cfg(target_arch = "wasm32")]
    pub fn spawn<F>(future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future)
    }

    #[allow(dead_code)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn<F>(future: F)
    where
        F: Future<Output = ()> + 'static + Send,
    {
        spawn(future);
    }

    pub fn runtime_spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        Self::spawn_local(future);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn borrow_tokio_runtime(&mut self) -> &mut runtime::Runtime {
        &mut self.tokio_runtime
    }

    /// Block on or spawn a future on if blocking is not supported by the runtime.
    #[allow(dead_code)]
    #[cfg(target_arch = "wasm32")]
    pub fn maybe_block_on<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future)
    }

    /// Block on or spawn a future on if blocking is not supported by the runtime.
    #[allow(dead_code)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn maybe_block_on<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        self.tokio_runtime.block_on(future)
    }
}

impl RetGuiRuntimeHandle {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn block_on_local<F: Future>(&self, future: F) -> F::Output {
        let output = LOCAL_SET.with(|local_set| self.tokio_runtime.block_on(local_set.run_until(future)));
        LOCAL_TASK_WAKER.with_borrow(|waker| {
            if let Some(waker) = waker {
                waker.wake_by_ref();
            }
        });
        output
    }

    pub fn update_local_set(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.block_on_local(tokio::task::yield_now());
    }

    #[allow(dead_code)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_current_thread<F>(&self, future: F)
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        LOCAL_SET.with(|ls| ls.spawn_local(future));
    }

    #[allow(dead_code)]
    #[cfg(target_arch = "wasm32")]
    pub fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future)
    }

    #[allow(dead_code)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static + Send,
    {
        self.tokio_runtime.spawn(future);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn borrow_tokio_runtime(&mut self) -> &mut runtime::Handle {
        &mut self.tokio_runtime
    }

    /// Block on or spawn a future on if blocking is not supported by the runtime.
    #[allow(dead_code)]
    #[cfg(target_arch = "wasm32")]
    pub fn maybe_block_on<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future)
    }

    /// Block on or spawn a future on if blocking is not supported by the runtime.
    #[allow(dead_code)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn maybe_block_on<F>(&self, future: F)
    where
        F: Future<Output = ()>,
    {
        self.tokio_runtime.block_on(future)
    }
}
