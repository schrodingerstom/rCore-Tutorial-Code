# ch8 实验报告

## 编程作业

- 迁移 ch6 中内容并完成 1 个系统调用，思路如下：
  - 迁移 ch6 中实现的内容使适应 ch8 中的内容即可，主要需将管理单位调整为线程并将进程与线程进行区分
  - `enable_deadlock_detect`：事实上讲义中描述的做法大有问题。该做法假设一个线程使用完资源后会进行释放，这对 `mutex` 来说并没有很大问题，但对于 `semaphore` 来说问题就大了去了：信号量并不像锁一样一一配对，很有可能由一个线程占有了信号量而由另一个程序释放了信号量，甚至信号量先被释放再被占有，这些情况在测例中均有出现，这就导致讲义中描述的算法会大错特错。

    为了改善这一问题，我考虑了如下算法：首先我们必定不能要求我们的检查算法可以预料一切情况，只要求它在存在一种可能使得资源不会互锁的情况下返回允许对我们来说就已经非常好了。此时，如果一个线程申请的资源当下就可以被分配，那我们一定会允许分配，这是因为这个线程有可能拿到这个资源之后立刻就将其释放掉，于是就回到了之前的状态，那么我们可以由归纳保证这不会导致死锁；而如果一个线程申请的资源无法立刻被分配，我们就需要进行慎重地考虑，注意一个线程在同一时刻只会因为恰好一个资源阻塞（或者轮询），到这个资源的持有者（一个或多个）释放该资源后，总有一些情况使得当前线程可以得到这一资源，从而回到上一种情况；而持有这些资源的线程现在同样可能处于阻塞状态，于是我们又要递归观察阻塞这些线程的资源的持有者；直到我们找到一个没有被阻塞的线程，或者发现无论怎样都会成环；总体上来说，我们需要在图上进行一次搜索。
    ![注意我们只要求可以走出去，而不要求怎么走都不会到达环](lab5.png)
  - 此外，不知为何代码进行了越来越多的嵌套，这实在是令人非常不高兴。不断嵌套的代码不仅写起来非常麻烦，更重要的是难以调试。尤其是多层嵌套往往需要不停地 `exclusive_access`，令代码的表达能力非常受限，且这一函数非常容易出错，稍有不慎就会多次借用，却又几乎没有任何调试信息，完全难以调试。

## 简答作业

在我们的多线程实现中，当主线程 (即 0 号线程) 退出时，视为整个进程退出， 此时需要结束该进程管理的所有线程并回收其资源。 
  - 需要回收的资源有哪些？ 

    首先需要将该进程的子进程全部移交给 0 号进程管理，之后按次序回收线程占用栈空间、trap 上下文空间等，然后回收主线程（进程）占有的地址空间、文件资源等，最后由父进程通过 waitpid 回收占用的内核资源；不过事实上，单就用户资源而言或许不必如此复杂，只需直接回收进程的全部地址空间和文件资源即可。
  - 其他线程的 TaskControlBlock 可能在哪些位置被引用，分别是否需要回收，为什么？

    会在进程的 tasks 列表中被引用，mutex/semaphore 等资源的阻塞队列中被引用，理器的就绪队列中被引用。此处实现中，通过 tasks 引用销毁线程资源，之后 tasks 随进程一通自动销毁；阻塞队列中的引用同样会随着进程销毁而自动销毁；而任务管理器就绪队列中的引用则需要手动销毁。

对比以下两种 Mutex 中的实现，二者有什么区别？这些区别可能会导致什么问题？

```rust
impl Mutex for Mutex1 {
    fn lock(&self) {
        loop {
            let mut mutex_inner = self.inner.exclusive_access();
            if mutex_inner.locked {
                mutex_inner.wait_queue.push_back(current_task().unwrap());
                drop(mutex_inner);
                block_current_and_run_next();
            } else {
                mutex_inner.locked = true;
                break;
            }
        }
    }

    fn unlock(&self) {
        let mut mutex_inner = self.inner.exclusive_access();
        assert!(mutex_inner.locked);
        mutex_inner.locked = false;
        if let Some(waking_task) = mutex_inner.wait_queue.pop_front() {
            add_task(waking_task);
        }
    }
}

impl Mutex for Mutex2 {
    fn lock(&self) {
        let mut mutex_inner = self.inner.exclusive_access();
        if mutex_inner.locked {
            mutex_inner.wait_queue.push_back(current_task().unwrap());
            drop(mutex_inner);
            block_current_and_run_next();
        } else {
            mutex_inner.locked = true;
        }
    }

    fn unlock(&self) {
        let mut mutex_inner = self.inner.exclusive_access();
        assert!(mutex_inner.locked);
        if let Some(waking_task) = mutex_inner.wait_queue.pop_front() {
            add_task(waking_task);
        } else {
            mutex_inner.locked = false;
        }
    }
}
```
  第一种实现的含义是当前线程释放锁之后，从阻塞队列中选取一个放入就绪队列参与调度，它可能会和其它直接进入就绪队列的线程竞争这把锁，所以需要不断循环检查；第二种实现的含义是当前线程释放锁之后，直接将其移交给阻塞队列中的下一个线程，这样由于整个过程在内核中完成，其它线程没有机会进行竞争，故无需反复判断。第一种写法的竞争可能更强，有可能会导致先要求锁的线程迟迟拿不到锁；第二种写法则基本上根据要求锁的顺序来分配锁，可能缺少一些灵活性。

## Honor Code

- 在完成本次实验的过程（含此前学习的过程）中，我曾分别与 **以下各位** 就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：

  > 和 deepseek 关于理解本章内容等问题进行了交流，记录见 [lab5-session.v4.jsonl](./lab5-session.v4.jsonl)。

- 此外，我也参考了 以下资料 ，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：

  > [rCore-Tutorial-Book-v3 3.6.0-alpha.1 文档](https://rcore-os.cn/rCore-Tutorial-Book-v3/chapter6/index.html)

- 我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。 我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。

- 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。 我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。 我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。 我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。