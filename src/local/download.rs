use super::disk;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use ureq::{
    Agent, Body,
    http::{Response, StatusCode, header},
    tls::{RootCerts, TlsConfig},
};

const BUFFER: usize = 128 * 1024;
const ATTEMPTS: u32 = 5;
const REPORT: Duration = Duration::from_millis(150);

#[derive(Clone, Debug, Default)]
pub struct Control(Arc<AtomicU8>);
impl Control {
    const PAUSE: u8 = 1;
    const CANCEL: u8 = 2;
    pub fn pause(&self) {
        self.0.fetch_max(Self::PAUSE, Ordering::AcqRel);
    }
    pub fn cancel(&self) {
        self.0.store(Self::CANCEL, Ordering::Release);
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire) == Self::CANCEL
    }
    pub fn check(&self) -> Result<(), Failure> {
        match self.0.load(Ordering::Acquire) {
            Self::CANCEL => Err(Failure::Cancelled),
            Self::PAUSE => Err(Failure::Paused),
            _ => Ok(()),
        }
    }
    fn wait(&self, duration: Duration) -> Result<(), Failure> {
        let until = Instant::now() + duration;
        while Instant::now() < until {
            self.check()?;
            thread::sleep(Duration::from_millis(50).min(duration));
        }
        self.check()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Failure {
    Paused,
    Cancelled,
    Error(String),
}
impl Failure {
    pub fn disk(error: &io::Error) -> Self {
        Self::Error(match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
                "The disk is full. Free up some space and try again".into()
            }
            _ => format!("Couldn't write the model: {error}"),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    Receiving,
    Checking,
}

pub struct Target<'a> {
    pub url: &'a str,
    pub size: u64,
    pub sha256: &'a str,
    pub part: &'a Path,
    pub file: &'a Path,
}

pub struct Downloader<'a> {
    pub agent: &'a Agent,
    pub control: &'a Control,
    pub free: &'a dyn Fn(&Path) -> io::Result<u64>,
    pub progress: &'a dyn Fn(Step, u64),
    pub pause: Duration,
}

