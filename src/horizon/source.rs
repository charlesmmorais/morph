//! Exact half-open byte ranges on a local or version-pinned remote source.
use super::{bad, MAX_INDEX};
use std::io::{self, Read, Seek, SeekFrom};
use std::time::Duration;

pub trait RangeSource {
    fn size(&mut self) -> io::Result<u64>;
    fn read_at(&mut self, start: u64, dst: &mut [u8]) -> io::Result<()>;

    /// Fill independent buffers. Seek-based inputs use the sequential default.
    fn read_many(&mut self, requests: &mut [(u64, Vec<u8>)]) -> io::Result<()> {
        for (offset, data) in requests {
            self.read_at(*offset, data)?;
        }
        Ok(())
    }
}

impl<T: Read + Seek> RangeSource for T {
    fn size(&mut self) -> io::Result<u64> { self.seek(SeekFrom::End(0)) }

    fn read_at(&mut self, start: u64, dst: &mut [u8]) -> io::Result<()> {
        self.seek(SeekFrom::Start(start))?;
        self.read_exact(dst)
    }
}

/// Supply the length and strong ETag from the same object revision.
#[derive(Clone)]
pub struct HttpSource {
    agent: ureq::Agent,
    url: String,
    size: u64,
    etag: String,
}

impl HttpSource {
    pub fn new(url: &str, size: u64, etag: &str) -> io::Result<Self> {
        let local = url.starts_with("http://127.0.0.1:") &&
            url["http://127.0.0.1:".len()..].split('/').next()
                .is_some_and(|port| port.parse::<u16>().is_ok());
        if !(url.starts_with("https://") || local)
            || etag.len() < 2 || etag.len() > 1024 || !etag.starts_with('"') || !etag.ends_with('"')
            || !etag[1..etag.len()-1].bytes().all(|b| b.is_ascii_graphic() && b != b'"') {
            return Err(bad("expected HTTPS and a quoted strong ETag"));
        }
        let agent = ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(30)).build();
        Ok(Self { agent, url: url.into(), size, etag: etag.into() })
    }
}

impl RangeSource for HttpSource {
    fn size(&mut self) -> io::Result<u64> { Ok(self.size) }

    fn read_at(&mut self, start: u64, dst: &mut [u8]) -> io::Result<()> {
        if dst.is_empty() || dst.len() > MAX_INDEX { return Err(bad("invalid HTTP request size")); }
        let end = start.checked_add(dst.len() as u64).filter(|n| *n <= self.size)
            .ok_or_else(|| bad("range exceeds object"))? - 1;
        let range = format!("bytes={start}-{end}");
        let expected = format!("bytes {start}-{end}/{}", self.size);
        let response = self.agent.get(&self.url)
            .set("Range",&range).set("If-Match",&self.etag).set("Accept-Encoding","identity")
            .call().map_err(|_| io::Error::other("HTTP request failed or object changed"))?;
        if response.status() != 206 || response.header("Content-Range") != Some(expected.as_str())
            || response.header("ETag") != Some(self.etag.as_str())
            || response.header("Content-Encoding").is_some_and(|v| !v.eq_ignore_ascii_case("identity"))
            || response.header("Content-Length").is_some_and(|v| v.parse::<usize>().ok() != Some(dst.len())) {
            return Err(bad("inconsistent HTTP range or revision"));
        }
        let mut body = response.into_reader();
        body.read_exact(dst)?;
        if body.read(&mut [0])? != 0 { return Err(bad("excess range bytes")); }
        Ok(())
    }

    fn read_many(&mut self, requests: &mut [(u64, Vec<u8>)]) -> io::Result<()> {
        if requests.len() > 8 { return Err(bad("HTTP fan-out exceeds eight")); }
        if let [(offset, data)] = requests {
            return self.read_at(*offset, data);
        }
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for (offset, data) in requests {
                let mut client = self.clone();
                handles.push(std::thread::Builder::new().spawn_scoped(scope, move || {
                    client.read_at(*offset, data)
                })?);
            }
            for handle in handles {
                handle.join().map_err(|_| io::Error::other("HTTP worker failed"))??;
            }
            Ok(())
        })
    }
}
