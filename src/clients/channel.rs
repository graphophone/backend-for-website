use std::{
    collections::HashSet,
    future::poll_fn,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use anyhow::{Context as _, Result};
use tokio::{net::lookup_host, sync::mpsc::Sender};
use tonic::{
    Status,
    body::Body,
    codegen::{BoxFuture, Context, Poll, Service, StdError, http},
    transport::{Channel, Endpoint, channel::Change},
};

const DISCOVERY_INTERVAL: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const BALANCER_CAPACITY: usize = 1024;

#[derive(Clone)]
pub struct BalancedChannel {
    channel: Channel,
    instances: Arc<AtomicUsize>,
}

impl BalancedChannel {
    pub fn build(name: &'static str, address: &str) -> Result<Self> {
        let uri: http::Uri = address
            .parse()
            .with_context(|| format!("invalid {name} address: {address}"))?;
        let host = uri
            .host()
            .with_context(|| format!("{name} address has no host: {address}"))?
            .to_string();
        let port = uri
            .port_u16()
            .with_context(|| format!("{name} address has no port: {address}"))?;

        let (channel, changes) = Channel::balance_channel(BALANCER_CAPACITY);
        let instances = Arc::new(AtomicUsize::new(0));
        tokio::spawn(discover(name, host, port, changes, Arc::clone(&instances)));

        Ok(Self { channel, instances })
    }
}

impl Service<http::Request<Body>> for BalancedChannel {
    type Response = http::Response<Body>;
    type Error = StdError;
    type Future = BoxFuture<Self::Response, Self::Error>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: http::Request<Body>) -> Self::Future {
        if self.instances.load(Ordering::Relaxed) == 0 {
            return Box::pin(async { Err(Status::unavailable("no instances available").into()) });
        }
        Box::pin(send(self.channel.clone(), request))
    }
}

async fn send(
    mut channel: Channel,
    request: http::Request<Body>,
) -> Result<http::Response<Body>, StdError> {
    let call = async {
        poll_fn(|cx| channel.poll_ready(cx)).await?;
        channel.call(request).await
    };
    match tokio::time::timeout(REQUEST_TIMEOUT, call).await {
        Ok(result) => Ok(result?),
        Err(_) => Err(Status::deadline_exceeded("request timed out").into()),
    }
}

async fn discover(
    name: &'static str,
    host: String,
    port: u16,
    changes: Sender<Change<SocketAddr, Endpoint>>,
    instances: Arc<AtomicUsize>,
) {
    let mut known: HashSet<SocketAddr> = HashSet::new();
    let mut interval = tokio::time::interval(DISCOVERY_INTERVAL);

    loop {
        interval.tick().await;
        let resolved_addresses = resolve_service_addresses(&host, port).await;

        let removed: Vec<SocketAddr> = known.difference(&resolved_addresses).copied().collect();
        for addr in removed {
            if changes.send(Change::Remove(addr)).await.is_err() {
                return;
            }
            known.remove(&addr);
        }

        for addr in resolved_addresses {
            if known.contains(&addr) {
                continue;
            }
            let Ok(endpoint) = Endpoint::from_shared(format!("http://{addr}")) else {
                continue;
            };
            let endpoint = endpoint.connect_timeout(CONNECT_TIMEOUT);
            if changes.send(Change::Insert(addr, endpoint)).await.is_err() {
                return;
            }
            known.insert(addr);
        }

        let previous = instances.swap(known.len(), Ordering::Relaxed);
        if previous != known.len() {
            tracing::info!("{name}: {} instance(s) available", known.len());
        }
    }
}

async fn resolve_service_addresses(host: &str, port: u16) -> HashSet<SocketAddr> {
    let Ok(addrs) = lookup_host((host, port)).await else {
        return HashSet::new();
    };
    addrs
        .into_iter()
        .collect::<Vec<SocketAddr>>()
        .into_iter()
        .collect()
}
