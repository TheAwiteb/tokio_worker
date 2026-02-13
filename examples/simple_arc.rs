// A simple example that show you how to setup workers and send messages to them
// in maltiple threads.

use std::{sync::Arc, time::Duration};

use tokio_worker::{ManagerError, WorkersManager};

#[derive(Default)]
struct Counter(i32);

impl tokio_worker::Worker for Counter {
    type WorkerMessage = i32;
    type WorkerReply = i32;

    fn call<'a>(
        &'a mut self,
        msg: Self::WorkerMessage,
    ) -> std::pin::Pin<Box<dyn Future<Output = Self::WorkerReply> + Send + 'a>> {
        Box::pin(async move {
            self.0 = self.0.saturating_add(msg);
            self.0
        })
    }

    fn on_stop<'a>(&'a mut self) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            println!("Stop with sum of `{}`", self.0);
        })
    }
}

#[tokio::main]
async fn main() -> Result<(), ManagerError> {
    let mut workers_manager = WorkersManager::new();

    workers_manager.add_worker(Counter::default(), 256)?;
    let mut workers_manager_arc = Arc::new(workers_manager);

    let n = 100;
    for i in 1..=n {
        let thread_manager = Arc::clone(&workers_manager_arc);
        tokio::spawn(async move { thread_manager.fire_send::<Counter>(i).await.unwrap() });
    }

    let n2 = 50;
    for i in 1..=n2 {
        let thread_manager = Arc::clone(&workers_manager_arc);
        tokio::spawn(async move {
            thread_manager.fire_send::<Counter>(-i).await.unwrap();
            tokio::time::sleep(Duration::from_micros(i as u64 * 1500)).await;
        });
    }

    // Wait for all threads ARCs to drop
    let workers_manager = loop {
        match Arc::try_unwrap(workers_manager_arc) {
            Ok(manager) => break manager,
            Err(arc) => {
                println!("There is {} ARCs", Arc::strong_count(&arc));
                workers_manager_arc = arc;
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    };

    let sum = ((n * (n + 1)) / 2) - ((n2 * (n2 + 1)) / 2);
    let counter_sum = workers_manager.send::<Counter>(0).await?;
    assert_eq!(sum, counter_sum);

    workers_manager.stop().await;
    Ok(())
}
