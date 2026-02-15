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

#![allow(type_alias_bounds)]
#![doc = include_str!("../README.md")]

use tokio::sync::oneshot;

mod worker;
mod worker_runner;
mod workers_manager;

pub use self::worker::{Worker, WorkerOutput};
pub use self::worker_runner::WorkerRunner;
pub use self::workers_manager::{ManagerError, WorkersManager};

/// A oneshot sender to send the worker reply
pub(crate) type ReplySender<W: Worker> = oneshot::Sender<W::WorkerReply>;
