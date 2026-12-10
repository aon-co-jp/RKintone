//! 利用者が書いた Python・Rust・Mojo・RMojo のスクリプトを、時間とメモリの上限つきで動かす。
//! Runs user scripts (Python, Rust, Mojo, RMojo) with time and memory limits.
//!
//! 既定で無効(`RKINTONE_SCRIPTS=1` で有効)。ファイル・ネットワーク・子プロセスは既定で禁止。
//! 防ぎ方は言語ごとに違い、完全な隔離(コンテナや VM)ではない。詳しくは POLICY.md。
//! Off by default (`RKINTONE_SCRIPTS=1` enables it). Files, network and child processes are denied by default.
//! The measures differ per language and are not full isolation (no container or VM); see POLICY.md.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const MAX_TIMEOUT_MS: u64 = 30_000;
pub const MAX_MEMORY_MB: u64 = 1024;
pub const OUTPUT_LIMIT: usize = 64 * 1024;
pub const SOURCE_LIMIT: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lang {
    Python,
    Rust,
    Mojo,
    RMojo,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        match s.to_ascii_lowercase().as_str() {
            "python" => Some(Lang::Python),
            "rust" => Some(Lang::Rust),
            "mojo" => Some(Lang::Mojo),
            "rmojo" => Some(Lang::RMojo),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Limits {
    pub timeout_ms: u64,
    pub memory_mb: u64,
}

#[derive(Debug, serde::Serialize)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub truncated: bool,
    pub elapsed_ms: u64,
}

/// 有効かどうか(既定は無効)。
pub fn enabled() -> bool {
    std::env::var("RKINTONE_SCRIPTS").is_ok_and(|v| v == "1")
}

// ---------------------------------------------------------------- 静的な検査 / static checks

fn words(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in src.chars() {
        if c.is_alphanumeric() || c == '_' {
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Rust: ファイル・ネットワーク・プロセス・環境・FFI・unsafe に触れる名前を含むソースを断る。
pub fn check_rust(src: &str) -> Result<(), String> {
    const DENY: [&str; 24] = [
        "fs", "net", "process", "os", "env", "File", "OpenOptions", "TcpStream", "TcpListener", "UdpSocket", "Command", "unsafe", "extern", "include", "include_str", "include_bytes", "asm", "global_asm", "link", "no_mangle", "export_name", "thread", "path", "libc",
    ];
    for w in words(src) {
        if DENY.contains(&w.as_str()) {
            return Err(format!("`{w}` is not allowed in sandboxed Rust (no files, network, processes, env, FFI or unsafe)"));
        }
    }
    if src.contains("#!") || src.contains("#[path") {
        return Err("crate attributes are not allowed".into());
    }
    Ok(())
}

/// Mojo・RMojo: ファイル・OS・Python 連携・FFI に触れる名前を断る。
pub fn check_mojo(src: &str) -> Result<(), String> {
    const DENY: [&str; 20] = [
        "open", "os", "sys", "subprocess", "socket", "pathlib", "Path", "Python", "python", "external_call", "UnsafePointer", "OwnedDLHandle", "DLHandle", "ffi", "exec", "eval", "__import__", "importlib", "shutil", "compile",
    ];
    for w in words(src) {
        if DENY.contains(&w.as_str()) {
            return Err(format!("`{w}` is not allowed in sandboxed Mojo (no files, OS, Python interop or FFI)"));
        }
    }
    Ok(())
}

/// Python は実行時の監査フック(sys.addaudithook)で止める。前置きのあとに利用者のコードを置く。
const PY_PRELUDE: &str = r#"import sys, json
_allow_files = __ALLOW_FILES__
_allow_net = __ALLOW_NET__
_ok_dirs = tuple(p for p in sys.path if p)
_record = json.loads(sys.stdin.read() or "{}")
def _hook(event, args):
    if event == "open":
        path = str(args[0]) if args and args[0] is not None else ""
        mode = args[1] if len(args) > 1 else "r"
        if _allow_files:
            return
        if isinstance(args[0], int):
            return
        if (mode in (None, "r", "rb")) and path.startswith(_ok_dirs):
            return  # 標準ライブラリの import のための読み込みだけ許す
        raise PermissionError("file access is disabled in this sandbox")
    if event.startswith(("socket.", "urllib.", "http.")) and not _allow_net:
        raise PermissionError("network access is disabled in this sandbox")
    if event.startswith(("subprocess.", "os.system", "os.exec", "os.spawn", "os.posix_spawn", "os.fork", "os.kill", "ctypes.", "os.remove", "os.rename", "os.mkdir", "os.rmdir", "os.chmod", "os.unlink", "shutil.", "winreg.", "msvcrt.", "os.putenv", "os.startfile", "sys.addaudithook", "cpython.PyInterpreterState", "code.__new__", "marshal.", "pickle.find_class", "import")):
        if event == "import":
            name = str(args[0])
            if name.split(".")[0] in ("ctypes", "_ctypes", "subprocess", "_posixsubprocess", "socket", "_socket", "ssl", "_winapi", "nt", "posix", "mmap", "multiprocessing", "_multiprocessing", "winreg", "msvcrt", "_overlapped", "asyncio") and not (_allow_net and name.split(".")[0] in ("socket", "_socket", "ssl", "asyncio")):
                raise PermissionError("module " + name + " is disabled in this sandbox")
            return
        raise PermissionError(event + " is disabled in this sandbox")
sys.addaudithook(_hook)
del _hook
record = _record
"#;

// ---------------------------------------------------------------- 実行 / running

fn temp_dir() -> Result<PathBuf, String> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rkintone-script-{}-{nanos}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn read_capped(mut r: impl Read + Send + 'static) -> std::thread::JoinHandle<(Vec<u8>, bool)> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 8192];
        let mut truncated = false;
        loop {
            match r.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = OUTPUT_LIMIT.saturating_sub(buf.len());
                    if n > room {
                        truncated = true;
                    }
                    buf.extend_from_slice(&chunk[..n.min(room)]);
                }
            }
        }
        (buf, truncated)
    })
}

