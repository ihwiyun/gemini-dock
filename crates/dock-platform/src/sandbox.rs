use crate::{PlatformError, PlatformSandbox};
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::io::AsRawHandle;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;

/// Win32 `CREATE_NO_WINDOW` flag to prevent console popups and focus stealing.
pub const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

/// Applies `CREATE_NO_WINDOW` on Windows to any `std::process::Command`.
#[inline]
pub fn apply_no_window_std(cmd: &mut std::process::Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW_FLAG);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

/// Applies `CREATE_NO_WINDOW` on Windows to any `tokio::process::Command`.
#[inline]
pub fn apply_no_window_tokio(cmd: &mut tokio::process::Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW_FLAG);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

/// Captured output from a guarded child execution.
#[derive(Debug, Clone)]
pub struct GuardedOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub truncated: bool,
}

/// Handle to a sandboxed child process tree that can be terminated in <1ms.
pub struct ChildHandle {
    child: Child,
    timeout_ms: u64,
    cancelled: Arc<AtomicBool>,
    #[cfg(target_os = "windows")]
    job_handle: isize,
    #[cfg(target_os = "linux")]
    pgid: i32,
}

impl ChildHandle {
    /// Returns the OS process identifier.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Returns a cloneable cancellation flag linked to this process.
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancelled)
    }

    /// Immediately terminates the entire child process tree via `TerminateJobObject` / `killpg`.
    pub fn terminate_tree(&mut self) {
        self.cancelled.store(true, Ordering::SeqCst);

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::System::JobObjects::TerminateJobObject;
            if self.job_handle != 0 {
                // SAFETY: `self.job_handle` is a valid Job Object handle created in `spawn_guarded`.
                unsafe {
                    TerminateJobObject(self.job_handle as *mut core::ffi::c_void, 1);
                }
            }
            let _ = self.child.kill();
        }

        #[cfg(target_os = "linux")]
        {
            if self.pgid > 0 {
                // SAFETY: `self.pgid` is the dedicated process group created via `setpgid(0, 0)`.
                unsafe {
                    libc::killpg(self.pgid, libc::SIGKILL);
                }
            }
            let _ = self.child.kill();
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            let _ = self.child.kill();
        }
    }

    /// Waits for process completion up to `timeout_ms` while capping captured stdout/stderr bytes.
    pub fn wait_with_output(
        mut self,
        max_output_bytes: usize,
    ) -> Result<GuardedOutput, PlatformError> {
        let mut stdout_pipe = self.child.stdout.take();
        let mut stderr_pipe = self.child.stderr.take();

        let stdout_thread = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut truncated = false;
            if let Some(ref mut out) = stdout_pipe {
                read_bounded(out, max_output_bytes, &mut buf, &mut truncated);
            }
            (String::from_utf8_lossy(&buf).into_owned(), truncated)
        });

        let stderr_thread = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut truncated = false;
            if let Some(ref mut err) = stderr_pipe {
                read_bounded(err, max_output_bytes, &mut buf, &mut truncated);
            }
            (String::from_utf8_lossy(&buf).into_owned(), truncated)
        });

        let deadline = Instant::now() + Duration::from_millis(self.timeout_ms.max(100));
        let mut timed_out = false;
        let mut exit_code = None;

        loop {
            if self.cancelled.load(Ordering::SeqCst) {
                self.terminate_tree();
                let _ = self.child.wait();
                break;
            }
            match self.child.try_wait()? {
                Some(status) => {
                    exit_code = status.code();
                    #[cfg(target_os = "linux")]
                    if self.pgid > 0 {
                        // SAFETY: Reap any lingering grandchild holding stdout/stderr pipes open.
                        unsafe {
                            libc::killpg(self.pgid, libc::SIGKILL);
                        }
                    }
                    break;
                }
                None => {
                    if Instant::now() >= deadline {
                        timed_out = true;
                        self.terminate_tree();
                        let _ = self.child.wait();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }

        let (stdout, out_trunc) = stdout_thread.join().unwrap_or_default();
        let (stderr, err_trunc) = stderr_thread.join().unwrap_or_default();

        Ok(GuardedOutput {
            exit_code,
            stdout,
            stderr,
            timed_out,
            truncated: out_trunc || err_trunc,
        })
    }
}

impl Drop for ChildHandle {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::CloseHandle;
            if self.job_handle != 0 {
                // SAFETY: Closing the Job Object handle also terminates any remaining children
                // because `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is set.
                unsafe {
                    CloseHandle(self.job_handle as *mut core::ffi::c_void);
                }
                self.job_handle = 0;
            }
        }

        #[cfg(target_os = "linux")]
        {
            if self.pgid > 0 {
                // SAFETY: `self.pgid` is the dedicated process group created via `setpgid(0, 0)`.
                unsafe {
                    libc::killpg(self.pgid, libc::SIGKILL);
                }
                self.pgid = 0;
            }
        }
    }
}

