// Copyright (c) 2026, Awiteb <a@4rs.nl>
//
// tokio_worker - Asynchronous, message-driven workers for Tokio applications
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};

use crate::{ReplySender, Worker, WorkerRunner};

/// Sender to send the work
type WorkSender<W: Worker> = mpsc::Sender<(W::WorkerMessage, ReplySender<W>)>;

/// Possible errors encountered while managing workers.
#[derive(Debug)]
pub enum ManagerError {
    /// A worker with the same ID already exists.
    WorkerIdDuplicate,
    /// No worker found with the given ID.
    WorkerNotFound,
    /// The channel to the worker is closed.
    ChannelClosed,
    /// The reply sender was dropped before sending a response.
    ReplySenderDropped,
}

/// Coordinates worker threads and their communication channels.
pub struct WorkersManager {
    /// Handles for joining worker threads.
    join_handles: Vec<JoinHandle<()>>,
    /// Maps worker types to their communication senders. Each worker must have
    /// a unique combination of message and reply types.
    workers:      HashMap<TypeId, Box<dyn Any + Sync + Send + 'static>>,
}

impl WorkersManager {
    /// Construct a new workers manager
    pub fn new() -> Self {
        Self {
            join_handles: Vec::new(),
            workers:      HashMap::new(),
        }
    }

    /// Adds a new worker to the manager. The worker must implement the `Worker`
    /// trait.
    ///
    /// The `buffer_size` determines the capacity of the channel for sending
    /// work to this worker. Returns an error if a worker with the same message
    /// type already exists.
    pub fn add_worker<W>(&mut self, worker: W, buffer_size: usize) -> Result<(), ManagerError>
    where
        W: Worker,
    {
        let worker_id = TypeId::of::<W>();

        if self.workers.contains_key(&worker_id) {
            return Err(ManagerError::WorkerIdDuplicate);
        }

        let (work_tx, work_rx) = mpsc::channel(buffer_size);
        let worker_runner = WorkerRunner::<W>::new(Box::new(worker), work_rx);
        let join_handle = tokio::spawn(worker_runner.run());
        self.join_handles.push(join_handle);
        self.workers.insert(worker_id, Box::new(work_tx));

        Ok(())
    }

    /// Retrieves the worker associated with the given message and reply message
    /// types.
    #[inline]
    fn get_worker_tx<W>(&self) -> Result<&WorkSender<W>, ManagerError>
    where
        W: Worker,
    {
        self.workers
            .get(&TypeId::of::<W>())
            .map(|w| {
                w.downcast_ref::<WorkSender<W>>()
                    .expect("We store channel sender only")
            })
            .ok_or(ManagerError::WorkerNotFound)
    }

    /// Sends a message to a worker and waits for a reply. The worker is
    /// identified by the message type.
    ///
    /// Returns an error if the channel is closed or the reply sender is
    /// dropped.
    pub async fn send<W>(
        &self,
        msg: impl Into<W::WorkerMessage>,
    ) -> Result<W::WorkerReply, ManagerError>
    where
        W: Worker,
    {
        let worker_tx = self.get_worker_tx::<W>()?;

        let (reply_tx, reply_rx) = oneshot::channel();
        worker_tx
            .send((msg.into(), reply_tx))
            .await
            .map_err(|_| ManagerError::ChannelClosed)?;

        // Wait the reply and return it
        reply_rx.await.map_err(|_| ManagerError::ReplySenderDropped)
    }

    /// Sends a message to the worker without waiting for a response. The
    /// message is dispatched immediately, and the function returns once the
    /// message is sent.
    pub async fn fire_send<W>(&self, msg: impl Into<W::WorkerMessage>) -> Result<(), ManagerError>
    where
        W: Worker,
    {
        let worker_tx = self.get_worker_tx::<W>()?;
        let (reply_tx, reply_rx) = oneshot::channel();

        drop(reply_rx);

        worker_tx
            .send((msg.into(), reply_tx))
            .await
            .map_err(|_| ManagerError::ChannelClosed)?;

        Ok(())
    }

    /// Ensures all workers finish processing their current tasks and stops them
    /// gracefully. Without calling this method, dropping the workers will only
    /// close their channels without waiting for them to complete.
    pub async fn stop(self) {
        // Drop the workers (close the channels)
        drop(self.workers);
        // Wait for them to finish
        for join_handle in self.join_handles {
            _ = join_handle.await;
        }
    }
}

impl Default for WorkersManager {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WorkerIdDuplicate => {
                f.write_str(
                    "Worker is already exists. You can register only one worker of the same type",
                )
            }
            Self::WorkerNotFound => {
                f.write_str("Worker not found. The specified worker does not exist")
            }
            Self::ChannelClosed => f.write_str("Worker channel unexpectedly closed"),
            Self::ReplySenderDropped => f.write_str("Reply sender was dropped prematurely"),
        }
    }
}

impl std::error::Error for ManagerError {}
