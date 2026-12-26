//! The Windows firewall: other devices reach the node only if it lets them in.
//!
//! The app is installed without administrator rights, so Windows asks the user
//! once when the rule is added. The rule admits only the local network, only to
//! this program. Other systems have no such step.

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn exe() -> Option<PathBuf> {
        std::env::current_exe().ok()
    }

    /// The rule's name. It depends on where the program is, because each user
    /// of the computer has their own copy of the app (FNV-1a, 32 bits).
    fn rule(exe: &std::path::Path) -> String {
        let hash = exe
            .to_string_lossy()
            .to_lowercase()
            .bytes()
            .fold(0x811c_9dc5u32, |h, b| {
                (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
            });
        format!("Kemloop node {hash:08x}")
    }

    fn quiet(program: &str) -> Command {
        let mut c = Command::new(program);
        c.creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        c
    }

    pub(crate) fn is_open() -> bool {
        let Some(exe) = exe() else { return false };
        quiet("netsh")
            .args(["advfirewall", "firewall", "show", "rule"])
            .arg(format!("name={}", rule(&exe)))
            .status()
            .is_ok_and(|s| s.success())
    }

    /// Also deletes other rules for this program: if the user once dismissed
    /// Windows' own question, it left rules that block, and those win.
    const SCRIPT: &str = r"
$ErrorActionPreference = 'Stop'
$exe = [Management.Automation.Language.CodeGeneration]::EscapeSingleQuotedStringContent($env:KEMLOOP_EXE)
$command = @'
$ErrorActionPreference = 'Stop'
Get-NetFirewallApplicationFilter -Program 'EXE' -ErrorAction SilentlyContinue | Get-NetFirewallRule | Remove-NetFirewallRule
New-NetFirewallRule -DisplayName 'RULE' -Direction Inbound -Action Allow -Protocol UDP -Program 'EXE' -RemoteAddress LocalSubnet
'@.Replace('EXE', $exe).Replace('RULE', $env:KEMLOOP_RULE)
$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($command))
Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList ('-NoProfile -EncodedCommand ' + $encoded)
";

    pub(crate) fn open() -> bool {
        let Some(exe) = exe() else { return false };
        let _ = quiet("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                SCRIPT,
            ])
            .env("KEMLOOP_RULE", rule(&exe))
            .env("KEMLOOP_EXE", &exe)
            .status();
        is_open()
    }
}

#[cfg(windows)]
pub(crate) use windows::{is_open, open};

#[cfg(not(windows))]
pub(crate) fn is_open() -> bool {
    true
}

#[cfg(not(windows))]
pub(crate) fn open() -> bool {
    true
}

#[cfg(all(test, windows))]
mod tests {
    /// Changes the computer's firewall, so it runs only in CI, as administrator:
    /// `cargo test -p kemloop_bridge -- --ignored firewall`.
    #[test]
    #[ignore = "adds a rule to the Windows firewall"]
    fn firewall_rule_is_added_once() {
        assert!(!super::is_open());
        assert!(super::open());
        assert!(super::is_open());
        assert!(super::open(), "adding it again replaces it");
    }
}