fn read_bounded<R: Read>(reader: &mut R, limit: usize, out: &mut Vec<u8>, truncated: &mut bool) {
    let mut chunk = [0u8; 4096];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if out.len() < limit {
                    let take = (limit - out.len()).min(n);
                    out.extend_from_slice(&chunk[..take]);
                    if take < n {
                        *truncated = true;
                    }
                } else {
                    *truncated = true;
                }
            }
            Err(_) => break,
        }
    }
}

/// Default OS-backed sandbox implementation.
#[derive(Debug, Default, Clone)]
pub struct NativeSandbox;

impl NativeSandbox {
    pub fn new() -> Self {
        Self
    }
}

impl PlatformSandbox for NativeSandbox {
    fn spawn_guarded(
        &self,
        cmd: &str,
        cwd: &Path,
        max_mem_mb: u64,
        timeout_ms: u64,
    ) -> Result<ChildHandle, PlatformError> {
        #[cfg(target_os = "windows")]
        {
            spawn_windows_guarded(cmd, cwd, max_mem_mb, timeout_ms)
        }

        #[cfg(target_os = "linux")]
        {
            spawn_linux_guarded(cmd, cwd, max_mem_mb, timeout_ms)
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            let _ = max_mem_mb;
            let child = Command::new("sh")
                .arg("-c")
                .arg(cmd)
                .current_dir(cwd)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| PlatformError::SpawnFailed(e.to_string()))?;

            Ok(ChildHandle {
                child,
                timeout_ms,
                cancelled: Arc::new(AtomicBool::new(false)),
            })
        }
    }
}

#[cfg(target_os = "windows")]
fn clean_windows_cwd(cwd: &Path) -> std::path::PathBuf {
    let raw = cwd.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        std::path::PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        std::path::PathBuf::from(stripped)
    } else {
        cwd.to_path_buf()
    }
}

#[cfg(target_os = "windows")]
fn spawn_windows_guarded(
    cmd: &str,
    cwd: &Path,
    max_mem_mb: u64,
    timeout_ms: u64,
) -> Result<ChildHandle, PlatformError> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_JOB_MEMORY,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    // SAFETY: Creating an anonymous Job Object with null security attributes and name.
    let job = unsafe { CreateJobObjectW(core::ptr::null(), core::ptr::null()) };
    if job.is_null() {
        return Err(PlatformError::SandboxSetupFailed(
            "CreateJobObjectW returned null".into(),
        ));
    }

    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { core::mem::zeroed() };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if max_mem_mb > 0 {
        info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_JOB_MEMORY;
        info.JobMemoryLimit = (max_mem_mb as usize).saturating_mul(1024 * 1024);
    }

    // SAFETY: `info` is properly initialized and sized for `JobObjectExtendedLimitInformation`.
    let set_ok = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast::<core::ffi::c_void>(),
            core::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if set_ok == 0 {
        unsafe {
            CloseHandle(job);
        }
        return Err(PlatformError::SandboxSetupFailed(
            "SetInformationJobObject failed".into(),
        ));
    }

    let clean_cwd = clean_windows_cwd(cwd);
    let utf8_cmd = format!("chcp 65001>nul & {cmd}");
    let mut command = Command::new("cmd");
    command
        .args(["/C", &utf8_cmd])
        .current_dir(&clean_cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    apply_no_window_std(&mut command);

    let mut child = command.spawn().map_err(|e| {
        unsafe {
            CloseHandle(job);
        }
        PlatformError::SpawnFailed(e.to_string())
    })?;

    // SAFETY: Both `job` and `child.as_raw_handle()` are valid handles.
    let assigned = unsafe { AssignProcessToJobObject(job, child.as_raw_handle()) };
    if assigned == 0 {
        tracing::error!("AssignProcessToJobObject returned 0; terminating unsandboxed child");
        let _ = child.kill();
        let _ = child.wait();
        // SAFETY: `job` is a valid Job Object handle that will not be used again.
        unsafe {
            CloseHandle(job);
        }
        return Err(PlatformError::SandboxSetupFailed(
            "AssignProcessToJobObject failed".into(),
        ));
    }

    Ok(ChildHandle {
        child,
        timeout_ms,
        cancelled: Arc::new(AtomicBool::new(false)),
        job_handle: job as isize,
    })
}

