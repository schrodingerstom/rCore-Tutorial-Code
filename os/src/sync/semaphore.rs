//! Semaphore

use crate::sync::UPSafeCell;
use crate::task::{block_current_and_run_next, current_task, wakeup_task, TaskControlBlock};
use alloc::{vec::Vec, collections::VecDeque, sync::Arc};

/// semaphore structure
pub struct Semaphore {
    /// semaphore inner
    pub inner: UPSafeCell<SemaphoreInner>,
}

pub struct SemaphoreInner {
    pub count: isize,
    pub wait_queue: VecDeque<Arc<TaskControlBlock>>,
    pub hold_queue: Vec<Arc<TaskControlBlock>>,
}

impl Semaphore {
    /// Create a new semaphore
    pub fn new(res_count: usize) -> Self {
        trace!("kernel: Semaphore::new");
        Self {
            inner: unsafe {
                UPSafeCell::new(SemaphoreInner {
                    count: res_count as isize,
                    wait_queue: VecDeque::new(),
                    hold_queue: Vec::new(),
                })
            },
        }
    }

    /// up operation of semaphore
    pub fn up(&self, _id: usize) {
        trace!("kernel: Semaphore::up");
        debug!("up: id = {:?}", _id);
        let tid = current_task().unwrap().get_tid();
        let index = self.inner.exclusive_access().hold_queue
                                        .iter().position(|x| x.get_tid() == tid);

        if index.is_some() {
            let index = index.unwrap();
            self.inner.exclusive_access().hold_queue.swap_remove(index);
        }
        let mut inner = self.inner.exclusive_access();
        inner.count += 1;
        if inner.count <= 0 {
            if let Some(task) = inner.wait_queue.pop_front() {
                self.inner.exclusive_access().hold_queue.push(current_task().unwrap());
                task.inner_exclusive_access().blocked_semaphore = None;
                wakeup_task(task);
            }
        }
    }

    /// down operation of semaphore
    pub fn down(&self, id: usize) {
        trace!("kernel: Semaphore::down");
        debug!("down: id = {:?}", id);
        let mut inner = self.inner.exclusive_access();
        inner.count -= 1;
        if inner.count < 0 {
            inner.wait_queue.push_back(current_task().unwrap());
            current_task().unwrap().inner_exclusive_access().blocked_semaphore = Some(id);
            drop(inner);
            block_current_and_run_next();
        } else {
            self.inner.exclusive_access().hold_queue.push(current_task().unwrap());
        }
    }

    /// those who are holding the resource
    pub fn holder(&self) -> Vec<Arc<TaskControlBlock>> {
        self.inner.exclusive_access().hold_queue.clone()
    }
}
