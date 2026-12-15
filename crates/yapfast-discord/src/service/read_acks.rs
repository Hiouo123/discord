//! Acknowledging reads on Discord: reads within a second go together, as
//! one acknowledgement for a single channel or one bulk acknowledgement for
//! several, such as a whole server marked read.

use std::{collections::HashMap, pin::Pin, sync::Arc};

use tokio::time::{Duration, Instant, Sleep};

use crate::api::{ACK_BULK_LIMIT, Api};

/// Reads within this long go to Discord as one acknowledgement per channel.
const ACK_DELAY: Duration = Duration::from_secs(1);
/// How many times a failed acknowledgement is tried again before giving
/// up. A read Discord never hears about comes back as unread on the next
/// READY, so one transient failure must not drop it.
const ACK_RETRIES: u32 = 3;

pub(super) struct ReadAcks {
    api: Arc<Api>,
    /// The newest read message per channel, waiting to be acknowledged.
    waiting: HashMap<String, String>,
    at: Pin<Box<Sleep>>,
}

impl ReadAcks {
    pub(super) fn new(api: Arc<Api>) -> Self {
        Self {
            api,
            waiting: HashMap::new(),
            at: Box::pin(tokio::time::sleep(ACK_DELAY)),
        }
    }

    /// Acknowledges `message` in `channel` with the next batch.
    pub(super) fn read(&mut self, channel: String, message: String) {
        if self.waiting.is_empty() {
            self.at.as_mut().reset(Instant::now() + ACK_DELAY);
        }
        self.waiting.insert(channel, message);
    }

    /// Drops a read of `channel` still waiting, as one marked unread since.
    pub(super) fn forget(&mut self, channel: &str) {
        self.waiting.remove(channel);
    }

    pub(super) fn waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Sends the batch once it's due.
    pub(super) async fn send_when_due(&mut self) {
        self.at.as_mut().await;
        self.send_now();
    }

    /// Sends whatever is waiting at once, as the session ends: a read
    /// still in the batch would otherwise never reach Discord and come
    /// back unread on the next start.
    pub(super) fn flush(&mut self) {
        self.send_now();
    }

    fn send_now(&mut self) {
        let reads: Vec<(String, String)> = self.waiting.drain().collect();
        if reads.is_empty() {
            return;
        }
        let api = self.api.clone();
        tokio::spawn(async move {
            if let [(channel, message)] = reads.as_slice() {
                send(|| api.ack(channel, message)).await;
                return;
            }
            // One bulk request at a time, so marking everything read
            // doesn't burst Discord with parallel requests.
            for batch in reads.chunks(ACK_BULK_LIMIT) {
                send(|| api.ack_bulk(batch)).await;
            }
        });
    }
}

/// Sends one acknowledgement, retrying a failure with a growing wait.
async fn send<F, Fut>(mut attempt: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<()>>,
{
    let mut wait = Duration::from_secs(1);
    for try_no in 0..=ACK_RETRIES {
        match attempt().await {
            Ok(()) => return,
            Err(error) if try_no < ACK_RETRIES => {
                tracing::warn!(%error, "could not mark Discord channels read; retrying");
                tokio::time::sleep(wait).await;
                wait *= 3;
            }
            Err(error) => {
                tracing::warn!(%error, "could not mark Discord channels read");
            }
        }
    }
}
