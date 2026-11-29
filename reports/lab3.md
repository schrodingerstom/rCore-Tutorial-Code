# ch5 实验报告

## 编程作业

- 共实现五个功能，思路如下：
  - `sys_get_time`, `mmap`, `munmap`: 迁移 ch4 中实现的内容（包括 `lazy_map`）使适应 ch5 中管理进程的方式即可；
  - `sys_spawn`: 从指定文件创建当前进程的一个子进程并加入任务管理器中即可，创建进程可以直接调用 `TaskControlBlock::new()`，注意要建立父子关系。
  - `sys_set_priority`: 直接根据 `prio` 设置 `pass` 即可。关于 stride 调度算法：`fetch_task` 时按照优先级选取，执行一个进程之后将优先级加上 `pass`，按照简答题中的方式比较优先级（详见下）。

## 简答作业

stride 算法原理非常简单，但是有一个比较大的问题。例如两个 pass = 10 的进程，使用 8bit 无符号整形储存 stride， p1.stride = 255, p2.stride = 250，在 p2 执行一个时间片后，理论上下一次应该 p1 执行。

- 实际情况是轮到 p1 执行吗？为什么？

  实际没有轮到 p1 执行，因为 p2 执行完之后 p2.stride = 250 + 10 = 260 = 5，由于整型溢出直接比较会在很长一段时间内认为 p2 更小。

我们之前要求进程优先级 >= 2 其实就是为了解决这个问题。可以证明， 在不考虑溢出的情况下 , 在进程优先级全部 >= 2 的情况下，如果严格按照算法执行，那么 STRIDE_MAX – STRIDE_MIN <= BigStride / 2。

- 为什么？尝试简单说明（不要求严格证明）。

  考虑归纳法，一开始的时候显然满足这一条件，每次选取 STRRIDE_MIN 增加 $pass\le BigStride / 2$，则 $\text{STRIDE\_MAX}' \le \text{STRIDE\_MIN} + BigStride / 2, \text{STRIDE\_MIN}' \ge \text{STRIDE\_MIN}$，从而 $\text{STRIDE\_MAX}' - \text{STRIDE\_MIN}' \le BigStride / 2$，该条件始终满足。

  此时可能需要慎重考虑一个新被创建的进程的 Stride 如何设置，如果直接设为 0 则很有可能很长时间内无法被执行到，设为父进程的 Stride 或许是一种想法。

已知以上结论，考虑溢出的情况下，可以为 Stride 设计特别的比较器，让 BinaryHeap<Stride> 的 pop 方法能返回真正最小的 Stride。补全下列代码中的 partial_cmp 函数，假设两个 Stride 永远不会相等。

见 [os/src/task/stride.rs](../os/src/task/stride.rs)

## Honor Code

- 在完成本次实验的过程（含此前学习的过程）中，我曾分别与 **以下各位** 就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：

  > 和 deepseek 关于理解本章内容等问题进行了交流，记录见 [lab3-session.v4.jsonl](./lab3-session.v4.jsonl)。

- 此外，我也参考了 以下资料 ，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：

  > [rCore-Tutorial-Book-v3 3.6.0-alpha.1 文档](https://rcore-os.cn/rCore-Tutorial-Book-v3/chapter5/index.html)

- 我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。 我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。

- 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。 我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。 我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。 我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。