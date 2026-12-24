//! How PRism's HTTP clients connect to GitHub.

use std::time::Duration;

/// Connection, request and pool durations for one client.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Durations {
    pub(crate) connect: Duration,
    pub(crate) request: Duration,
    pub(crate) pool_idle: Duration,
    pub(crate) keep_alive_interval: Duration,
    pub(crate) keep_alive_timeout: Duration,
}

impl Default for Durations {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(10),
            request: Duration::from_secs(30),
            pool_idle: Duration::from_secs(5),
            keep_alive_interval: Duration::from_secs(5),
            keep_alive_timeout: Duration::from_secs(10),
        }
    }
}

/// Builds clients so a connection from before a sleep or a network change is
/// not reused, and a timed-out request cannot leave its dead HTTP/2 connection
/// in the pool. Rounds are at least 27 seconds apart, so each round starts on a
/// fresh connection while the requests inside one round share it.
pub(crate) fn builder(durations: Durations) -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(durations.connect)
        .timeout(durations.request)
        .pool_idle_timeout(durations.pool_idle)
        .http2_keep_alive_interval(durations.keep_alive_interval)
        .http2_keep_alive_timeout(durations.keep_alive_timeout)
        .http2_keep_alive_while_idle(false)
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::net::SocketAddr;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll};
    use std::time::Duration;

    use http::StatusCode;
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
    use tokio::net::{TcpListener, TcpStream};

    use super::*;

    struct DeadServer {
        address: SocketAddr,
        connections: Arc<AtomicUsize>,
        dead: Arc<Mutex<Vec<Arc<AtomicBool>>>>,
    }

    impl DeadServer {
        async fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let connections = Arc::new(AtomicUsize::new(0));
            let dead = Arc::new(Mutex::new(Vec::new()));
            {
                let connections = Arc::clone(&connections);
                let dead = Arc::clone(&dead);
                tokio::spawn(async move {
                    while let Ok((socket, _)) = listener.accept().await {
                        connections.fetch_add(1, Ordering::SeqCst);
                        let flag = Arc::new(AtomicBool::new(false));
                        dead.lock().unwrap().push(Arc::clone(&flag));
                        tokio::spawn(async move {
                            let io = DeadIo {
                                inner: socket,
                                dead: flag,
                            };
                            let Ok(mut h2) = h2::server::handshake(io).await else {
                                return;
                            };
                            while let Some(request) = h2.accept().await {
                                let Ok((_request, mut respond)) = request else {
                                    return;
                                };
                                let response = http::Response::builder()
                                    .status(StatusCode::OK)
                                    .body(())
                                    .unwrap();
                                if respond.send_response(response, true).is_err() {
                                    return;
                                }
                            }
                        });
                    }
                });
            }
            Self {
                address,
                connections,
                dead,
            }
        }

        fn connections(&self) -> usize {
            self.connections.load(Ordering::SeqCst)
        }

        fn kill_connections(&self) {
            for flag in self.dead.lock().unwrap().iter() {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }

    struct DeadIo {
        inner: TcpStream,
        dead: Arc<AtomicBool>,
    }

    impl AsyncRead for DeadIo {
        fn poll_read(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            let this = self.get_mut();
            if this.dead.load(Ordering::SeqCst) {
                let mut scratch = [0u8; 256];
                let mut sink = ReadBuf::new(&mut scratch);
                let _ = Pin::new(&mut this.inner).poll_read(cx, &mut sink);
                return Poll::Pending;
            }
            Pin::new(&mut this.inner).poll_read(cx, buf)
        }
    }

    impl AsyncWrite for DeadIo {
        fn poll_write(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            let this = self.get_mut();
            if this.dead.load(Ordering::SeqCst) {
                return Poll::Ready(Ok(buf.len()));
            }
            Pin::new(&mut this.inner).poll_write(cx, buf)
        }

        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            let this = self.get_mut();
            if this.dead.load(Ordering::SeqCst) {
                return Poll::Ready(Ok(()));
            }
            Pin::new(&mut this.inner).poll_flush(cx)
        }

        fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            let this = self.get_mut();
            if this.dead.load(Ordering::SeqCst) {
                return Poll::Ready(Ok(()));
            }
            Pin::new(&mut this.inner).poll_shutdown(cx)
        }
    }

    fn test_client(durations: Durations) -> reqwest::Client {
        builder(durations)
            .http2_prior_knowledge()
            .no_proxy()
            .build()
            .unwrap()
    }

    async fn get(client: &reqwest::Client, url: &str) -> Result<StatusCode, reqwest::Error> {
        let response = client.get(url).send().await?;
        let status = response.status();
        response.bytes().await?;
        Ok(status)
    }

    #[tokio::test]
    async fn a_request_over_a_dead_connection_fails_and_the_next_uses_a_new_connection() {
        let server = DeadServer::start().await;
        let client = test_client(Durations {
            connect: Duration::from_secs(5),
            request: Duration::from_secs(5),
            pool_idle: Duration::from_secs(5),
            keep_alive_interval: Duration::from_millis(100),
            keep_alive_timeout: Duration::from_secs(1),
        });
        let url = format!("http://{}/", server.address);

        assert_eq!(get(&client, &url).await.unwrap(), StatusCode::OK);
        assert_eq!(server.connections(), 1);

        server.kill_connections();
        assert!(get(&client, &url).await.is_err());
        assert_eq!(get(&client, &url).await.unwrap(), StatusCode::OK);
        assert_eq!(server.connections(), 2);
    }

    #[tokio::test]
    async fn an_idle_connection_is_replaced_after_the_idle_limit() {
        let server = DeadServer::start().await;
        let client = test_client(Durations {
            connect: Duration::from_secs(5),
            request: Duration::from_secs(5),
            pool_idle: Duration::from_millis(100),
            keep_alive_interval: Duration::from_secs(5),
            keep_alive_timeout: Duration::from_secs(5),
        });
        let url = format!("http://{}/", server.address);

        assert_eq!(get(&client, &url).await.unwrap(), StatusCode::OK);
        assert_eq!(server.connections(), 1);

        server.kill_connections();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(get(&client, &url).await.unwrap(), StatusCode::OK);
        assert_eq!(server.connections(), 2);
    }
}
