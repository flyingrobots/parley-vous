//! The host the bridge's transcript runs against, natively: the same ports the stub hosts of
//! `crates/parley-vous-wasm/test` give the module, so the core takes the same paths and writes the
//! same bytes through both (flyingrobots/parley-vous#311).
//!
//! - The filesystem is [`MemoryFilesystem`] behind [`PathOnly`], which says it cannot hold a
//!   directory open (`creates_anchored` false, every directory-handle operation refused with
//!   `other`, as the trait's defaults do): the stub hosts are path-based too.
//! - The clock reads [`WALL`] and monotonic 0, always.
//! - Randomness is [`PatternRandomness`]: xorshift32 (shifts 13, 17, 5) from the state
//!   `0x2545F491`, one step per byte, each byte the state's low eight bits after its step: a rule
//!   each stub host states in its own language, and one whose low bits do not repeat within a
//!   transcript, so no two of its runs share a run id.
//! - The environment has the working directory `/work`, `XDG_STATE_HOME` `/state`, no home, and
//!   `PV_UNREADABLE` set to bytes that are not text (`not-unicode`).
//!
//! [`run_transcript`] reads `fixtures/bridge/calls.jsonl` and makes each call, returning the exact
//! bytes of each result, the streams and every file the filesystem holds.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test helper shared by the bridge's test files; test code fails loudly"
)]

use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::memory::{MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryStreams};
use parley_vous_core::port::{
    Access, ByteWindow, EntryKind, Filesystem, FsError, IfAbsent, Metadata, MonotonicNanos,
    Randomness, StreamName, UnixMillis, UnixNanos,
};
use serde_json::Value;

/// The clock's one reading.
pub const WALL: i64 = 1_796_181_228_333;

/// The fixtures directory of the bridge.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bridge");

/// Pins every byte of a reader response before any host-side JSON decoding.
pub fn assert_read_response(name: &str, bytes: &[u8]) {
    let path = std::path::Path::new(FIXTURES).join(name);
    if std::env::var("PARLEY_VOUS_BLESS").as_deref() == Ok("1") {
        std::fs::write(&path, bytes).unwrap();
    }
    assert_eq!(bytes, std::fs::read(&path).expect(name), "{name}");
}

/// A filesystem that cannot hold a directory open: the core creates and appends by path.
pub struct PathOnly(pub MemoryFilesystem);

impl Filesystem for PathOnly {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.0.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.0.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.0.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.0.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.0.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.0.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.0.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        false
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.0.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.0.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.0.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.0.remove_dir_all(path)
    }
}

/// xorshift32 from `0x2545F491`: each byte is the low eight bits of the state after one step.
pub struct PatternRandomness {
    state: u32,
}

impl Default for PatternRandomness {
    fn default() -> Self {
        Self { state: 0x2545_f491 }
    }
}

impl Randomness for PatternRandomness {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            self.state ^= self.state << 13;
            self.state ^= self.state >> 17;
            self.state ^= self.state << 5;
            *byte = self.state.to_le_bytes()[0];
        }
    }
}

/// Everything the transcript's host holds.
pub struct World {
    pub fs: PathOnly,
    pub env: MemoryEnvironment,
    pub clock: MemoryClock,
    pub randomness: PatternRandomness,
    pub streams: MemoryStreams,
}

impl World {
    pub fn new() -> Self {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        let mut env = MemoryEnvironment::new("/work");
        env.set_var("XDG_STATE_HOME", "/state");
        env.set_home_dir(None);
        // A declared secret's variable that is not text: only the call that declares it reads it.
        env.set_var_not_unicode("PV_UNREADABLE");
        Self {
            fs: PathOnly(fs),
            env,
            clock: MemoryClock::new(UnixMillis::new(WALL), MonotonicNanos::new(0)),
            randomness: PatternRandomness::default(),
            streams: MemoryStreams::new(),
        }
    }