#[cfg(target_os = "linux")]
fn spawn_linux_guarded(
    cmd: &str,
    cwd: &Path,
    max_mem_mb: u64,
    timeout_ms: u64,
) -> Result<ChildHandle, PlatformError> {
    // `RLIMIT_AS` limits virtual address space (not RSS), so enforce at least 4 GiB when
    // enabled to avoid crashing V8/Node, Go, or Rust/cargo virtual guard-page reservations.
    let mem_bytes = if max_mem_mb > 0 {
        max_mem_mb.max(4096).saturating_mul(1024 * 1024)
    } else {
        0
    };
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get() as u64)
        .unwrap_or(1);
    let cpu_secs = (timeout_ms / 1000).max(2).saturating_mul(cpus);

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(cmd)
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    // SAFETY: Only async-signal-safe syscalls (`setpgid`, `prctl`, `getrlimit`, `setrlimit`).
    unsafe {
        command.pre_exec(move || {
            if libc::setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let _ = libc::prctl(
                libc::PR_SET_PDEATHSIG,
                libc::SIGKILL as libc::c_ulong,
                0 as libc::c_ulong,
                0 as libc::c_ulong,
                0 as libc::c_ulong,
            );
            if mem_bytes > 0 {
                let mut cur = libc::rlimit {
                    rlim_cur: 0,
                    rlim_max: 0,
                };
                if libc::getrlimit(libc::RLIMIT_AS, &mut cur) == 0 {
                    let cap = mem_bytes.min(cur.rlim_max);
                    let lim = libc::rlimit {
                        rlim_cur: cap,
                        rlim_max: cap,
                    };
                    if libc::setrlimit(libc::RLIMIT_AS, &lim) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
            }
            let mut cur_nofile = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_NOFILE, &mut cur_nofile) == 0
                && cur_nofile.rlim_max > 0
            {
                let cap_fd = 1024u64.min(cur_nofile.rlim_max);
                let fd_lim = libc::rlimit {
                    rlim_cur: cap_fd,
                    rlim_max: cap_fd,
                };
                if libc::setrlimit(libc::RLIMIT_NOFILE, &fd_lim) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            let mut cur_cpu = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_CPU, &mut cur_cpu) == 0 {
                let cap_cpu = cpu_secs.min(cur_cpu.rlim_max);
                let max_cpu = cap_cpu.saturating_add(1).min(cur_cpu.rlim_max);
                let cpu_lim = libc::rlimit {
                    rlim_cur: cap_cpu,
                    rlim_max: max_cpu,
                };
                if libc::setrlimit(libc::RLIMIT_CPU, &cpu_lim) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }

    let child = command
        .spawn()
        .map_err(|e| PlatformError::SpawnFailed(e.to_string()))?;
    let pgid = child.id() as i32;

    Ok(ChildHandle {
        child,
        timeout_ms,
        cancelled: Arc::new(AtomicBool::new(false)),
        pgid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_echo_succeeds() {
        let sandbox = NativeSandbox::new();
        let cwd = std::env::current_dir().expect("cwd");
        let handle = sandbox
            .spawn_guarded("echo gemini-dock-ok", &cwd, 512, 5_000)
            .expect("spawn echo");
        let output = handle.wait_with_output(8192).expect("wait output");
        assert!(!output.timed_out);
        assert!(output.stdout.contains("gemini-dock-ok"));
    }

    #[test]
    fn guarded_timeout_terminates_process() {
        let sandbox = NativeSandbox::new();
        let cwd = std::env::current_dir().expect("cwd");
        #[cfg(target_os = "windows")]
        let cmd = "ping -n 10 127.0.0.1 >nul";
        #[cfg(not(target_os = "windows"))]
        let cmd = "sleep 5";

        let handle = sandbox
            .spawn_guarded(cmd, &cwd, 256, 250)
            .expect("spawn sleep");
        let output = handle.wait_with_output(4096).expect("wait timeout");
        assert!(output.timed_out);
    }
}
