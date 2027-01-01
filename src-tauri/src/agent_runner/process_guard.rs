use std::process::{Child, Command};

#[cfg(windows)]
pub(crate) fn configure_command_no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(unix)]
pub(crate) fn configure_command_no_window(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(windows)]
mod imp {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    pub struct ProcessTreeGuard {
        job: HANDLE,
    }

    // SAFETY: Win32 Job Object handles are kernel objects safe to transfer/close from another thread.
    unsafe impl Send for ProcessTreeGuard {}
    unsafe impl Sync for ProcessTreeGuard {}

    impl ProcessTreeGuard {
        pub fn attach(child: &Child) -> Option<Self> {
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok_info = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok_info == 0 {
                    CloseHandle(job);
                    return None;
                }
                let ok_assign = AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE);
                if ok_assign == 0 {
                    CloseHandle(job);
                    return None;
                }
                Some(Self { job })
            }
        }

        pub fn terminate(&self) {
            unsafe {
                let _ = TerminateJobObject(self.job, 1);
            }
        }
    }

    impl Drop for ProcessTreeGuard {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.job);
            }
        }
    }
}

#[cfg(unix)]
mod imp {
    use std::process::Child;

    pub struct ProcessTreeGuard {
        pid: i32,
    }

    impl ProcessTreeGuard {
        pub fn attach(child: &Child) -> Option<Self> {
            Some(Self {
                pid: child.id() as i32,
            })
        }

        pub fn terminate(&self) {
            unsafe {
                let _ = libc::killpg(self.pid, libc::SIGTERM);
                let _ = libc::killpg(self.pid, libc::SIGKILL);
            }
        }
    }
}

pub struct ProcessTreeGuard {
    inner: Option<imp::ProcessTreeGuard>,
    fallback_pid: u32,
}

impl ProcessTreeGuard {
    pub fn attach(child: &Child) -> Self {
        Self {
            inner: imp::ProcessTreeGuard::attach(child),
            fallback_pid: child.id(),
        }
    }

    pub fn terminate(&self) {
        if let Some(ref inner) = self.inner {
            inner.terminate();
        } else {
            let _ = fallback_kill_pid(self.fallback_pid);
        }
    }
}

#[cfg(windows)]
fn fallback_kill_pid(pid: u32) -> std::io::Result<()> {
    let mut cmd = Command::new("taskkill");
    configure_command_no_window(&mut cmd);
    cmd.args(["/PID", &pid.to_string(), "/T", "/F"]).status()?;
    Ok(())
}

#[cfg(unix)]
fn fallback_kill_pid(pid: u32) -> std::io::Result<()> {
    unsafe {
        let _ = libc::kill(pid as i32, libc::SIGKILL);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn process_guard_terminates_sleeping_child() {
        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("powershell");
            configure_command_no_window(&mut c);
            c.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 30"]);
            c
        };
        #[cfg(unix)]
        let mut cmd = {
            let mut c = Command::new("sleep");
            configure_command_no_window(&mut c);
            c.arg("30");
            c
        };

        let mut child = cmd.spawn().expect("spawn sleep");
        let guard = ProcessTreeGuard::attach(&child);
        let started = Instant::now();
        guard.terminate();
        let _ = child.wait();
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "terminated child should exit promptly"
        );
    }
}