#[cfg(windows)]
mod job {
    //! Windows のジョブオブジェクトで、メモリ・子プロセス数・CPU 時間を制限する。
    use std::os::windows::io::AsRawHandle;
    type H = *mut core::ffi::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Basic {
        per_process_user_time: i64,
        per_job_user_time: i64,
        flags: u32,
        min_ws: usize,
        max_ws: usize,
        active_process_limit: u32,
        affinity: usize,
        priority: u32,
        scheduling: u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Extended {
        basic: Basic,
        io: [u64; 6],
        process_memory: usize,
        job_memory: usize,
        peak_process: usize,
        peak_job: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(attrs: H, name: *const u16) -> H;
        fn SetInformationJobObject(job: H, class: i32, info: *const core::ffi::c_void, len: u32) -> i32;
        fn AssignProcessToJobObject(job: H, process: H) -> i32;
        fn CloseHandle(h: H) -> i32;
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn NtResumeProcess(process: H) -> i32;
    }
    pub struct Job(H);
    unsafe impl Send for Job {}
    impl Drop for Job {
        fn drop(&mut self) {
            // KILL_ON_JOB_CLOSE で残ったプロセスも終わる
            unsafe { CloseHandle(self.0) };
        }
    }
    pub const CREATE_SUSPENDED: u32 = 0x4;
    /// 停止状態で作ったプロセスをジョブに入れてから再開する(制限の前に動かないように)。
    pub fn confine(child: &std::process::Child, memory_mb: u64, cpu_ms: u64) -> Result<Job, String> {
        unsafe {
            let job = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if job.is_null() {
                return Err("CreateJobObject failed".into());
            }
            let job = Job(job);
            let mut info = Extended::default();
            // JOB_MEMORY | ACTIVE_PROCESS | KILL_ON_JOB_CLOSE | DIE_ON_UNHANDLED_EXCEPTION | JOB_TIME
            info.basic.flags = 0x200 | 0x8 | 0x2000 | 0x400 | 0x4;
            info.basic.active_process_limit = 1;
            info.basic.per_job_user_time = (cpu_ms as i64) * 10_000;
            info.job_memory = (memory_mb as usize) << 20;
            if SetInformationJobObject(job.0, 9, &info as *const _ as *const _, std::mem::size_of::<Extended>() as u32) == 0 {
                return Err("SetInformationJobObject failed".into());
            }
            let process = child.as_raw_handle() as H;
            if AssignProcessToJobObject(job.0, process) == 0 {
                return Err("AssignProcessToJobObject failed".into());
            }
            NtResumeProcess(process);
            Ok(job)
        }
    }
}

/// 子プロセスを動かす。Windows はジョブオブジェクト、ほかは `ulimit` で制限する。
fn run_limited(program: &Path, args: &[String], dir: &Path, stdin: &[u8], lim: &Limits, confine_memory: bool) -> Result<Outcome, String> {
    let start = Instant::now();
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new(program);
        c.args(args).creation_flags(if confine_memory { job::CREATE_SUSPENDED } else { 0 } | 0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = Command::new("sh");
        let kb = lim.memory_mb * 1024;
        let quoted: Vec<String> = std::iter::once(program.display().to_string()).chain(args.iter().cloned()).map(|a| format!("'{}'", a.replace('\'', "'\\''"))).collect();
        let mem = if confine_memory { format!("ulimit -v {kb}; ") } else { String::new() };
        c.arg("-c").arg(format!("{mem}ulimit -u 64 2>/dev/null; ulimit -f 1024; exec {}", quoted.join(" ")));
        c
    };
    let _ = confine_memory;
    cmd.current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).env_clear();
    for k in ["PATH", "SYSTEMROOT", "WINDIR", "TEMP", "TMP", "HOME", "USERPROFILE", "WSLENV"] {
        if let Ok(v) = std::env::var(k) {
            cmd.env(k, v);
        }
    }
    let mut child = cmd.spawn().map_err(|e| format!("cannot start {}: {e}", program.display()))?;
    #[cfg(windows)]
    let _job = match if confine_memory { job::confine(&child, lim.memory_mb, lim.timeout_ms).map(Some) } else { Ok(None) } {
        Ok(j) => j,
        Err(e) => {
            let _ = child.kill();
            return Err(e);
        }
    };
    if let Some(mut si) = child.stdin.take() {
        let data = stdin.to_vec();
        std::thread::spawn(move || {
            let _ = si.write_all(&data);
        });
    }
    let out = read_capped(child.stdout.take().unwrap());
    let err = read_capped(child.stderr.take().unwrap());
    let deadline = start + Duration::from_millis(lim.timeout_ms);
    let mut timed_out = false;
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break Some(s);
        }
        if Instant::now() >= deadline {
            timed_out = true;
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let (o, t1) = out.join().unwrap_or_default();
    let (e, t2) = err.join().unwrap_or_default();
    Ok(Outcome {
        stdout: String::from_utf8_lossy(&o).into_owned(),
        stderr: String::from_utf8_lossy(&e).into_owned(),
        exit_code: status.and_then(|s| s.code()),
        timed_out,
        truncated: t1 || t2,
        elapsed_ms: start.elapsed().as_millis() as u64,
    })
}

