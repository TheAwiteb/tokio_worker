// A simple example that show you how to setup workers and send messages to them

use tokio_worker::{ManagerError, WorkersManager};

#[derive(Default)]
struct Counter(i32);
struct SayHi;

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
}

impl tokio_worker::Worker for SayHi {
    type WorkerMessage = String;
    type WorkerReply = String;

    fn call<'a>(
        &'a mut self,
        msg: Self::WorkerMessage,
    ) -> std::pin::Pin<Box<dyn Future<Output = Self::WorkerReply> + Send + 'a>> {
        Box::pin(async move { format!("Hi {msg}") })
    }
}

#[tokio::main]
async fn main() -> Result<(), ManagerError> {
    let mut workers_manager = WorkersManager::new();

    workers_manager.add_worker(Counter::default(), 10)?;
    workers_manager.add_worker(SayHi, 10)?;

    let counter_value = workers_manager.send::<Counter>(5).await?;
    assert_eq!(counter_value, 5);
    workers_manager.fire_send::<Counter>(-10).await?;
    workers_manager.fire_send::<Counter>(-5).await?;
    let counter_value = workers_manager.send::<Counter>(0).await?;
    assert_eq!(counter_value, -10);

    let hi_msg = workers_manager.send::<SayHi>("Awiteb".to_owned()).await?;
    assert_eq!(hi_msg, "Hi Awiteb".to_owned());

    workers_manager.stop().await;
    Ok(())
}
