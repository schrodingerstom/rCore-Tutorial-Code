//! Mutex (spin-like and blocking(sleep))

use super::UPSafeCell;
use crate::task::TaskControlBlock;
use crate::task::{block_current_and_run_next, suspend_current_and_run_next};
use crate::task::{current_task, wakeup_task};
use alloc::{vec::Vec, collections::VecDeque, sync::Arc};

/// Mutex trait
pub trait Mutex: Sync + Send {
    /// Lock the mutex
    fn lock(&self, id: usize);
    /// Unlock the mutex
    fn unlock(&self, id: usize);
    /// those holding the resource
    fn holder(&self) -> Vec<Arc<TaskControlBlock>>;
    /// if can be direct get
    fn spare(&self) -> bool;
    /// bad exit scheme
    fn erase_holder(&self, tid: usize) -> bool;
}

/// Spinlock Mutex struct
pub struct MutexSpin {
    inner: UPSafeCell<MutexSpinInner>,
}

pub struct MutexSpinInner {
    locked: bool,
    hold_queue: Vec<Arc<TaskControlBlock>>,
}

impl MutexSpin {
    /// Create a new spinlock mutex
    pub fn new() -> Self {
        Self {
            inner: unsafe {
                UPSafeCell::new(MutexSpinInner{
                    locked: false,
                    hold_queue: Vec::new(),
                })
            },
        }
    }
}

impl Mutex for MutexSpin {
    /// Lock the spinlock mutex
    fn lock(&self, id: usize) {
        trace!("kernel: MutexSpin::lock");
        loop {
            let mut mutex_inner = self.inner.exclusive_access();
            if mutex_inner.locked {
                drop(mutex_inner);
                current_task().unwrap().inner_exclusive_access().blocked_mutex = Some(id);
                suspend_current_and_run_next();
                continue;
            } else {
                mutex_inner.locked = true;
                current_task().unwrap().inner_exclusive_access().blocked_mutex = None;
                mutex_inner.hold_queue.push(current_task().unwrap());
                return;
            }
        }
    }

    fn unlock(&self, _id: usize) {
        trace!("kernel: MutexSpin::unlock");
        let mut mutex_inner = self.inner.exclusive_access();
        mutex_inner.locked = false;
        let tid = current_task().unwrap().get_tid();
        let index = mutex_inner.hold_queue.iter().position(|x| x.get_tid() == tid);
        assert_eq!(index.is_some(), true);
        let index = index.unwrap();
        mutex_inner.hold_queue.swap_remove(index);
    }

    fn holder(&self) -> Vec<Arc<TaskControlBlock>> {
        self.inner.exclusive_access().hold_queue.clone()
    }

    fn spare(&self) -> bool {
        !self.inner.exclusive_access().locked
    }
    fn erase_holder(&self, tid: usize) -> bool {
        let mut mutex_inner = self.inner.exclusive_access();
        let index = mutex_inner.hold_queue.iter().position(|x| x.get_tid() == tid);
        if index.is_some() {
            let index = index.unwrap();
            mutex_inner.hold_queue.swap_remove(index);
            true
        } else {
            false
        }
    }
}

/// Blocking Mutex struct
pub struct MutexBlocking {
    inner: UPSafeCell<MutexBlockingInner>,
}

pub struct MutexBlockingInner {
    locked: bool,
    wait_queue: VecDeque<Arc<TaskControlBlock>>,
    hold_queue: Vec<Arc<TaskControlBlock>>,
}

impl MutexBlocking {
    /// Create a new blocking mutex
    pub fn new() -> Self {
        trace!("kernel: MutexBlocking::new");
        Self {
            inner: unsafe {
                UPSafeCell::new(MutexBlockingInner {
                    locked: false,
                    wait_queue: VecDeque::new(),
                    hold_queue: Vec::new(),
                })
            },
        }
    }
}

impl Mutex for MutexBlocking {
    /// lock the blocking mutex
    fn lock(&self, id: usize) {
        trace!("kernel: MutexBlocking::lock");
        let mut mutex_inner = self.inner.exclusive_access();
        if mutex_inner.locked {
            mutex_inner.wait_queue.push_back(current_task().unwrap());
            current_task().unwrap().inner_exclusive_access().blocked_mutex = Some(id);
            drop(mutex_inner);
            block_current_and_run_next();
        } else {
            current_task().unwrap().inner_exclusive_access().blocked_mutex = None;
            mutex_inner.hold_queue.push(current_task().unwrap());
            mutex_inner.locked = true;
        }
    }

    /// unlock the blocking mutex
    fn unlock(&self, _id: usize) {
        trace!("kernel: MutexBlocking::unlock");
        let tid = current_task().unwrap().get_tid();
        let mut mutex_inner = self.inner.exclusive_access();
        let index = mutex_inner.hold_queue.iter().position(|x| x.get_tid() == tid);
        assert!(index.is_some());
        let index = index.unwrap();
        mutex_inner.hold_queue.swap_remove(index);
        assert!(mutex_inner.locked);
        if let Some(waking_task) = mutex_inner.wait_queue.pop_front() {
            waking_task.inner_exclusive_access().blocked_mutex = None;
            mutex_inner.hold_queue.push(waking_task.clone());
            drop(mutex_inner);
            wakeup_task(waking_task);
        } else {
            mutex_inner.locked = false;
        }
    }

    fn holder(&self) -> Vec<Arc<TaskControlBlock>> {
        self.inner.exclusive_access().hold_queue.clone()
    }
    fn spare(&self) -> bool {
        !self.inner.exclusive_access().locked
    }
    fn erase_holder(&self, tid: usize) -> bool {
        let mut mutex_inner = self.inner.exclusive_access();
        let index = mutex_inner.hold_queue.iter().position(|x| x.get_tid() == tid);
        if index.is_some() {
            let index = index.unwrap();
            mutex_inner.hold_queue.swap_remove(index);
            true
        } else {
            false
        }
    }
}
