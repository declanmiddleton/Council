use anyhow::Result;
use async_trait::async_trait;
use bytes::Bytes;

/// Transport abstraction for different connection types
#[async_trait]
pub trait Transport: Send + Sync {
    async fn send(&mut self, data: Bytes) -> Result<()>;
    async fn recv(&mut self) -> Result<Option<Bytes>>;
    async fn close(&mut self) -> Result<()>;
}

/// TCP transport implementation
pub struct TcpTransport<S> {
    stream: S,
    buffer: Vec<u8>,
}

impl<S> TcpTransport<S>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + Sync,
{
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            buffer: vec![0u8; 8192],
        }
    }
}

#[async_trait]
impl<S> Transport for TcpTransport<S>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + Sync,
{
    async fn send(&mut self, data: Bytes) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        self.stream.write_all(&data).await?;
        self.stream.flush().await?;
        Ok(())
    }

    async fn recv(&mut self) -> Result<Option<Bytes>> {
        use tokio::io::AsyncReadExt;
        match self.stream.read(&mut self.buffer).await? {
            0 => Ok(None),
            n => Ok(Some(Bytes::copy_from_slice(&self.buffer[..n]))),
        }
    }

    async fn close(&mut self) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        self.stream.shutdown().await?;
        Ok(())
    }
}
