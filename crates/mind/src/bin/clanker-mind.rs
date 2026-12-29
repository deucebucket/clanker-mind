//! A local page for talking with a mind and watching it work.
//!
//! ```text
//! clanker-mind <store file> [--repo <path with engine/>] [--outlook full|even|empty] [--port 7717]
//!              [--public <host name>[,<host name>...]] [--reviewed] [--talk <conversations>] [--book <text file>]
//!              [--log <folder>] [--rate <folder>] [--owner-at <host name>[,<host name>...]]
//!              [--visitor-address <header>]
//! ```
//!
//! An empty mind first learns from the `--talk` file (one turn per line, a
//! blank line between conversations) and then from the `--book`.
//!
//! With `--log` a private archive of messages, replies and drafts is kept in
//! the folder, for whoever runs the server to check. The mind never reads it.
//!
//! With `--rate` the owner can say which replies were good and which words were
//! wrong, and the folder holds those ratings and the key that proves who the
//! owner is. The page at `/owner` hands the key to the browser that opens it,
//! and answers only by the names given with `--owner-at`; without it nobody is
//! given the key. Name only addresses that strangers cannot reach.
//!
//! Behind a proxy every visitor has the proxy's address. `--visitor-address`
//! names the header where it puts theirs, such as `CF-Connecting-IP`. Give it
//! only if the proxy always sets that header itself, or visitors can pretend
//! to be somebody new with every remark.
//!
//! With `--public` it listens on every interface and answers requests
//! addressed to one of those host names, for running behind a hosting proxy. Then
//! strangers share one mind, so: a visitor is known by their name plus a key
//! their browser keeps, nobody is shown anyone else, remarks are capped in
//! length and in how fast one address may send them, and nobody can make it
//! read a book.
//!
//! Each connection has its own thread and a fixed time to send its request,
//! so a slow visitor holds up nobody; the mind itself hears one at a time.
//!
//! Listens on 127.0.0.1 only and answers only requests addressed to this
//! machine by a loopback name. Requests that change anything must also
//! carry the header `X-Clanker: 1`, which a page on another site cannot
//! send.

#[path = "clanker-mind/attention.rs"]
mod attention;
#[path = "clanker-mind/cursor.rs"]
mod cursor;
#[path = "clanker-mind/review.rs"]
mod review;
#[path = "clanker-mind/thoughts.rs"]
mod thoughts;
use review::{Review, Reviews};

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[cfg(test)]
use clanker_memory::Part;
use clanker_memory::{Entry, IdleCycle, IdleOutput, Origin, Reflection};
use clanker_mind::{
    Audit, Composed, Disposition, EngineProcess, Meter, Mind, Rating, Ratings, Reply, Side, Tally,
    Usage, Version, KEPT,
};
use clanker_vadugwi::Vadugwi;

const CHANGES: &str = include_str!("../../ui/changes.html");
const TESTS: &str = include_str!("../../ui/tests.html");
const PAGE: &str = include_str!("../../ui/index.html");
const ABOUT: &str = include_str!("../../ui/about.html");
const MAX_BODY: usize = 8 << 20;
const PUBLIC_MAX_BODY: usize = 2000;
const PUBLIC_MAX_REMARK: usize = 400;
/// Connections served at once; more than this are turned away.
const MOST_AT_ONCE: usize = 64;
/// Lines of an earlier talk taken up again. Its subject fades with each line,
/// so older ones would hardly count.
const RESUMED: usize = 12;
/// How long a visitor has to send a whole request.
const PATIENCE: Duration = Duration::from_secs(10);
/// Remarks one address may send in a burst, and how long each takes to earn
/// back.
const BURST: f64 = 10.0;
const EARN_BACK: f64 = 3.0;
/// Addresses remembered before those with nothing owing are forgotten.
const PACED: usize = 4096;

/// How the server is exposed.
#[derive(Default)]
struct Exposure {
    /// The host names requests may be addressed to; `None` means loopback.
    public: Option<Vec<String>>,
    /// The names among them by which the owner is given the key.
    owner_at: Vec<String>,
    /// The header, in lower case, where a proxy puts a visitor's address.
    visitor_address: Option<String>,
}

impl Exposure {
    /// The address a header gives for the visitor, if it is to be believed.
    fn visitor(&self, header: &str, value: &str) -> Option<IpAddr> {
        let named = self.visitor_address.as_deref()?;
        header
            .eq_ignore_ascii_case(named)
            .then(|| value.trim().parse().ok())?
    }

    /// Whether a header shows that a proxy passed the request on, whatever
    /// it says and whether or not that proxy is the one expected.
    fn passed_on(&self, header: &str) -> bool {
        const MARKS: [&str; 6] = [
            "forwarded",
            "via",
            "x-real-ip",
            "true-client-ip",
            "cf-connecting-ip",
            "cf-ray",
        ];
        let header = header.to_ascii_lowercase();
        MARKS.contains(&header.as_str())
            || header.starts_with("x-forwarded")
            || self.visitor_address.as_deref() == Some(&header)
    }

    /// Whether a request to this host may be given the owner's key. One that
    /// came through the proxy is a stranger's, whatever it says.
    fn owner_may_ask(&self, host: &str, through_proxy: bool) -> bool {
        !through_proxy && self.owner_at.iter().any(|name| name == host)
    }

    /// Where a visitor who came through the proxy without encryption is sent.
    fn encrypted(&self, path: &str) -> Option<String> {
        let name = self.public.as_ref()?.first()?;
        path.starts_with('/')
            .then(|| format!("https://{name}{path}"))
    }
}

/// Who an address stands for. One household is commonly given a whole /64 of
/// IPv6 addresses, so those count as one.
fn household(who: IpAddr) -> IpAddr {
    match who.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6((v6.to_bits() >> 64 << 64).into()),
        v4 => v4,
    }
}

/// How fast each address has been sending remarks.
#[derive(Default)]
struct Pace(HashMap<IpAddr, (f64, Instant)>);

impl Pace {
    /// Whether this address may send another remark now; if so it is counted.
    fn allow(&mut self, who: IpAddr, now: Instant) -> bool {
        let who = household(who);
        let left = |&(left, at): &(f64, Instant)| {
            (left + now.saturating_duration_since(at).as_secs_f64() / EARN_BACK).min(BURST)
        };
        if self.0.len() >= PACED {
            self.0.retain(|_, seen| left(seen) < BURST);
        }
        let had = self.0.get(&who).map_or(BURST, left);
        let allowed = had >= 1.0;
        self.0
            .insert(who, (if allowed { had - 1.0 } else { had }, now));
        allowed
    }
}

/// Reads from a visitor until a fixed moment, however slowly they send.
struct Until {
    stream: TcpStream,
    end: Instant,
}

impl Read for Until {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let left = self.end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(into)
    }
}

