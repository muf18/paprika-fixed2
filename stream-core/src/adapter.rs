use anyhow::Result;
use futures::{Stream, StreamExt};
use futures::stream::{self, BoxStream};
use std::pin::Pin;
use tokio::time::{self, Duration};
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Clone)]
pub struct RawTick {
    pub symbol: String,
    pub venue: String,
    pub price: String,
    pub size: String,
    pub side: String,
    pub ts: String, // RFC3339
}

#[async_trait::async_trait]
pub trait ExchangeAdapter: Send + Sync {
    fn venue_name(&self) -> &'static str;
    async fn stream_trades(&self, pairs: Vec<String>) -> Result<Pin<Box<dyn Stream<Item = RawTick> + Send>>>;
}

pub mod coinbase {
    use super::*;
    #[derive(Clone, Default)]
    pub struct Coinbase;

    #[async_trait::async_trait]
    impl ExchangeAdapter for Coinbase {
        fn venue_name(&self) -> &'static str { "Coinbase Exchange" }
        async fn stream_trades(&self, pairs: Vec<String>) -> Result<Pin<Box<dyn Stream<Item = RawTick> + Send>>> {
            // For CI: synthesize a gentle stream so builds/tests don't hit real websockets.
            let s: BoxStream<'static, RawTick> = time::interval(Duration::from_millis(250))
                .map(move |_| RawTick {
                    symbol: pairs.get(0).cloned().unwrap_or_else(|| "BTC/USD".into()),
                    venue: self.venue_name().to_string(),
                    price: "65000.00".into(),
                    size: "0.001".into(),
                    side: "buy".into(),
                    ts: time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap(),
                })
                .boxed();
            Ok(Box::pin(s))
        }
    }
}

pub mod kraken {
    use super::*;
    #[derive(Clone, Default)]
    pub struct Kraken;

    #[async_trait::async_trait]
    impl ExchangeAdapter for Kraken {
        fn venue_name(&self) -> &'static str { "Kraken" }
        async fn stream_trades(&self, pairs: Vec<String>) -> Result<Pin<Box<dyn Stream<Item = RawTick> + Send>>> {
            let s: BoxStream<'static, RawTick> = time::interval(Duration::from_millis(300))
                .map(move |_| RawTick {
                    symbol: pairs.get(0).cloned().unwrap_or_else(|| "BTC/USD".into()),
                    venue: self.venue_name().to_string(),
                    price: "64990.00".into(),
                    size: "0.002".into(),
                    side: "sell".into(),
                    ts: time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap(),
                })
                .boxed();
            Ok(Box::pin(s))
        }
    }
}