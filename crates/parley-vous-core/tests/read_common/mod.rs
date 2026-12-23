//! Helpers shared by the reader's tests: a world in memory and the lines of the corpus templates
//! (`conformance/README.md`).

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test helper, shared by several test files, that fails loudly"
)]

use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::port::{Access, Filesystem, UnixNanos};

pub const RUN: &str = "01M81NYC9E28S33150VJB00001";
pub const RUN2: &str = "01M81NYC9E28S33150VJB00002";

/// An empty filesystem and an environment whose working directory is `/work`.
pub fn world() -> (MemoryFilesystem, MemoryEnvironment) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    (fs, MemoryEnvironment::new("/work"))
}

/// Puts a file at the normalised `path`, making its directory.
pub fn put(fs: &mut MemoryFilesystem, path: &str, bytes: &[u8]) {
    let dir = path
        .rsplit_once('/')
        .map_or("/", |(d, _)| if d.is_empty() { "/" } else { d });
    fs.create_dir_all(dir, Access::Default).unwrap();
    fs.create_new(path, bytes, Access::Default).unwrap();
}

/// An `end` line of `run`, with `t`, `seq` and `status` as the text given.
pub fn end(run: &str, t: &str, seq: &str, status: &str) -> String {
    format!(
        "{{\"event\":\"end\",\"t\":{t},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"status\":{status},\"receipt\":\"/p\",\"redacted\":false,\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}}}"
    )
}

/// A well-formed `end` line of `run` at `seq`.
pub fn ok_end(run: &str, seq: u32) -> String {
    end(run, "1", &seq.to_string(), "0")
}

/// A line of a tool's own pair, which no schema here covers, holding `value` as written.
pub fn result(run: &str, seq: u32, value: &str) -> String {
    format!(
        "{{\"event\":\"result\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"value\":{value},\"_schema\":{{\"id\":\"t.count\",\"version\":\"1.0.0\"}}}}"
    )
}

/// A line of a tool's own pair with `t` and extra members as written (`extra` starts with `,`
/// when it holds any).
pub fn rec(run: &str, seq: u32, t: u32, extra: &str) -> String {
    format!(
        "{{\"event\":\"x\",\"t\":{t},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}}{extra},\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}"
    )
}

/// The opening line of a projected copy of `run` (§8): the transform's name and digest.
pub fn transform(run: &str, seq: u32, name: &str, sha: &str) -> String {
    format!(
        "{{\"event\":\"history.transform\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"name\":\"{name}\",\"sha256\":\"{sha}\",\"_schema\":{{\"id\":\"parley-vous.history.transform\",\"version\":\"1.0.0\"}}}}"
    )
}

/// Lines joined, each with its newline.
pub fn lines(lines: &[String]) -> Vec<u8> {
    let mut out = String::new();
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    out.into_bytes()
}

pub const RECEIPTS: &str = "/work/.parley-vous/receipts";
