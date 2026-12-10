use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{ffi::OsStr, os::unix::process::CommandExt, process::Command};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Linux,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Macos => "macos",
            Self::Linux => "linux",
        }
    }

    pub fn detect() -> Result<Self> {
        match std::env::consts::OS {
            "macos" => Ok(Self::Macos),
            "linux" => Ok(Self::Linux),
            other => Err(Error::Invalid(format!(
                "unsupported operating system: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    X86_64,
    Aarch64,
    S390x,
}

impl Architecture {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
            Self::S390x => "s390x",
        }
    }

    pub fn detect() -> Result<Self> {
        match std::env::consts::ARCH {
            "x86_64" => Ok(Self::X86_64),
            "aarch64" => Ok(Self::Aarch64),
            "s390x" => Ok(Self::S390x),
            arch => Err(Error::Invalid(format!("unsupported architecture: {arch}"))),
        }
    }
}

/// Builds a command that reports process-start errors.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    if cfg!(all(target_os = "linux", target_arch = "s390x")) {
        // QEMU s390x loses posix_spawn exec errors. The hook selects fork/exec.
        // SAFETY: the callback is empty, so it is async-signal-safe.
        unsafe { command.pre_exec(|| Ok(())) };
    }
    command
}
