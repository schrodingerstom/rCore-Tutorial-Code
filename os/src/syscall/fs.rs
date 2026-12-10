//! File and filesystem-related syscalls

use crate::fs::{make_pipe, open_file, OpenFlags, Stat};
use crate::mm::{translated_byte_buffer, translated_refmut, translated_str, UserBuffer};
use crate::task::{current_process, current_task, current_user_token};
use alloc::sync::Arc;
/// write syscall

use crate::fs::{link, unlink, check_clear};
use crate::mm::{
    translated_str_user, translated_byte_buffer_user, 
    PTEFlags
};

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    trace!(
        "kernel:pid[{}] sys_write",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let token = current_user_token();
    let process = current_process();
    let inner = process.inner_exclusive_access();
    if fd >= inner.fd_table.len() {
        return -1;
    }
    if let Some(file) = &inner.fd_table[fd] {
        if !file.writable() {
            return -1;
        }
        let file = file.clone();
        // release current task TCB manually to avoid multi-borrow
        drop(inner);
        file.write(UserBuffer::new(translated_byte_buffer(token, buf, len))) as isize
    } else {
        -1
    }
}
/// read syscall
pub fn sys_read(fd: usize, buf: *const u8, len: usize) -> isize {
    trace!(
        "kernel:pid[{}] sys_read",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let token = current_user_token();
    let process = current_process();
    let inner = process.inner_exclusive_access();
    if fd >= inner.fd_table.len() {
        return -1;
    }
    if let Some(file) = &inner.fd_table[fd] {
        let file = file.clone();
        if !file.readable() {
            return -1;
        }
        // release current task TCB manually to avoid multi-borrow
        drop(inner);
        trace!("kernel: sys_read .. file.read");
        file.read(UserBuffer::new(translated_byte_buffer(token, buf, len))) as isize
    } else {
        -1
    }
}
/// open sys
pub fn sys_open(path: *const u8, flags: u32) -> isize {
    trace!(
        "kernel:pid[{}] sys_open",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let process = current_process();
    let token = current_user_token();
    let path = translated_str(token, path);
    if let Some(inode) = open_file(path.as_str(), OpenFlags::from_bits(flags).unwrap()) {
        let mut inner = process.inner_exclusive_access();
        let fd = inner.alloc_fd();
        inner.fd_table[fd] = Some(inode);
        fd as isize
    } else {
        -1
    }
}
/// close syscall
pub fn sys_close(fd: usize) -> isize {
    trace!(
        "kernel:pid[{}] sys_close",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let process = current_process();
    let mut inner = process.inner_exclusive_access();
    if fd >= inner.fd_table.len() {
        return -1;
    }
    if inner.fd_table[fd].is_none() {
        return -1;
    }
    inner.fd_table[fd].take();
    0
}
/// pipe syscall
pub fn sys_pipe(pipe: *mut usize) -> isize {
    trace!(
        "kernel:pid[{}] sys_pipe",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let process = current_process();
    let token = current_user_token();
    let mut inner = process.inner_exclusive_access();
    let (pipe_read, pipe_write) = make_pipe();
    let read_fd = inner.alloc_fd();
    inner.fd_table[read_fd] = Some(pipe_read);
    let write_fd = inner.alloc_fd();
    inner.fd_table[write_fd] = Some(pipe_write);
    *translated_refmut(token, pipe) = read_fd;
    *translated_refmut(token, unsafe { pipe.add(1) }) = write_fd;
    0
}
/// dup syscall
pub fn sys_dup(fd: usize) -> isize {
    trace!(
        "kernel:pid[{}] sys_dup",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let process = current_process();
    let mut inner = process.inner_exclusive_access();
    if fd >= inner.fd_table.len() {
        return -1;
    }
    if inner.fd_table[fd].is_none() {
        return -1;
    }
    let new_fd = inner.alloc_fd();
    inner.fd_table[new_fd] = Some(Arc::clone(inner.fd_table[fd].as_ref().unwrap()));
    new_fd as isize
}

/// get fstat
pub fn sys_fstat(_fd: usize, _st: *mut Stat) -> isize {
    trace!("kernel:pid[{}]", current_task().unwrap().process.upgrade().unwrap().getpid());
    let task = current_task().unwrap();
    let binding = task.process.upgrade();
    let binding = binding.as_ref().unwrap().inner_exclusive_access();
    if _fd >= binding.fd_table.len() {
        return -1;
    }
    let stat = binding.fd_table[_fd].as_ref();
    if stat.is_none() {
        return -1;
    }
    let stat = stat.unwrap().stat();
    drop(binding);
    const BYTELEN: usize = core::mem::size_of::<usize>() / core::mem::size_of::<u8>();
    const STATLEN: usize = core::mem::size_of::<Stat>() / core::mem::size_of::<u8>();
    let mut info = [0u8; STATLEN];
    info[0..BYTELEN].copy_from_slice(&stat.dev.to_ne_bytes());
    info[BYTELEN..BYTELEN * 2].copy_from_slice(&stat.ino.to_ne_bytes());
    info[BYTELEN * 2..BYTELEN * 2 + 4].copy_from_slice(&stat.mode.bits().to_ne_bytes());
    info[BYTELEN * 2 + 4..BYTELEN * 2 + 8].copy_from_slice(&stat.nlink.to_ne_bytes());
    for i in 0..7 {
        info[BYTELEN * (3 + i)..BYTELEN * (4 + i)].copy_from_slice(&(0u64).to_ne_bytes());
    }

    let token = current_user_token();
    if let Some(target) = translated_byte_buffer_user(token,
                                                    _st as *const u8,
                                                    STATLEN,
                                                    PTEFlags::W) {
        let mut start = 0;
        for seg in target {
            seg.copy_from_slice(&info[start..start + seg.len()]);
            start = start + seg.len();
        }
        0
    } else {
        -1
    }
}

/// linkat: the new_name to what old_name points
pub fn sys_linkat(_old_name: *const u8, _new_name: *const u8) -> isize {
    trace!("kernel:pid[{}] sys_linkat", current_task().unwrap().process.upgrade().unwrap().getpid());
    let token = current_user_token();
    let old_name = translated_str_user(token, _old_name, PTEFlags::R);
    let new_name = translated_str_user(token, _new_name, PTEFlags::R);
    if old_name.is_none() || new_name.is_none() {
        return -1;
    }
    let old_name = old_name.unwrap();
    let new_name = new_name.unwrap();
    if old_name == new_name {
        return -1;
    }
    if let Some(inode) = open_file(old_name.as_str(), OpenFlags::empty()) {
        link(&new_name, &inode)
    } else {
        -1
    }
}

/// unlinkat: unlink a name from the inode
pub fn sys_unlinkat(_name: *const u8) -> isize {
    trace!(
        "kernel:pid[{}] sys_unlinkat NOT IMPLEMENTED",
        current_task().unwrap().process.upgrade().unwrap().getpid()
    );
    let token = current_user_token();
    let name = translated_str_user(token, _name, PTEFlags::R);
    if name.is_none() {
        return -1;
    }
    let name = name.unwrap();
    if let Some(inode) = open_file(name.as_str(), OpenFlags::empty()) {
        unlink(&name, &inode);
        check_clear(&inode);
        0
    } else {
        -1
    }
}