/// What every connection shares.
// Only the current request can be observed. A random, per-turn capability
// identifies it. No text, person identifier or connection to a journal.
#[derive(Default)]
struct Progress {
    token: String,
    stage: &'static str,
}
impl Progress {
    fn visible(&self, token: &str) -> &'static str {
        if token.len() == 32 && token == self.token {
            self.stage
        } else {
            ""
        }
    }
}

struct Shared {
    progress: Mutex<Progress>,
    mind: Mutex<Mind<EngineProcess>>,
    reflection: Mutex<Option<ReflectionSample>>,
    journal: PathBuf,
    last_turn: Mutex<Instant>,
    reviews: Mutex<Reviews>,
    pace: Mutex<Pace>,
    exposure: Exposure,
    tally: Mutex<Tally>,
    /// Where chats are written down, if they are.
    audit: Option<Audit>,
    /// What the owner thought of replies, if they can say.
    ratings: Option<Mutex<Ratings>>,
    package: Package,
    /// Which Clanker this is.
    version: Version,
}

enum Activity {
    Association(IdleOutput, u32),
    Review(Review),
}

/// Only the display and journal consume these outputs.
struct ReflectionSample {
    recorded: u64,
    tick: u64,
    output: Activity,
    version: String,
    at: Instant,
}

/// Where the parts of the program are, for saying how big they are.
struct Package {
    engine: PathBuf,
    weights: PathBuf,
    /// Bytes of the whole container it is installed in, if it is in one.
    installed: Option<u64>,
}

/// Bytes in the files under `at` that are on the disk numbered `disk`.
fn bytes_under(at: &Path, disk: u64) -> u64 {
    let Ok(entries) = std::fs::read_dir(at) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|e| Some((e.path(), e.path().symlink_metadata().ok()?)))
        .filter(|(_, about)| about.dev() == disk)
        .map(|(path, about)| match about.is_dir() {
            true => bytes_under(&path, disk),
            false => about.len(),
        })
        .sum()
}

fn folder(at: &Path) -> u64 {
    at.metadata()
        .map_or(0, |about| bytes_under(at, about.dev()))
}

/// What the mind says it was taught from, one source to a line, in a file
/// that goes wherever the mind goes: `x.from` beside `x.words`.
fn taught_from(weights: &Path) -> String {
    std::fs::read_to_string(weights.with_extension("from")).unwrap_or_default()
}

/// How big it is and what it has cost to run, for the page about it.
fn facts(shared: &Shared) -> String {
    let (helper, words) = {
        let mind = hold(&shared.mind);
        (mind.reader().id(), mind.memory().len())
    };
    let size = |path: &Path| path.metadata().map_or(0, |about| about.len());
    let now = Meter::start(helper).read();
    let tally = *hold(&shared.tally);
    let (processor, took) = tally.mean().unwrap_or_default();
    let (busy, up) = clanker_mind::since_start(helper).unzip();
    format!(
        "{{{},\"from\":{},\"logged\":{},\"words\":{words},\"weights\":{},\"program\":{},\"engine\":{},\"installed\":{},\"replies\":{},\"processor\":{:.4},\"took\":{:.4},\"busy\":{},\"up\":{:.1},\"cores\":{},\"memory\":{},\"all_memory\":{},\"graphics\":{}}}",
        shared.version.fields(),
        list(taught_from(&shared.package.weights).lines().map(quote)),
        shared.audit.as_ref().map_or(0, |_| KEPT),
        size(&shared.package.weights),
        std::env::current_exe().map_or(0, |path| size(&path)),
        folder(&shared.package.engine),
        shared
            .package
            .installed
            .map_or("null".to_owned(), |n| n.to_string()),
        tally.replies,
        processor.as_secs_f64(),
        took.as_secs_f64(),
        busy.map_or("null".to_owned(), |b| format!("{:.2}", b.as_secs_f64())),
        up.unwrap_or_default().as_secs_f64(),
        now.cores,
        now.memory,
        now.all_memory,
        now.graphics
    )
}