pub fn agent() -> Agent {
    Agent::config_builder()
        .https_only(true)
        .http_status_as_error(false)
        .accept_encoding("identity")
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(20)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

enum Trouble {
    Stop(Failure),
    Restart,
    Retry(String),
}
impl From<Failure> for Trouble {
    fn from(failure: Failure) -> Self {
        Self::Stop(failure)
    }
}

impl Downloader<'_> {
    pub fn run(&self, target: &Target) -> Result<(), Failure> {
        let result = self.receive(target).and_then(|()| self.finish(target));
        if result == Err(Failure::Cancelled) {
            remove(target.part).map_err(|error| Failure::disk(&error))?;
        }
        result
    }
    fn receive(&self, target: &Target) -> Result<(), Failure> {
        let mut file = open(target.part).map_err(|error| Failure::disk(&error))?;
        let (mut failures, mut restarts) = (0, 0);
        loop {
            self.control.check()?;
            let before = length(&file)?;
            if before == target.size {
                return Ok(());
            }
            if before > target.size {
                truncate(&mut file)?;
                continue;
            }
            let trouble = match self.request(target, &mut file, before) {
                Ok(()) => return file.sync_all().map_err(|error| Failure::disk(&error)),
                Err(trouble) => trouble,
            };
            match trouble {
                Trouble::Stop(failure) => {
                    file.sync_all().map_err(|error| Failure::disk(&error))?;
                    return Err(failure);
                }
                Trouble::Restart if restarts == 0 => {
                    restarts += 1;
                    truncate(&mut file)?;
                }
                Trouble::Restart => {
                    return Err(Failure::Error(
                        "The download server sent an unexpected reply. Try again later".into(),
                    ));
                }
                Trouble::Retry(reason) => {
                    failures = if length(&file)? > before {
                        1
                    } else {
                        failures + 1
                    };
                    if failures >= ATTEMPTS {
                        file.sync_all().map_err(|error| Failure::disk(&error))?;
                        return Err(Failure::Error(reason));
                    }
                    self.control.wait(self.pause * (1 << (failures - 1)))?;
                }
            }
        }
    }
    fn request(&self, target: &Target, file: &mut File, have: u64) -> Result<(), Trouble> {
        self.room(target, target.size - have)?;
        let mut request = self.agent.get(target.url);
        if have > 0 {
            request = request.header(header::RANGE, format!("bytes={have}-"));
        }
        let response = request.call().map_err(|error| lost(&error))?;
        let start = match response.status() {
            StatusCode::PARTIAL_CONTENT if have > 0 => {
                let expected = format!("bytes {have}-{}/{}", target.size - 1, target.size);
                if value(&response, header::CONTENT_RANGE) != Some(&expected) {
                    return Err(Trouble::Restart);
                }
                have
            }
            StatusCode::OK => {
                if have > 0 {
                    truncate(file)?;
                    self.room(target, target.size)?;
                }
                0
            }
            StatusCode::RANGE_NOT_SATISFIABLE | StatusCode::PARTIAL_CONTENT => {
                return Err(Trouble::Restart);
            }
            status if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS => {
                return Err(Trouble::Retry(format!(
                    "The download server is busy ({}). Try again later",
                    status.as_u16()
                )));
            }
            status => {
                return Err(Failure::Error(format!(
                    "The download server refused the request ({})",
                    status.as_u16()
                ))
                .into());
            }
        };
        let remaining = target.size - start;
        if value(&response, header::CONTENT_LENGTH)
            .is_some_and(|length| length.parse() != Ok(remaining))
        {
            return Err(Trouble::Restart);
        }
        self.body(response, file, start, target.size)
    }
    fn body(
        &self,
        response: Response<Body>,
        file: &mut File,
        mut have: u64,
        size: u64,
    ) -> Result<(), Trouble> {
        file.seek(SeekFrom::Start(have))
            .map_err(|error| Failure::disk(&error))?;
        let mut body = response
            .into_body()
            .into_with_config()
            .limit(u64::MAX)
            .reader();
        let mut buffer = vec![0; BUFFER];
        let mut reported = Instant::now();
        (self.progress)(Step::Receiving, have);
        loop {
            self.control.check()?;
            let count = match body.read(&mut buffer) {
                Ok(0) if have == size => break,
                Ok(0) => return Err(Trouble::Retry(INTERRUPTED.into())),
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Err(Trouble::Retry(INTERRUPTED.into())),
            };
            if have + count as u64 > size {
                return Err(Trouble::Restart);
            }
            file.write_all(&buffer[..count])
                .map_err(|error| Failure::disk(&error))?;
            have += count as u64;
            if reported.elapsed() >= REPORT {
                reported = Instant::now();
                (self.progress)(Step::Receiving, have);
            }
        }
        (self.progress)(Step::Receiving, have);
        Ok(())
    }
    fn room(&self, target: &Target, needed: u64) -> Result<(), Failure> {
        let folder = target.part.parent().unwrap_or(Path::new("."));
        let free = (self.free)(folder)
            .map_err(|error| Failure::Error(format!("Couldn't check free disk space: {error}")))?;
        disk::shortage(needed, free).map_or(Ok(()), |message| Err(Failure::Error(message)))
    }
    fn finish(&self, target: &Target) -> Result<(), Failure> {
        let file = File::open(target.part).map_err(|error| Failure::disk(&error))?;
        let digest = digest(file, self.control, &|done| {
            (self.progress)(Step::Checking, done);
        })?;
        if digest != target.sha256 {
            remove(target.part).map_err(|error| Failure::disk(&error))?;
            return Err(Failure::Error(
                "The download was damaged, so WispX threw it away. Download it again".into(),
            ));
        }
        self.control.check()?;
        crate::settings::promote(target.part, target.file).map_err(|error| Failure::disk(&error))
    }
}

const INTERRUPTED: &str = "The connection dropped. What you have so far is kept";

fn lost(error: &ureq::Error) -> Trouble {
    match error {
        ureq::Error::RequireHttpsOnly(_) | ureq::Error::Tls(_) | ureq::Error::Rustls(_) => {
            Failure::Error("Couldn't make a secure connection to the download server".into()).into()
        }
        _ => Trouble::Retry("Couldn't reach the download server. Check your connection".into()),
    }
}

fn value(response: &Response<Body>, name: header::HeaderName) -> Option<&str> {
    response.headers().get(name)?.to_str().ok().map(str::trim)
}

