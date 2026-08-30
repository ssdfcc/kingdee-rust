//! 客户端池：并发执行
//!
//! 金蝶云星空的请求默认是同步模式，一个 session 多次访问是同步的。
//! 要实现并发执行，需创建多个携带不同 session 的客户端，
//! 通过本池以「有则取、无则等」的方式分发。
//!
//! 与原库显式 `Get/Put` 不同，本实现采用 RAII 守卫：
//! [`Pool::get`] 返回 [`PoolGuard`]，用完自动归还（drop 时入池），
//! 不会出现忘记归还导致资源耗尽的问题。

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::client::Client;
use crate::error::Result;

/// 客户端池
#[derive(Debug)]
pub struct Pool {
    size: usize,
    sem: Arc<Semaphore>,
    idle: Arc<Mutex<VecDeque<Arc<Client>>>>,
    /// 持有所有客户端引用，防止被提前释放
    clients: Vec<Arc<Client>>,
}

impl Pool {
    /// 创建客户端池
    pub fn new(clients: Vec<Arc<Client>>) -> Self {
        let size = clients.len();
        let mut idle = VecDeque::with_capacity(size);
        idle.extend(clients.iter().cloned());
        Self {
            size,
            sem: Arc::new(Semaphore::new(size)),
            idle: Arc::new(Mutex::new(idle)),
            clients,
        }
    }

    /// 通过回调函数批量创建客户端池
    pub async fn new_by_size<F, Fut>(size: usize, mut get_client: F) -> Result<Self>
    where
        F: FnMut(usize) -> Fut,
        Fut: std::future::Future<Output = Result<Arc<Client>>>,
    {
        let mut clients = Vec::with_capacity(size);
        for i in 0..size {
            clients.push(get_client(i).await?);
        }
        Ok(Self::new(clients))
    }

    /// 池容量
    pub fn size(&self) -> usize {
        self.size
    }

    /// 获取一个空闲客户端
    ///
    /// 池中没有空闲客户端时挂起等待；拿到后可直接使用，
    /// 无需手动归还，守卫 drop 时会自动放回池中。
    pub async fn get(&self) -> PoolGuard {
        let permit = self
            .sem
            .clone()
            .acquire_owned()
            .await
            .expect("pool closed");
        let client = self
            .idle
            .lock()
            .unwrap()
            .pop_front()
            .expect("pool state corrupted: permit granted but no idle client");
        PoolGuard {
            idle: Arc::clone(&self.idle),
            client,
            _permit: permit,
        }
    }

    /// 关闭：停止所有客户端的 session 定时刷新任务
    pub fn close(&self) {
        for c in &self.clients {
            c.close();
        }
    }
}

/// 从池中取出的客户端守卫
///
/// drop 时自动归还客户端到池中并释放信号量。
#[derive(Debug)]
pub struct PoolGuard {
    idle: Arc<Mutex<VecDeque<Arc<Client>>>>,
    client: Arc<Client>,
    /// 持有信号量许可，drop 时自动释放
    _permit: OwnedSemaphorePermit,
}

impl std::ops::Deref for PoolGuard {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}

impl Drop for PoolGuard {
    fn drop(&mut self) {
        self.idle.lock().unwrap().push_back(self.client.clone());
        // _permit 随 drop 释放，信号量自动 +1
    }
}