    pub fn host(
        &mut self,
    ) -> Host<'_, PathOnly, MemoryEnvironment, MemoryClock, PatternRandomness, MemoryStreams> {
        Host {
            fs: &mut self.fs,
            env: &self.env,
            clock: &mut self.clock,
            randomness: &mut self.randomness,
            streams: &mut self.streams,
        }
    }

    pub fn stdout(&self) -> String {
        String::from_utf8(self.streams.written(StreamName::Stdout).to_vec()).unwrap()
    }

    pub fn stderr(&self) -> String {
        String::from_utf8(self.streams.written(StreamName::Stderr).to_vec()).unwrap()
    }

    /// Every file under `/`, as `{"path":…,"text":…}` lines sorted by path.
    pub fn files(&self) -> String {
        let mut out = Vec::new();
        self.walk("/", &mut out);
        out.sort();
        out.iter()
            .map(|(path, text)| {
                let mut line = serde_json::Map::new();
                line.insert("path".into(), Value::String(path.clone()));
                line.insert("text".into(), Value::String(text.clone()));
                serde_json::to_string(&line).unwrap() + "\n"
            })
            .collect()
    }

    fn walk(&self, dir: &str, out: &mut Vec<(String, String)>) {
        for name in self.fs.list_dir(dir).unwrap() {
            let path = if dir == "/" {
                format!("/{name}")
            } else {
                format!("{dir}/{name}")
            };
            match self.fs.metadata(&path).unwrap().kind() {
                EntryKind::Directory => self.walk(&path, out),
                EntryKind::File => out.push((
                    path.clone(),
                    String::from_utf8(self.fs.read(&path).unwrap()).unwrap(),
                )),
                EntryKind::Other => panic!("{path} is neither a file nor a directory"),
            }
        }
    }
}

/// One argument of a call: the exact text, or `{"hex": …}` for bytes that are not UTF-8.
pub fn payload(value: &Value) -> Vec<u8> {
    match value {
        Value::String(text) => text.as_bytes().to_vec(),
        Value::Object(map) => {
            let hex = map["hex"].as_str().unwrap().as_bytes();
            hex.chunks(2)
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                .collect()
        }
        other => panic!("{other} is not a payload"),
    }
}

/// The op, and each call's result, as the bridge returned them.
pub struct Transcript {
    pub ops: Vec<String>,
    pub results: Vec<String>,
    pub world: World,
}

/// Makes every call of `calls.jsonl` on one bridge and one host.
pub fn run_transcript() -> Transcript {
    let calls = std::fs::read_to_string(format!("{FIXTURES}/calls.jsonl")).unwrap();
    let mut world = World::new();
    let mut bridge = Bridge::with_callbacks(|slot, request| {
        let request = std::str::from_utf8(request).unwrap();
        assert_eq!(slot, 17);
        if request.contains(r#""event":"count.result""#) {
            assert!(request.contains(r#""n":9007199254740993123"#));
            br#"{"contract":"human_v1","action":"render","text":"answer hunter2"}"#.to_vec()
        } else {
            br#"{"contract":"human_v1","action":"default_prose"}"#.to_vec()
        }
    });
    let mut ops = Vec::new();
    let mut results = Vec::new();
    for line in calls.lines() {
        let call: Value = serde_json::from_str(line).unwrap();
        let op = call["op"].as_str().unwrap().to_owned();
        let handle = || u32::try_from(call["run"].as_u64().unwrap()).unwrap();
        let bytes = match op.as_str() {
            "identity" => Bridge::identity(),
            "start" => bridge.start(
                &mut world.host(),
                &payload(&call["declaration"]),
                &payload(&call["configuration"]),
            ),
            "capture" => bridge.capture(&mut world.host(), handle(), &payload(&call["request"])),
            "uncaught" => bridge.uncaught(&mut world.host(), handle(), &payload(&call["request"])),
            "input" => bridge.input(&mut world.host(), handle(), &payload(&call["request"])),
            "emit" => bridge.emit(&mut world.host(), handle(), &payload(&call["request"])),
            "end" => bridge.end(
                &mut world.host(),
                handle(),
                u8::try_from(call["status"].as_u64().unwrap()).unwrap(),
            ),
            "abort" => bridge.abort(&mut world.fs, handle()),
            "close" => bridge.close(handle()),
            "read" => Bridge::read(&mut world.host(), &payload(&call["request"])),
            other => panic!("no op {other}"),
        };
        ops.push(op);
        results.push(String::from_utf8(bytes).expect("a result is UTF-8"));
    }
    Transcript {
        ops,
        results,
        world,
    }
}