/// A thread that died holding the lock may have left the state half
/// changed: stop, and be started again from what is saved.
fn hold<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|_| {
        eprintln!("a request died part way: stopping");
        std::process::exit(1)
    })
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut reviewed = false;
    let mut store = None;
    let mut repo = PathBuf::from(".");
    let mut disposition = Disposition::HALF_FULL;
    let mut port = 7717u16;
    let mut exposure = Exposure::default();
    let (mut talk, mut book, mut log, mut rate) = (None, None, None, None);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| bad(&format!("{arg} needs a value")))
        };
        match arg.as_str() {
            "--repo" => repo = PathBuf::from(value()?),
            "--port" => port = value()?.parse().map_err(|_| bad("--port needs a number"))?,
            "--public" => {
                let names = value()?.to_ascii_lowercase();
                exposure.public = Some(names.split(',').map(str::to_owned).collect());
            }
            "--owner-at" => {
                let names = value()?.to_ascii_lowercase();
                exposure.owner_at = names.split(',').map(str::to_owned).collect();
            }
            "--visitor-address" => {
                exposure.visitor_address = Some(value()?.to_ascii_lowercase());
            }
            "--reviewed" => reviewed = true,
            "--talk" => talk = Some(PathBuf::from(value()?)),
            "--rate" => rate = Some(PathBuf::from(value()?)),
            "--log" => log = Some(PathBuf::from(value()?)),
            "--book" => book = Some(PathBuf::from(value()?)),
            "--outlook" => {
                disposition = match value()?.as_str() {
                    "full" => Disposition::HALF_FULL,
                    "even" => Disposition::EVEN,
                    "empty" => Disposition::HALF_EMPTY,
                    _ => return Err(bad("--outlook is full, even or empty")),
                }
            }
            _ => store = Some(PathBuf::from(arg)),
        }
    }
    let store = store.ok_or_else(|| bad("give the path of the memory file to open or create"))?;
    if !reviewed && (talk.is_some() || book.is_some()) {
        return Err(bad("review the source for complete sentences in context and pass --reviewed with --talk or --book"));
    }
    let reader = EngineProcess::start(&repo)?;
    let mut mind =
        Mind::open(&store, reader, disposition, true).map_err(|e| bad(&format!("{e:?}")))?;

    if mind.memory().is_empty() {
        if let Some(path) = talk {
            mind.overhear_all(&repo, &std::fs::read_to_string(path)?, 4)?;
        }
        if let Some(path) = book {
            mind.read_book(&std::fs::read_to_string(path)?)?;
        }
    }
    mind.exclude_chat_examples();
    // Compare with the pre-start files. Registering the name can rewrite
    // fresh weights even when no conversation has taken place.
    let bank = attention::bank(&store);
    mind.know_self("name", "Clanker")?;
    let address = if exposure.public.is_some() {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let listener = TcpListener::bind((address, port))?;
    let port = listener.local_addr()?.port();
    println!(
        "mind open at {} holding {} words",
        store.display(),
        mind.memory().len()
    );
    println!("http://{address}:{port}/");
    let version = Version::of(&std::env::current_exe()?, &repo.join("engine"), &store)?;
    println!("version {}, taught {}", version.program, version.taught);
    let shared = Shared {
        progress: Mutex::default(),
        mind: Mutex::new(mind),
        reflection: Mutex::new(None),
        last_turn: Mutex::new(Instant::now()),
        reviews: Mutex::new(Reviews::default()),
        journal: store.with_file_name({
            let mut name = store
                .file_name()
                .ok_or_else(|| bad("missing weights name"))?
                .to_owned();
            name.push(".thoughts");
            name
        }),
        pace: Mutex::default(),
        exposure,
        tally: Mutex::default(),
        audit: log.map(Audit::open).transpose()?,
        ratings: rate
            .map(|folder| Ratings::open(&folder, since_1970()).map(Mutex::new))
            .transpose()?,
        package: Package {
            engine: repo.join("engine"),
            weights: store,
            installed: Path::new("/.dockerenv")
                .exists()
                .then(|| folder(Path::new("/"))),
        },
        version,
    };
    let initial_epoch = *hold(&shared.last_turn);
    let busy = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|threads| {
        use std::sync::atomic::Ordering::SeqCst;
        let (shared, busy) = (&shared, &busy);
        let _reflector = std::thread::Builder::new()
            .name("idle-reflection".to_owned())
            .spawn_scoped(threads, move || {
                // The same weights and sequence of inputs produce the same
                // exploration. Wall time is only metadata and a nap clock.
                let position = shared.journal.with_extension("cursor");
                let mut tick = cursor::load(&position).unwrap_or_else(|e| {
                    eprintln!("idle cursor unavailable, starting at zero: {e}");
                    0
                });
                let (mut cycle, mut offset) = attention::load(
                    &position.with_extension("attention"),
                    bank,
                    tick,
                    hold(&shared.mind).memory(),
                    since_1970(),
                )
                .unwrap_or_default();
                let mut epoch = initial_epoch;
                loop {
                    std::thread::sleep(Duration::from_secs(3));
                    if busy.load(SeqCst) != 0 {
                        continue;
                    }
                    let Ok(mind) = shared.mind.try_lock() else {
                        continue;
                    };
                    if busy.load(SeqCst) != 0 {
                        continue;
                    }
                    tick = tick.saturating_add(1);
                    let last = *hold(&shared.last_turn);
                    if epoch != last {
                        cycle = IdleCycle::default();
                        epoch = last;
                        offset = Duration::ZERO;
                    }
                    let at = since_1970();
                    // Give observed surprises priority over free association.
                    // Only numbers cross from an earlier turn into this review.
                    let review = hold(&shared.reviews).next(mind.learned_contagion());
                    let quiet = offset + last.elapsed();
                    let output = if let Some(review) = review {
                        cycle = IdleCycle::default();
                        Some(Activity::Review(review))
                    } else {
                        cycle.step(mind.memory(), tick, at, quiet).map(|out| {
                            let endings = mind.memory().ending_count(&out.thought.fragment);
                            Activity::Association(out, endings)
                        })
                    };
                    let cues = cycle.attention(mind.memory());
                    drop(mind);
                    // Save silent steps too. The cue file only applies to
                    // this exact counter, bank and uninterrupted turn.
                    if let Err(e) = cursor::save(&position, tick) {
                        eprintln!("idle cursor unavailable: {e}");
                    } else if let (Some(id), Some(cues)) =
                        (attention::bank(&shared.package.weights), cues)
                    {
                        if let Err(e) = attention::save(shared, epoch, id, tick, quiet, cues) {
                            eprintln!("idle attention unavailable: {e}");
                        }
                    }
                    let Some(output) = output else { continue };
                    let sample = ReflectionSample {
                        recorded: at,
                        tick,
                        output,
                        version: shared.version.program.clone(),
                        at: Instant::now(),
                    };
                    // Disk latency cannot hold up a turn. A chat arriving
                    // during the write supersedes this sample on screen.
                    if let Err(e) = thoughts::append(&shared.journal, at, &sample) {
                        eprintln!("idle log unavailable: {e}");
                    }
                    if let (Some(audit), Activity::Review(r)) = (&shared.audit, &sample.output) {
                        if let Some(key) = &r.key {
                            if let Err(e) = audit.decision(
                                key,
                                at,
                                r.alternative,
                                [r.alternatives as f64, r.miss, r.shift, r.margin],
                            ) {
                                eprintln!("private comparison unavailable: {e}");
                            }
                        }
                    }
                    let guard = hold(&shared.last_turn);
                    if *guard == epoch {
                        *hold(&shared.reflection) = Some(sample);
                    }
                }
            });
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            if busy.load(SeqCst) >= MOST_AT_ONCE {
                continue;
            }
            busy.fetch_add(1, SeqCst);
            let started = std::thread::Builder::new().spawn_scoped(threads, move || {
                if let Err(e) = serve(stream, shared) {
                    eprintln!("request failed: {e}");
                }
                busy.fetch_sub(1, SeqCst);
            });
            if started.is_err() {
                busy.fetch_sub(1, SeqCst);
            }
        }
    });
    Ok(())
}

/// Thousandths of a second since 1970, which no restart can turn back.
fn since_1970() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_millis() as u64)
}

fn bad(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.to_owned())
}

