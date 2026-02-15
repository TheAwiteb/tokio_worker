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

use std::future::Future;
use std::pin::Pin;

/// Represents the worker output
pub type WorkerOutput<'a, O> = Pin<Box<dyn Future<Output = O> + Send + 'a>>;

/// Trait defining the behavior of a worker.
pub trait Worker: Send + 'static {
    /// Represents the type of message the worker can handle.
    type WorkerMessage: Send + 'static;
    /// Represents the type of response the worker can send back.
    type WorkerReply: Send + 'static;

    /// Executes when the worker starts, allowing initialization tasks.
    fn on_start<'a>(&'a mut self) -> WorkerOutput<'a, ()> {
        Box::pin(async move {})
    }
    /// Executes when the worker stops, allowing cleanup tasks.
    fn on_stop<'a>(&'a mut self) -> WorkerOutput<'a, ()> {
        Box::pin(async move {})
    }

    /// Call the worker with a message.
    fn call<'a>(&'a mut self, msg: Self::WorkerMessage) -> WorkerOutput<'a, Self::WorkerReply>;
}
