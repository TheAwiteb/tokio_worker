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

use tokio::sync::mpsc;

use crate::{ReplySender, Worker};

/// Boxed worker
type BoxedWorker<W: Worker> =
    Box<dyn Worker<WorkerMessage = W::WorkerMessage, WorkerReply = W::WorkerReply>>;
/// Receiver for the work
type WorkReceiver<W: Worker> = mpsc::Receiver<(W::WorkerMessage, ReplySender<W>)>;

/// Manages the lifecycle of a worker, handling message processing.
pub struct WorkerRunner<W>
where
    W: Worker,
{
    /// The worker instance being managed.
    worker:  BoxedWorker<W>,
    /// Channel for receiving messages to be processed by the worker.
    work_rx: WorkReceiver<W>,
}

impl<W> WorkerRunner<W>
where
    W: Worker,
{
    /// Construct a new worker runner
    pub fn new(worker: BoxedWorker<W>, work_rx: WorkReceiver<W>) -> Self {
        Self { worker, work_rx }
    }

    /// Run the worker runner. To stop the worker runner, drop the work sender
    /// or close the channel.
    pub async fn run(mut self) {
        self.worker.on_start().await;
        while let Some((msg, reply_sender)) = self.work_rx.recv().await {
            _ = reply_sender.send(self.worker.call(msg).await);
        }
        self.worker.on_stop().await;
    }
}