fn serve(stream: TcpStream, shared: &Shared) -> io::Result<()> {
    let exposure = &shared.exposure;
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut reader = BufReader::new(Until {
        stream: stream.try_clone()?,
        end: Instant::now() + PATIENCE,
    });
    let mut from = stream.peer_addr()?.ip();
    // The request line and headers together may not exceed this.
    let mut head = io::Read::take(&mut reader, 16 * 1024);
    let mut line = String::new();
    head.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let (method, path) = (method.to_owned(), path.to_owned());
    let port = stream.local_addr()?.port();
    let mut reviewed = false;
    let (mut length, mut trusted, mut local) = (0usize, false, false);
    let mut flow_token = String::new();
    let (mut key, mut owner) = (String::new(), String::new());
    let (mut asked_for, mut forwarded, mut plain) = (String::new(), false, false);
    loop {
        let mut header = String::new();
        if head.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if head.limit() == 0 {
            return respond(
                stream,
                "431 Request Header Fields Too Large",
                "text/plain",
                "request head too large",
            );
        }
        if let Some((name, value)) = header.split_once(':') {
            forwarded |= exposure.passed_on(name);
            match name.to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().unwrap_or(0),
                "x-clanker-reviewed" => reviewed = value.trim() == "1",
                "x-clanker" => trusted = value.trim() == "1",
                "x-clanker-flow"
                    if value.trim().len() == 32
                        && value.trim().bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    flow_token = value.trim().to_owned()
                }
                "x-clanker-key" => {
                    key = value
                        .trim()
                        .chars()
                        .filter(char::is_ascii_hexdigit)
                        .take(16)
                        .collect();
                }
                "x-clanker-owner" => owner = value.trim().to_owned(),
                "host" => {
                    let host = value.trim().to_ascii_lowercase();
                    local = match &exposure.public {
                        Some(names) => names.contains(&host),
                        None => {
                            host == format!("127.0.0.1:{port}")
                                || host == format!("localhost:{port}")
                        }
                    };
                    asked_for = host;
                }
                "x-forwarded-proto" => plain = value.trim().eq_ignore_ascii_case("http"),
                header => {
                    if let Some(visitor) = exposure.visitor(header, value) {
                        from = visitor;
                    }
                }
            }
        }
    }
    // A page on another site can point its own name at this address; only
    // requests that name this machine are answered.
    if !local {
        return respond(stream, "403 Forbidden", "text/plain", "bad host");
    }
    if forwarded && plain {
        return match exposure.encrypted(&path) {
            Some(to) => redirect(stream, "308 Permanent Redirect", &to),
            None => respond(stream, "400 Bad Request", "text/plain", "bad path"),
        };
    }
    let public = exposure.public.is_some();
    if length > if public { PUBLIC_MAX_BODY } else { MAX_BODY } {
        return respond(stream, "413 Payload Too Large", "text/plain", "too large");
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    let body = String::from_utf8_lossy(&body);

    match (method.as_str(), path.as_str()) {
        ("GET", "/") => {
            let mut page = PAGE
                .replace("__MIND_BUILD__", &shared.version.program)
                .replace("/*FLOW_STYLE*/", include_str!("../../ui/flow.css"))
                .replace("/*MOOD*/", include_str!("../../ui/mood.js"))
                .replace("/*CIRCUIT*/", include_str!("../../ui/circuit.js"))
                .replace("/*THOUGHT_CARD*/", include_str!("../../ui/thought-card.js"))
                .replace("/*FLOW_VIEW*/", include_str!("../../ui/flow.js"));
            if shared.audit.is_none() {
                page=page.replace("Chats, names, replies, and drafts are saved for up to 90 days for owner review. ","");
            }
            show(stream, &page)
        }
        ("GET", "/owner") => match (&shared.ratings, &exposure.public) {
            (Some(ratings), Some(names)) if exposure.owner_may_ask(&asked_for, forwarded) => {
                let to = format!("https://{}/#owner={}", names[0], hold(ratings).key());
                redirect(stream, "303 See Other", &to)
            }
            _ => respond(stream, "404 Not Found", "text/plain", "not found"),
        },
        ("GET", "/review") => show(stream, include_str!("../../ui/archive.html")),
        ("GET", "/changes") => show(
            stream,
            &CHANGES.replace("__MIND_BUILD__", &shared.version.program),
        ),
        ("GET", "/tests") => show(stream, TESTS),
        ("GET", "/about") => show(
            stream,
            &ABOUT.replace("__MIND_BUILD__", &shared.version.program),
        ),
        ("GET", "/mechanism-v1.webp") => send(
            stream,
            "200 OK",
            "image/webp",
            NOTHING_ELSE,
            include_bytes!("../../ui/mechanism.webp"),
        ),
        ("GET", "/test-results.json") => respond(
            stream,
            "200 OK",
            "application/json",
            include_str!("../../ui/web.json"),
        ),
        ("GET", "/facts") => respond(stream, "200 OK", "application/json", &facts(shared)),
        ("GET", route) if route == "/thoughts" || route.starts_with("/thoughts?before=") => {
            let before = match route
                .strip_prefix("/thoughts?before=")
                .map(str::parse::<u64>)
                .transpose()
            {
                Ok(cursor) => cursor,
                Err(_) => return respond(stream, "400 Bad Request", "text/plain", "bad cursor"),
            };
            match thoughts::page(&shared.journal, before) {
                Ok(page) => respond(stream, "200 OK", "application/json", &page),
                Err(_) => respond(
                    stream,
                    "503 Service Unavailable",
                    "text/plain",
                    "log unavailable",
                ),
            }
        }
        ("GET", "/flow") => {
            let stage = hold(&shared.progress).visible(&flow_token);
            respond(stream, "200 OK", "text/plain", stage)
        }
        ("GET", "/reflection") => respond(
            stream,
            "200 OK",
            "application/json",
            &reflection_json(&hold(&shared.reflection)),
        ),
        ("GET", "/state") => respond(
            stream,
            "200 OK",
            "application/json",
            &state(&hold(&shared.mind), &shared.version, public, None),
        ),
        ("POST", _) if !trusted => {
            respond(stream, "403 Forbidden", "text/plain", "missing X-Clanker")
        }
        ("POST", "/rate" | "/archive" | "/review-vote") => {
            let Some(ratings) = &shared.ratings else {
                return respond(stream, "404 Not Found", "text/plain", "not found");
            };
            if !hold(ratings).is_owner(&owner) {
                // Guessing is as slow as talking.
                let slow = !hold(&shared.pace).allow(from, Instant::now());
                let status = if slow {
                    "429 Too Many Requests"
                } else {
                    "403 Forbidden"
                };
                return respond(stream, status, "text/plain", "only the owner can rate");
            }
            if path != "/rate" {
                let Some(audit) = &shared.audit else {
                    return respond(stream, "404 Not Found", "text/plain", "archive disabled");
                };
                let result = if path == "/archive" {
                    audit.page(&body).map(|page| {
                        let rows = list(page.rows.into_iter().map(|row| {
                            let vote = row.vote.as_deref().map_or_else(|| "null".into(), quote);
                            format!(
                                r#"{{"key":{},"line":{},"vote":{vote},"review":{}}}"#,
                                quote(&row.key),
                                quote(&row.line),
                                row.review.as_deref().map_or_else(|| "null".into(), quote)
                            )
                        }));
                        let before = page.before.as_deref().map_or_else(|| "null".into(), quote);
                        format!(r#"{{"rows":{rows},"before":{before}}}"#)
                    })
                } else {
                    let Some((key, choice)) = body.split_once(' ') else {
                        return respond(stream, "400 Bad Request", "text/plain", "invalid vote");
                    };
                    audit.vote(key, choice).map(|()| "true".to_owned())
                };
                return match result {
                    Ok(data) => respond(stream, "200 OK", "application/json", &data),
                    Err(e) if e.kind() == io::ErrorKind::InvalidInput => respond(
                        stream,
                        "400 Bad Request",
                        "text/plain",
                        "invalid archive request",
                    ),
                    Err(_) => respond(
                        stream,
                        "500 Internal Server Error",
                        "text/plain",
                        "archive unavailable",
                    ),
                };
            }
            let Some(rating) = Rating::parse(&body) else {
                return respond(stream, "400 Bad Request", "text/plain", "not a rating");
            };
            match hold(ratings).rate(&rating, &shared.version)? {
                Some(exchange) => {
                    if let (Some(audit), Some(key)) = (&shared.audit, exchange.archive) {
                        let decision = match rating.good {
                            Some(true) => "good",
                            Some(false) => "bad",
                            None => "none",
                        };
                        if audit.vote(&key, decision).is_err() {
                            return respond(
                                stream,
                                "500 Internal Server Error",
                                "text/plain",
                                "archive vote failed",
                            );
                        }
                    }
                    respond(stream, "200 OK", "text/plain", "kept")
                }
                None => respond(
                    stream,
                    "404 Not Found",
                    "text/plain",
                    "that reply is too old to rate",
                ),
            }
        }
        ("POST", "/hear") => {
            let (name, text) = body.split_once('\n').unwrap_or(("visitor", &body));
            let (name, text) = (name.trim(), text.trim());
            if name.is_empty() || text.is_empty() {
                return respond(stream, "400 Bad Request", "text/plain", "say who and what");
            }
            let short = !public || text.chars().count() <= PUBLIC_MAX_REMARK;
            let Some(who) = person(name, &key, public).filter(|_| short) else {
                return respond(
                    stream,
                    "400 Bad Request",
                    "text/plain",
                    "too long, or no key",
                );
            };
            if public && !hold(&shared.pace).allow(from, Instant::now()) {
                return respond(
                    stream,
                    "429 Too Many Requests",
                    "text/plain",
                    "that is a lot at once, wait a few seconds",
                );
            }
            let mut mind = hold(&shared.mind);
            // Invalidate an in-flight dream before doing any turn work.
            wake(shared);
            let turns_before = mind.turns_learned_from();
            let ties_before = mind.memory().talk_ties();
            let meter = Meter::start(mind.reader().id());
            // Report the parser's pre-turn evidence, including repeated
            // words in different positions. Its tokenizer differs from the
            // affect engine, so never align the two arrays by index.
            let roles = list(
                text.split_inclusive(['.', '!', '?', ';'])
                    .flat_map(|sentence| mind.memory().parse(sentence).words)
                    .map(|tag| {
                        format!(
                            "[{},{},{}]",
                            quote(&tag.word),
                            quote(tag.part.name()),
                            tag.sure
                        )
                    }),
            );
            let prior = mind.backdrop(&who);
            let inquiry = mind.inquiry(&who, text);
            let mut stages = Vec::with_capacity(10);
            let watching = !flow_token.is_empty();
            if watching {
                hold(&shared.progress).token = flow_token;
            }
            let result = mind.hear_observed(&who, text, |stage| {
                stages.push((stage, Instant::now()));
                if watching {
                    hold(&shared.progress).stage = stage;
                }
            });
            let ended = Instant::now();
            if watching {
                *hold(&shared.progress) = Progress::default();
            }
            let reply = result?;
            let flow = list(stages.iter().enumerate().map(|(i, (name, start))| {
                let end = stages.get(i + 1).map_or(ended, |x| x.1);
                format!(r#"["{name}",{}]"#, end.duration_since(*start).as_micros())
            }));
            let views =
                mind.memory()
                    .web_views(&who, text, &prior.topic, prior.tint(reply.heard.felt));
            let web = web_json(&views, &prior);
            let matches = list(reply.drafts.iter().enumerate().filter_map(|(index, d)| {
                let n = mind.question_overlap(&inquiry, &d.text);
                (n > 0).then(|| index.to_string())
            }));
            let input = format!(
                r#"{{"flow":{flow},"boundary":"{}","prior":{},"questions":{matches},"voice_training":false,"prior_turns":{},"recent":{},"mean":{}}}"#,
                inquiry.gap,
                inquiry.prior,
                prior.count,
                prior.recent.len(),
                prior.mean.map_or_else(|| "null".to_owned(), coord)
            );
            let measured = mind.turns_learned_from() > turns_before;
            hold(&shared.reviews).observe(&who, &reply, measured);
            let ties_added = mind.memory().talk_ties().saturating_sub(ties_before);
            let used = meter.read();
            hold(&shared.tally).add(&used);
            let parts = list(reply.landed.words.iter().map(|w| {
                let entry = mind.memory().entry(&w.word);
                token_part(
                    &w.word,
                    &w.class.name().to_lowercase().replace('_', " "),
                    w.phase.name(),
                    entry.as_ref(),
                )
            }));
            let id = match (&shared.ratings, &reply.said) {
                (Some(ratings), Some(said)) => hold(ratings).said(&said.text).to_string(),
                _ => "null".to_owned(),
            };
            let fields = reply_fields(&reply);
            let json = format!(
                "{{\"id\":{id},\"input\":{input},\"web\":{web},\"parts\":{parts},\"roles\":{roles},\"used\":{},\"reply\":{},\"state\":{},\"measured\":{measured},\"ties_added\":{ties_added}}}",
                usage(&used),
                format_args!("{{\"heard\":{},{fields}}}",coord(reply.heard.felt)),
                state(&mind, &shared.version, public, Some(&who))
            );
            // Serialize appends in the same order as hearing, before releasing
            // the mind. No conversation text crosses into the public journal.
            if let Some(audit) = &shared.audit {
                let chosen = reply
                    .said
                    .as_ref()
                    .and_then(|s| reply.drafts.iter().rposition(|d| d == s))
                    .map_or_else(|| "null".to_owned(), |i| i.to_string());
                let line = format!(
                    r#"{},"id":{id},"name":{},"visitor":{},"heard":{},"reading":{},"chosen":{chosen},{fields},"input":{input},"roles":{roles},"input_words":{},"reply_words":{},"draft_count":{},"used":{}"#,
                    shared.version.fields(),
                    quote(shown(&who, public)),
                    quote(&clanker_mind::mask(&key)),
                    quote(text),
                    coord(reply.heard.felt),
                    text.split_whitespace().count(),
                    reply
                        .said
                        .as_ref()
                        .map_or(0, |d| d.text.split_whitespace().count()),
                    reply.drafts.len(),
                    usage(&used)
                );
                match audit.record(&line) {
                    Ok(location) => {
                        hold(&shared.reviews).link(&who, &location);
                        if let (Some(ratings), Ok(n)) = (&shared.ratings, id.parse::<u64>()) {
                            hold(ratings).archived(n, location);
                        }
                    }
                    Err(e) => eprintln!("a chat was not archived: {e}"),
                }
            }
            drop(mind);
            respond(stream, "200 OK", "application/json", &json)
        }
        ("POST", "/new" | "/resume") => {
            let (name, lines) = body.split_once('\n').unwrap_or((&body, ""));
            let Some(who) = person(name.trim(), &key, public).filter(|w| !w.is_empty()) else {
                return respond(stream, "400 Bad Request", "text/plain", "say who");
            };
            if public && !hold(&shared.pace).allow(from, Instant::now()) {
                return respond(
                    stream,
                    "429 Too Many Requests",
                    "text/plain",
                    "that is a lot at once, wait a few seconds",
                );
            }
            let lines = lines_of(lines);
            let mut mind = hold(&shared.mind);
            hold(&shared.reviews).clear(&who);
            let done = if path == "/new" {
                mind.begin(&who)?;
                true
            } else {
                mind.resume(&who, &lines)?
            };
            if let Some(audit) = shared.audit.as_ref().filter(|_| done) {
                let line = format!(
                    r#"{},"name":{},"visitor":{},"began":{},"history_lines":{}"#,
                    shared.version.fields(),
                    quote(shown(&who, public)),
                    quote(&clanker_mind::mask(&key)),
                    path == "/new",
                    lines.len()
                );
                if let Err(e) = audit.write(&line) {
                    eprintln!("a chat was not logged: {e}");
                }
            }
            drop(mind);
            let done = if done { "true" } else { "false" };
            respond(stream, "200 OK", "application/json", done)
        }
        ("POST", "/read") if public => respond(
            stream,
            "403 Forbidden",
            "text/plain",
            "reading is off on the public page",
        ),
        ("POST", "/read") if !reviewed => respond(
            stream,
            "400 Bad Request",
            "text/plain",
            "review the text for complete sentences in context first",
        ),
        ("POST", "/read") => {
            if body.trim().is_empty() {
                return respond(stream, "400 Bad Request", "text/plain", "give a text");
            }
            let mut mind = hold(&shared.mind);
            wake(shared);
            let read = mind.read_book(&body)?;
            let json = format!(
                "{{\"read\":{read},\"state\":{}}}",
                state(&mind, &shared.version, public, None)
            );
            drop(mind);
            respond(stream, "200 OK", "application/json", &json)
        }
        _ => respond(stream, "404 Not Found", "text/plain", "not found"),
    }
}

/// Who somebody is to the mind. Strangers can pick any name, so in public a
/// person is their name and the key their own browser holds: nobody can ask
/// for someone else's memories by typing their name.
fn person(name: &str, key: &str, public: bool) -> Option<String> {
    if !public {
        return Some(name.to_owned());
    }
    let name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(24)
        .collect();
    (key.len() >= 16).then(|| format!("{}#{key}", name.trim()))
}

/// The end of a talk as a page hands it back: each line opens with `<` if the
/// mind said it and `>` if they did.
fn lines_of(text: &str) -> Vec<(Side, &str)> {
    let line = |line| -> Option<(Side, &str)> {
        let (side, said) = match str::split_at_checked(line, 1)? {
            ("<", said) => (Side::Mind, said),
            (">", said) => (Side::Them, said),
            _ => return None,
        };
        let short = said.chars().count() <= PUBLIC_MAX_REMARK;
        (short && !said.trim().is_empty()).then_some((side, said.trim()))
    };
    let all: Vec<_> = text.lines().filter_map(line).collect();
    all[all.len().saturating_sub(RESUMED)..].to_vec()
}

/// Sent with everything: keep to encryption, take the type as given, tell other
/// sites nothing, and never be shown inside one.
const GUARDS: &str = "Strict-Transport-Security: max-age=31536000\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nCross-Origin-Opener-Policy: same-origin\r\nPermissions-Policy: camera=(), microphone=(), geolocation=()\r\nCache-Control: no-store\r\nConnection: close\r\n";
const NOTHING_ELSE: &str = "default-src 'none'; frame-ancestors 'none'";

fn respond(stream: TcpStream, status: &str, kind: &str, body: &str) -> io::Result<()> {
    send(stream, status, kind, NOTHING_ELSE, body.as_bytes())
}

fn send(
    mut stream: TcpStream,
    status: &str,
    kind: &str,
    policy: &str,
    body: &[u8],
) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nContent-Security-Policy: {policy}\r\n{GUARDS}\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

/// A page whose own script runs, and no other: the script carries a mark that
/// is new each time, and the browser is told to run only what carries it.
fn show(stream: TcpStream, page: &str) -> io::Result<()> {
    let mut random = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    let mark: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let policy = format!(
        "default-src 'none'; script-src 'nonce-{mark}'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'"
    );
    let page = page.replacen("<script>", &format!("<script nonce=\"{mark}\">"), 1);
    send(
        stream,
        "200 OK",
        "text/html; charset=utf-8",
        &policy,
        page.as_bytes(),
    )
}

fn redirect(mut stream: TcpStream, status: &str, to: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nLocation: {to}\r\nContent-Length: 0\r\n{GUARDS}\r\n"
    )
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn coord(v: Vadugwi) -> String {
    format!("{:?}", v.to_bytes())
}

fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}

/// The engine's contextual class is distinct from the learned sentence job.
/// `category_evidence` lists only observed grammatical evidence; `known`
/// tells an unseen word from a known word with no settled evidence.
fn token_part(word: &str, class: &str, phase: &str, entry: Option<&Entry>) -> String {
    let seen = entry.map_or(0, |e| e.weight);
    let evidence = entry.map_or_else(
        || "[]".to_owned(),
        |e| {
            list(
                e.could_be
                    .iter()
                    .map(|(part, count)| format!("[{},{}]", quote(part.name()), count)),
            )
        },
    );
    format!(
        "[{},{},{seen},{},{evidence},{}]",
        quote(word),
        quote(class),
        quote(phase),
        entry.is_some()
    )
}

fn web_json(views: &[clanker_memory::WebView], prior: &clanker_mind::Backdrop) -> String {
    if views.is_empty() {
        return "null".into();
    }
    let cues = list(views.iter().map(|v| quote(&v.focus)));
    let fields = |v: &clanker_memory::WebView| {
        let edges=list(v.edges.iter().map(|e|format!(r#"{{"a":{},"b":{},"base":{},"context":{},"shared":{},"fit":{},"support":{},"personal":{}}}"#, quote(&e.a),quote(&e.b),e.base,e.context,e.shared,e.fit,e.support,e.personal)));
        format!(
            r#""focus":{},"cues":{cues},"edges":{edges}"#,
            quote(&v.focus)
        )
    };
    let all = list(views.iter().map(|v| format!("{{{}}}", fields(v))));
    format!(
        r#"{{{},"views":{all},"prior_turns":{},"recent":{},"mean":{}}}"#,
        fields(&views[0]),
        prior.count,
        prior.recent.len(),
        prior.mean.map_or_else(|| "null".to_owned(), coord)
    )
}

fn draft(c: &Composed) -> String {
    let contributions = format!(
        "{{{}}}",
        c.contributions()
            .into_iter()
            .map(|(name, value)| format!("{}:{value}", quote(name)))
            .collect::<Vec<_>>()
            .join(",")
    );
    format!(
        "{{\"text\":{},\"reading\":{},\"predicted\":{},\"progress\":{:.4},\"fit\":{:.4},\"suits\":{:.4},\"steers\":{:.4},\"answers\":{:.4},\"keeps\":{:.4},\"agrees\":{:.4},\"worth\":{},\"contributions\":{contributions}}}",
        quote(&c.text),
        coord(c.reading),
        coord(c.predicted),
        c.progress,
        c.fit,
        c.suits,
        c.steers,
        c.answers,
        c.keeps,
        c.agrees,
        c.worth()
    )
}

fn reply_fields(r: &Reply) -> String {
    let recalled = list(r.recalled.iter().map(|w| {
        format!(
            "{{\"word\":{},\"via\":{},\"strength\":{:.4},\"feeling\":{},\"theirs\":{}}}",
            quote(&w.word),
            quote(&w.via),
            w.strength,
            coord(w.feeling),
            w.theirs
        )
    }));
    let minded = list(
        r.minded
            .iter()
            .map(|(word, share)| format!("{{\"word\":{},\"share\":{share:.4}}}", quote(word))),
    );
    format!(
        "\"landed\":{},\"speaker\":{},\"own\":{},\"wanted\":{},\"said\":{},\"filled\":{},\"recalled\":{recalled},\"minded\":{minded},\"drafts\":{}",
        coord(r.landed.felt),
        coord(r.speaker),
        coord(r.own),
        r.wanted.map_or("null".to_owned(), coord),
        r.said.as_ref().map_or("null".to_owned(), draft),
        r.filled.as_ref().map_or("null".to_owned(), |t| quote(t)),
        list(r.drafts.iter().map(draft))
    )
}

fn usage(u: &Usage) -> String {
    format!(
        "{{\"processor\":{},\"took\":{:.4},\"cores\":{},\"memory\":{},\"all_memory\":{},\"graphics\":{}}}",
        u.processor
            .map_or("null".to_owned(), |p| format!("{:.4}", p.as_secs_f64())),
        u.took.as_secs_f64(),
        u.cores,
        u.memory,
        u.all_memory,
        u.graphics
    )
}

/// In public a person's id carries their browser's key; only the name part
/// is ever sent back.
fn shown(who: &str, public: bool) -> &str {
    if public {
        who.rsplit_once('#').map_or(who, |(name, _)| name)
    } else {
        who
    }
}

fn state(
    mind: &Mind<EngineProcess>,
    version: &Version,
    public: bool,
    caller: Option<&str>,
) -> String {
    let memory = mind.memory();
    let known = memory.people().count();
    let understood = memory.understood();
    let people = list(
        memory
            .people()
            .filter(|who| !public || caller == Some(*who))
            .map(|who| {
                format!(
                    "{{\"name\":{},\"remarks\":{},\"state\":{},\"about\":{}}}",
                    quote(shown(who, public)),
                    memory.remarks_by(who),
                    mind.state_of(who).map_or("null".to_owned(), coord),
                    list(memory.about(who, 6).into_iter().map(|(w, _)| quote(&w)))
                )
            }),
    );
    let d = mind.disposition();
    format!(
        "{{{},\"public\":{public},\"words\":{},\"known\":{known},\"understood\":{understood},\"own\":{},\"baseline\":{},\"outlook\":{},\"turns\":{},\"carry\":{:?},\"people\":{people}}}",
        version.fields(),
        memory.len(),
        coord(mind.own()),
        coord(d.baseline),
        d.outlook,
        mind.turns_learned_from(),
        mind.learned_contagion()
    )
}

fn wake(shared: &Shared) {
    let mut epoch = hold(&shared.last_turn);
    *epoch = Instant::now();
    attention::clear(shared);
    *hold(&shared.reflection) = None;
}

fn reflection_json(sample: &Option<ReflectionSample>) -> String {
    match sample {
        Some(sample) => {
            let tick=sample.tick;
            let recorded=sample.recorded;
            let age=sample.at.elapsed().as_millis();
            let fields=match &sample.output{
                Activity::Association(out,endings)=>thoughts::fields(out,*endings,&sample.version),
                Activity::Review(review)=>thoughts::review_fields(review,&sample.version),
            };
            format!(r#"{{"tick":{tick},{fields},"at":{recorded},"age_ms":{age}}}"#)
        },
        None => r#"{"tick":0,"checked":0,"inferred":0,"strength":0,"path":[],"fragment":[],"age_ms":null}"#.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_trusted_unless_it_was_asked_for() {
        let plain = Exposure {
            public: Some(vec!["a.example".to_owned(), "b.example".to_owned()]),
            ..Exposure::default()
        };
        for header in ["cf-connecting-ip", "x-forwarded-for", "x-real-ip"] {
            assert_eq!(plain.visitor(header, "203.0.113.9"), None);
            assert!(plain.passed_on(header));
        }
        for host in ["a.example", "b.example", "", "localhost"] {
            assert!(!plain.owner_may_ask(host, false));
        }

        let told = Exposure {
            owner_at: vec!["b.example".to_owned()],
            visitor_address: Some("cf-connecting-ip".to_owned()),
            ..plain
        };
        let visitor: IpAddr = "203.0.113.9".parse().unwrap();
        assert_eq!(
            told.visitor("cf-connecting-ip", " 203.0.113.9 "),
            Some(visitor)
        );
        assert_eq!(told.visitor("cf-connecting-ip", "nonsense"), None);
        assert!(told.passed_on("CF-Connecting-IP") && !told.passed_on("host"));
        assert_eq!(told.visitor("x-forwarded-for", "203.0.113.9"), None);
        assert_eq!(
            told.encrypted("/about").as_deref(),
            Some("https://a.example/about")
        );
        assert_eq!(told.encrypted("@evil.example/"), None);
        assert!(told.owner_may_ask("b.example", false));
        assert!(!told.owner_may_ask("b.example", true));
        assert!(!told.owner_may_ask("a.example", false));
    }

    #[test]
    fn reflection_metrics_are_numeric_and_age_is_null_until_sampled() {
        assert_eq!(
            reflection_json(&None),
            "{\"tick\":0,\"checked\":0,\"inferred\":0,\"strength\":0,\"path\":[],\"fragment\":[],\"age_ms\":null}"
        );
        let sample = Some(ReflectionSample {
            recorded: 1234,
            tick: 7,
            version: "test".into(),
            output: Activity::Association(
                IdleOutput {
                    origin: Origin::Explore,
                    dreaming: false,
                    links: [2, 4],
                    orders: vec![],
                    triples: Some(vec![]),
                    prior_at: 0,
                    thought: Reflection {
                        checked: 12,
                        inferred: 3,
                        strength: 0.25,
                        path: vec!["start".to_owned(), "mid\"\nword".to_owned()],
                        fragment: vec!["end".to_owned()],
                    },
                },
                0,
            ),
            at: Instant::now(),
        });
        let json = reflection_json(&sample);
        assert!(json.contains("\"at\":1234,"));
        assert!(json.starts_with("{\"tick\":7,\"checked\":12,\"inferred\":3,\"strength\":0.25,"));
        assert!(json.contains("\"path\":[\"start\",\"mid\\\"\\nword\"]"));
        assert!(json.contains("\"fragment\":[\"end\"]"));
        assert!(json.ends_with('}'));
    }

    #[test]
    fn draft_json_keeps_contributions_unrounded_and_keyed() {
        let zero = Vadugwi::from_raw(&[0.0; 7]);
        let c = Composed {
            text: "One reply. Another thought?".to_owned(),
            reading: zero,
            predicted: zero,
            progress: 0.0,
            steers: 0.123456789,
            fit: -0.234567891,
            suits: 0.0,
            answers: 0.345678912,
            holds: -0.456789123,
            taught: 0.567891234,
            called: -0.678912345,
            worn: 0.789123456,
            recites: -0.891234567,
            attuned: 0.912345678,
            keeps: -0.123456789,
            agrees: 0.234567891,
            repeats: -0.345678912,
        };
        let json = draft(&c);
        assert!(json.contains("\"contributions\":{\"answers\":"));
        for key in [
            "answers", "holds", "steers", "fit", "taught", "called", "worn", "recites", "attuned",
            "keeps", "agrees", "repeats", "length", "more",
        ] {
            assert!(json.contains(&format!("\"{key}\":")), "missing {key}");
        }
        let expected = c.contributions()[0].1.to_string();
        assert!(json.contains(&format!("\"answers\":{expected}")));
        assert!(json.contains("\"worth\":"));
    }

    #[test]
    fn progress_requires_the_current_turn_token() {
        let p = Progress {
            token: "a".repeat(32),
            stage: "score",
        };
        assert_eq!(p.visible(&"a".repeat(32)), "score");
        assert_eq!(p.visible(&"b".repeat(32)), "");
        assert_eq!(Progress::default().visible(""), "");
    }

    #[test]
    fn a_page_has_one_script_and_nothing_inline_beside_it() {
        for page in [PAGE, ABOUT, TESTS] {
            assert_eq!(page.matches("<script").count(), 1);
            assert_eq!(page.matches("<script>").count(), 1);
            for inline in [
                "onclick=",
                "onload=",
                "onerror=",
                "javascript:",
                "src=\"http",
            ] {
                assert!(!page.contains(inline), "{inline}");
            }
        }
    }

    #[test]
    fn a_talk_is_read_back_line_by_line() {
        let long = format!(">{}", "x".repeat(PUBLIC_MAX_REMARK + 1));
        for n in 0..200 {
            let mut text = String::new();
            for k in 0..n {
                text += &format!(">said {k}\n<answered {k}\n?no side\n>  \n\u{e9}\n\n{long}\n");
            }
            let lines = lines_of(&text);
            assert_eq!(lines.len(), RESUMED.min(2 * n));
            for (back, (side, said)) in lines.iter().rev().enumerate() {
                let k = n - 1 - back / 2;
                let (is, words) = [(Side::Mind, "answered"), (Side::Them, "said")][back % 2];
                assert_eq!((*side, *said), (is, format!("{words} {k}").as_str()));
            }
        }
    }

    #[test]
    fn in_public_a_name_alone_is_nobody() {
        let key = "0123456789abcdef";
        assert_eq!(person("Sam", "short", true), None);
        assert_eq!(person("S#a\nm", key, true).unwrap(), format!("Sam#{key}"));
        assert_ne!(
            person("Sam", key, true),
            person("Sam", "fedcba9876543210", true)
        );
        assert_eq!(person("Sam", "", false).unwrap(), "Sam");
    }

    #[test]
    fn a_household_shares_one_allowance() {
        let now = Instant::now();
        for house in 0..300u128 {
            let mut pace = Pace::default();
            let net = (0x2001_0DB8_u128 << 96) | (house << 64);
            let sent = (0..1_000u128)
                .filter(|&n| pace.allow(IpAddr::V6((net | (n * 7_919)).into()), now))
                .count();
            assert_eq!(sent, BURST as usize);
            let next_door = net + (1 << 64);
            assert!(pace.allow(IpAddr::V6(next_door.into()), now));
            for last in 0..=255u8 {
                assert!(pace.allow(IpAddr::from([192, 0, 2, last]), now));
            }
        }
    }

    #[test]
    fn each_address_is_held_to_its_own_pace() {
        let start = Instant::now();
        let mut pace = Pace::default();
        for n in 0..5_000u32 {
            let who = IpAddr::from(n.to_be_bytes());
            let sent = (0..100).filter(|_| pace.allow(who, start)).count();
            assert_eq!(sent, BURST as usize, "address {n}");
        }
        let later = start + Duration::from_secs_f64(EARN_BACK * 4.0 + 0.1);
        for n in 0..5_000u32 {
            let who = IpAddr::from(n.to_be_bytes());
            let sent = (0..100).filter(|_| pace.allow(who, later)).count();
            assert_eq!(sent, 4, "address {n}");
        }
        let much_later = later + Duration::from_secs(3600);
        assert!(pace.allow(IpAddr::from([9, 9, 9, 9]), much_later));
        assert_eq!(pace.0.len(), 1, "the settled ones are forgotten");
    }

    #[test]
    fn a_trickle_does_not_buy_more_time() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut slow = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        let start = Instant::now();
        let sender = std::thread::spawn(move || {
            while slow.write_all(b"x").is_ok() && start.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let mut until = Until {
            stream,
            end: start + Duration::from_millis(300),
        };
        let ended = io::copy(&mut until, &mut io::sink());
        assert!(ended.is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
        drop(until);
        sender.join().unwrap();
    }

    #[test]
    fn token_category_evidence_distinguishes_unseen_from_unclassified() {
        let unseen = token_part("moss", "neutral", "gas", None);
        assert_eq!(unseen, "[\"moss\",\"neutral\",0,\"gas\",[],false]");

        let known_without_evidence = Entry {
            word: "moss".to_owned(),
            weight: 3,
            feeling: Vadugwi::NEUTRAL,
            classes: Vec::new(),
            phase: None,
            could_be: Vec::new(),
        };
        assert_eq!(
            token_part("moss", "neutral", "gas", Some(&known_without_evidence)),
            "[\"moss\",\"neutral\",3,\"gas\",[],true]"
        );

        let known_with_evidence = Entry {
            could_be: vec![(Part::Thing, 4), (Part::Action, 2)],
            ..known_without_evidence
        };
        assert_eq!(
            token_part("moss", "neutral", "gas", Some(&known_with_evidence)),
            "[\"moss\",\"neutral\",3,\"gas\",[[\"thing\",4],[\"action\",2]],true]"
        );
    }
}