fn open(path: &Path) -> io::Result<File> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if fs::symlink_metadata(path).is_ok_and(|found| !found.is_file()) {
        return Err(io::Error::other("something else is using the file's name"));
    }
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
}
fn length(file: &File) -> Result<u64, Failure> {
    file.metadata()
        .map(|found| found.len())
        .map_err(|error| Failure::disk(&error))
}
fn truncate(file: &mut File) -> Result<(), Failure> {
    file.set_len(0)
        .and_then(|()| file.rewind())
        .map_err(|error| Failure::disk(&error))
}
pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub fn digest(
    mut file: impl Read,
    control: &Control,
    progress: &dyn Fn(u64),
) -> Result<String, Failure> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0; BUFFER * 8];
    let (mut done, mut reported) = (0, Instant::now());
    progress(0);
    loop {
        control.check()?;
        let count = match file.read(&mut buffer) {
            Ok(0) => return Ok(hex(&hash.finalize())),
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(Failure::disk(&error)),
        };
        hash.update(&buffer[..count]);
        done += count as u64;
        if reported.elapsed() >= REPORT {
            reported = Instant::now();
            progress(done);
        }
    }
}
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{
        collections::VecDeque,
        io::{BufRead, BufReader},
        net::{TcpListener, TcpStream},
        path::PathBuf,
        sync::Mutex,
    };

    pub type Reply = Box<dyn FnOnce(&mut TcpStream, Option<u64>) + Send>;

    pub struct Server {
        pub url: String,
        pub ranges: Arc<Mutex<Vec<Option<u64>>>>,
    }
    impl Server {
        pub fn start(replies: Vec<Reply>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let url = format!(
                "http://{}/model.bin",
                listener.local_addr().expect("address")
            );
            let ranges = Arc::new(Mutex::new(Vec::new()));
            let seen = ranges.clone();
            let mut replies = VecDeque::from(replies);
            thread::spawn(move || {
                while let Some(reply) = replies.pop_front() {
                    let (mut stream, _) = listener.accept().expect("accept");
                    let mut range = None;
                    for line in BufReader::new(stream.try_clone().expect("clone")).lines() {
                        let line = line.expect("request").to_lowercase();
                        if let Some(bytes) = line.strip_prefix("range: bytes=") {
                            range = bytes.trim_end_matches('-').parse().ok();
                        }
                        if line.is_empty() {
                            break;
                        }
                    }
                    seen.lock().expect("ranges").push(range);
                    reply(&mut stream, range);
                }
            });
            Self { url, ranges }
        }
        fn ranges(&self) -> Vec<Option<u64>> {
            self.ranges.lock().expect("ranges").clone()
        }
    }
    pub fn full(content: &[u8]) -> Reply {
        let content = content.to_vec();
        Box::new(move |stream, _| {
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                content.len()
            );
            let _ = stream.write_all(&content);
        })
    }
    fn partial(content: &[u8], sent: usize, range: Option<&str>) -> Reply {
        let content = content.to_vec();
        let range = range.map(str::to_owned);
        Box::new(move |stream, start| {
            let start = start.expect("a range request") as usize;
            let range = range.unwrap_or_else(|| {
                format!("bytes {start}-{}/{}", content.len() - 1, content.len())
            });
            let rest = &content[start..];
            let _ = write!(
                stream,
                "HTTP/1.1 206 Partial Content\r\nContent-Range: {range}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                rest.len()
            );
            let _ = stream.write_all(&rest[..sent.min(rest.len())]);
        })
    }
    fn cut(content: &[u8], sent: usize) -> Reply {
        let content = content.to_vec();
        Box::new(move |stream, _| {
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                content.len()
            );
            let _ = stream.write_all(&content[..sent]);
        })
    }
    fn status(line: &'static str) -> Reply {
        Box::new(move |stream, _| {
            let _ = write!(
                stream,
                "HTTP/1.1 {line}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        })
    }
    pub fn plain() -> Agent {
        Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into()
    }
    pub fn content(size: usize) -> Vec<u8> {
        (0..size).map(|i| (i * 31 % 251) as u8).collect()
    }
    pub fn sha(content: &[u8]) -> String {
        hex(&Sha256::digest(content))
    }
    pub struct Folder(pub PathBuf);
    impl Folder {
        pub fn new() -> Self {
            static NEXT: AtomicU8 = AtomicU8::new(0);
            let path = std::env::temp_dir().join(format!(
                "wispx-models-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("folder");
            Self(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Case {
        folder: Folder,
        content: Vec<u8>,
        control: Control,
        free: u64,
    }
    impl Case {
        fn new() -> Self {
            Self {
                folder: Folder::new(),
                content: content(400_000),
                control: Control::default(),
                free: u64::MAX,
            }
        }
        fn part(&self) -> PathBuf {
            self.folder.0.join("model.bin.part")
        }
        fn file(&self) -> PathBuf {
            self.folder.0.join("model.bin")
        }
        fn run(&self, url: &str, progress: &dyn Fn(Step, u64)) -> Result<(), Failure> {
            Downloader {
                agent: &plain(),
                control: &self.control,
                free: &|_| Ok(self.free),
                progress,
                pause: Duration::ZERO,
            }
            .run(&Target {
                url,
                size: self.content.len() as u64,
                sha256: &sha(&self.content),
                part: &self.part(),
                file: &self.file(),
            })
        }
        fn installed(&self) {
            assert!(fs::read(self.file()).expect("installed") == self.content);
            assert!(!self.part().exists());
        }
    }

    #[test]
    fn downloads_checks_and_promotes() {
        let case = Case::new();
        let server = Server::start(vec![full(&case.content)]);
        let steps = Mutex::new(Vec::new());
        case.run(&server.url, &|step, done| {
            steps.lock().expect("steps").push((step, done));
        })
        .expect("download");
        case.installed();
        let steps = steps.into_inner().expect("steps");
        assert_eq!(steps.first(), Some(&(Step::Receiving, 0)));
        assert!(steps.contains(&(Step::Receiving, 400_000)));
        assert!(steps.iter().any(|(step, _)| *step == Step::Checking));
    }

    #[test]
    fn a_dropped_connection_resumes_where_it_stopped() {
        let case = Case::new();
        let server = Server::start(vec![
            cut(&case.content, 150_000),
            partial(&case.content, 100_000, None),
            partial(&case.content, usize::MAX, None),
        ]);
        case.run(&server.url, &|_, _| {}).expect("download");
        case.installed();
        assert_eq!(server.ranges(), [None, Some(150_000), Some(250_000)]);
    }

    #[test]
    fn a_part_left_by_an_earlier_run_continues() {
        let case = Case::new();
        fs::write(case.part(), &case.content[..123_456]).expect("part");
        let server = Server::start(vec![partial(&case.content, usize::MAX, None)]);
        case.run(&server.url, &|_, _| {}).expect("download");
        case.installed();
        assert_eq!(server.ranges(), [Some(123_456)]);

        let case = Case::new();
        fs::write(case.part(), &case.content).expect("part");
        case.run("http://127.0.0.1:1/", &|_, _| {})
            .expect("a complete part needs no request");
        case.installed();
    }

    #[test]
    fn a_server_that_ignores_or_garbles_ranges_starts_over() {
        for replies in [
            |c: &[u8]| vec![full(c)],
            |c: &[u8]| vec![partial(c, usize::MAX, Some("bytes 0-9/400000")), full(c)],
            |c: &[u8]| vec![partial(c, usize::MAX, Some("bytes 1000-399999/*")), full(c)],
            |c: &[u8]| vec![status("416 Range Not Satisfiable"), full(c)],
        ] {
            let case = Case::new();
            fs::write(case.part(), vec![9; 1000]).expect("stale part");
            let replies = replies(&case.content);
            let requests = replies.len();
            let server = Server::start(replies);
            case.run(&server.url, &|_, _| {}).expect("download");
            case.installed();
            assert_eq!(server.ranges().len(), requests);
            assert_eq!(server.ranges()[0], Some(1000));
        }
        let case = Case::new();
        fs::write(case.part(), vec![9; case.content.len() + 5]).expect("oversized part");
        let server = Server::start(vec![full(&case.content)]);
        case.run(&server.url, &|_, _| {}).expect("download");
        case.installed();
        assert_eq!(server.ranges(), [None]);
    }

    #[test]
    fn a_wrong_size_or_checksum_never_installs() {
        let case = Case::new();
        let server = Server::start(vec![full(&content(10)), full(&content(10))]);
        assert!(matches!(
            case.run(&server.url, &|_, _| {}),
            Err(Failure::Error(_))
        ));
        assert!(!case.file().exists());

        let mut damaged = case.content.clone();
        damaged[200_000] ^= 1;
        let server = Server::start(vec![full(&damaged)]);
        let error = case.run(&server.url, &|_, _| {});
        assert!(
            matches!(&error, Err(Failure::Error(e)) if e.contains("damaged")),
            "{error:?}"
        );
        assert!(!case.file().exists() && !case.part().exists());
    }

    #[test]
    fn pausing_keeps_the_part_and_cancelling_removes_it() {
        for cancel in [false, true] {
            let case = Case::new();
            let content = case.content.clone();
            let (stop, control) = (case.control.clone(), case.control.clone());
            let server = Server::start(vec![Box::new(move |stream, _| {
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: 400000\r\n\r\n");
                let _ = stream.write_all(&content[..200_000]);
                thread::sleep(Duration::from_millis(200));
                if cancel {
                    stop.cancel();
                } else {
                    stop.pause();
                }
                let _ = stream.write_all(&content[200_000..200_100]);
                thread::sleep(Duration::from_millis(200));
            })]);
            let result = case.run(&server.url, &|_, _| {});
            assert!(!case.file().exists());
            if cancel {
                assert_eq!(result, Err(Failure::Cancelled));
                assert!(control.cancelled() && !case.part().exists());
            } else {
                assert_eq!(result, Err(Failure::Paused));
                let kept = fs::read(case.part()).expect("part");
                assert!(kept.len() >= 200_000 && case.content.starts_with(&kept));
            }
        }
    }

    #[test]
    fn a_full_disk_stops_before_the_transfer_and_again_on_a_restart() {
        let mut case = Case::new();
        case.free = 1_000_000;
        let error = case.run("http://127.0.0.1:1/", &|_, _| {});
        assert!(
            matches!(&error, Err(Failure::Error(e)) if e.contains("disk space")),
            "{error:?}"
        );

        let case = Case::new();
        fs::write(case.part(), &case.content[..399_000]).expect("part");
        let server = Server::start(vec![full(&case.content)]);
        let checks = AtomicU8::new(0);
        let result = Downloader {
            agent: &plain(),
            control: &case.control,
            free: &|_| {
                Ok(if checks.fetch_add(1, Ordering::Relaxed) == 0 {
                    u64::MAX
                } else {
                    0
                })
            },
            progress: &|_, _| {},
            pause: Duration::ZERO,
        }
        .run(&Target {
            url: &server.url,
            size: 400_000,
            sha256: &sha(&case.content),
            part: &case.part(),
            file: &case.file(),
        });
        assert!(
            matches!(&result, Err(Failure::Error(e)) if e.contains("disk space")),
            "{result:?}"
        );
        assert_eq!(checks.into_inner(), 2);
        assert!(!case.file().exists());
    }

    #[test]
    fn repeated_failures_give_up_and_keep_the_part() {
        let case = Case::new();
        fs::write(case.part(), &case.content[..5000]).expect("part");
        let server = Server::start(
            (0..ATTEMPTS)
                .map(|_| status("503 Service Unavailable"))
                .collect(),
        );
        let error = case.run(&server.url, &|_, _| {});
        assert!(
            matches!(&error, Err(Failure::Error(e)) if e.contains("503")),
            "{error:?}"
        );
        assert_eq!(fs::metadata(case.part()).expect("part").len(), 5000);
        let server = Server::start(vec![status("404 Not Found")]);
        let error = case.run(&server.url, &|_, _| {});
        assert!(
            matches!(&error, Err(Failure::Error(e)) if e.contains("404")),
            "{error:?}"
        );
        assert_eq!(server.ranges().len(), 1, "a refusal isn't retried");
    }

    #[test]
    fn the_real_agent_refuses_plain_http() {
        let case = Case::new();
        let server = Server::start(vec![full(&case.content)]);
        let result = Downloader {
            agent: &agent(),
            control: &case.control,
            free: &|_| Ok(u64::MAX),
            progress: &|_, _| {},
            pause: Duration::ZERO,
        }
        .run(&Target {
            url: &server.url,
            size: 400_000,
            sha256: &sha(&case.content),
            part: &case.part(),
            file: &case.file(),
        });
        assert!(
            matches!(&result, Err(Failure::Error(e)) if e.contains("secure")),
            "{result:?}"
        );
        assert!(server.ranges().is_empty());
    }
}