fn tool(var: &str, default: &str) -> PathBuf {
    std::env::var(var).map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(default))
}

/// Windows のパスを WSL のパスにする(`C:\a\b` → `/mnt/c/a/b`)。
fn wsl_path(p: &Path) -> String {
    let s = p.display().to_string().replace('\\', "/");
    match s.split_once(":/") {
        Some((drive, rest)) if drive.len() == 1 => format!("/mnt/{}/{rest}", drive.to_ascii_lowercase()),
        _ => s,
    }
}

/// スクリプトを動かす。`record` は標準入力に JSON で渡る(Python では変数 `record` にも入る)。
pub fn run(lang: Lang, code: &str, record: &serde_json::Value, lim: &Limits, allow_files: bool, allow_net: bool) -> Result<Outcome, String> {
    if code.len() > SOURCE_LIMIT {
        return Err("code is too large (64 KiB)".into());
    }
    let lim = Limits { timeout_ms: lim.timeout_ms.clamp(100, MAX_TIMEOUT_MS), memory_mb: lim.memory_mb.clamp(16, MAX_MEMORY_MB) };
    let dir = temp_dir()?;
    let _clean = Cleanup(dir.clone());
    let input = serde_json::to_vec(record).map_err(|e| e.to_string())?;
    match lang {
        Lang::Python => {
            let src = PY_PRELUDE.replace("__ALLOW_FILES__", if allow_files { "True" } else { "False" }).replace("__ALLOW_NET__", if allow_net { "True" } else { "False" }) + code;
            std::fs::write(dir.join("main.py"), src).map_err(|e| e.to_string())?;
            let py = tool("RKINTONE_PYTHON", if cfg!(windows) { "python" } else { "python3" });
            run_limited(&py, &["-I".into(), "-S".into(), "-X".into(), "utf8".into(), "main.py".into()], &dir, &input, &lim, true)
        }
        Lang::Rust => {
            if !(allow_files && allow_net) {
                check_rust(code)?;
            }
            std::fs::write(dir.join("main.rs"), code).map_err(|e| e.to_string())?;
            let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
            let rustc = tool("RKINTONE_RUSTC", "rustc");
            // コンパイルは別の上限(30秒・1GiB)。コンパイラ自身は子プロセス(リンカー)を使うので、プロセス数は絞らない。
            let compile = Command::new(&rustc)
                .args(["--edition", "2021", "-O", "-F", "unsafe_code", "-C", "panic=abort", "-o"])
                .arg(&exe)
                .arg("main.rs")
                .current_dir(&dir)
                .output()
                .map_err(|e| format!("cannot start rustc: {e}"))?;
            if !compile.status.success() {
                let mut msg = String::from_utf8_lossy(&compile.stderr).into_owned();
                msg.truncate(OUTPUT_LIMIT);
                return Ok(Outcome { stdout: String::new(), stderr: msg, exit_code: compile.status.code(), timed_out: false, truncated: false, elapsed_ms: 0 });
            }
            run_limited(&exe, &[], &dir, &input, &lim, true)
        }
        Lang::RMojo => {
            if !allow_files {
                check_mojo(code)?;
            }
            std::fs::write(dir.join("main.py"), code).map_err(|e| e.to_string())?;
            let rmojo = tool("RKINTONE_RMOJO", "rmojo");
            run_limited(&rmojo, &["run".into(), "main.py".into()], &dir, &input, &lim, true)
        }
        Lang::Mojo => {
            if !allow_files {
                check_mojo(code)?;
            }
            std::fs::write(dir.join("main.mojo"), code).map_err(|e| e.to_string())?;
            let mojo = std::env::var("RKINTONE_MOJO").unwrap_or_else(|_| "mojo".into());
            // Mojo は JIT のため仮想メモリを多く予約する。ulimit -v ではなく、データ領域(-d)で制限する。
            let kb = lim.memory_mb * 1024;
            let secs = lim.timeout_ms.div_ceil(1000);
            let net = if allow_net { "" } else { "unshare -rn " };
            if cfg!(windows) {
                let script = format!("cd '{}' && ulimit -d {kb} && ulimit -f 1024 && exec timeout -s KILL {secs} {net}'{mojo}' run main.mojo", wsl_path(&dir));
                let wsl = tool("RKINTONE_WSL", "wsl");
                // WSL 自体はジョブに入れない(WSL のサービスを経由するため)。制限は WSL の中の ulimit と timeout。
                run_limited(&wsl, &["-e".into(), "bash".into(), "-c".into(), script], &dir, &input, &lim, false)
            } else {
                let script = format!("ulimit -d {kb} && exec timeout -s KILL {secs} {net}'{mojo}' run main.mojo");
                run_limited(Path::new("bash"), &["-c".into(), script], &dir, &input, &lim, false)
            }
        }
    }
}
