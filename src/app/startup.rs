//! Windows logon / startup integration helpers.
//!
//! Direct builds use the per-user `Run` registry key, which the installer can
//! also create. Store builds use the package `StartupTask`, because registry
//! writes from a packaged app are virtualized and Windows never sees them.

use std::path::Path;

use anyhow::{Context, Result};
use windows::core::{HSTRING, PCWSTR};
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};

use super::distribution;
use super::menu_utils::encode_wide;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "Panopticon";
/// Must match the `desktop:StartupTask` declaration in the MSIX manifest.
const STARTUP_TASK_ID: &str = "PanopticonStartup";

/// Apply an explicit change of the "run at startup" setting.
pub(crate) fn apply_run_at_startup(enabled: bool, workspace_name: Option<&str>) {
    let result = if distribution::updates_managed_by_store() {
        on_winrt_thread(move || set_startup_task(enabled)).map(drop)
    } else if enabled {
        register_run_at_startup(workspace_name)
    } else {
        unregister_run_at_startup(workspace_name)
    };

    if let Err(error) = result {
        tracing::warn!(%error, enabled, workspace = ?workspace_name, "failed to sync run-at-startup state");
    }
}

/// Reconcile a loaded settings value with what Windows has registered.
///
/// Returns the value the setting should be changed to, if it is out of date.
/// Loading settings never removes a startup registration: only an explicit
/// toggle does, so an installer-created entry survives the first launch and a
/// second workspace cannot delete another workspace's entry.
#[must_use]
pub(crate) fn reconcile_run_at_startup(
    enabled: bool,
    workspace_name: Option<&str>,
) -> Option<bool> {
    let result = if distribution::updates_managed_by_store() {
        reconcile_startup_task(enabled, workspace_name)
    } else if enabled {
        register_run_at_startup(workspace_name).map(|()| None)
    } else {
        read_run_command().and_then(|command| {
            let executable = std::env::current_exe().context("resolve current executable path")?;
            Ok(command
                .filter(|command| command_launches(command, &executable, workspace_name))
                .map(|_| true))
        })
    };

    result.unwrap_or_else(|error| {
        tracing::warn!(%error, enabled, workspace = ?workspace_name, "failed to reconcile run-at-startup state");
        None
    })
}

fn register_run_at_startup(workspace_name: Option<&str>) -> Result<()> {
    let executable = std::env::current_exe().context("resolve current executable path")?;
    let command = startup_command_for_path(&executable, workspace_name);
    let value_name = encode_wide(STARTUP_VALUE_NAME);
    let subkey = encode_wide(RUN_SUBKEY);
    let value_data = encode_wide(&command);
    let value_byte_len = u32::try_from(std::mem::size_of_val(value_data.as_slice()))
        .context("startup registry value too large")?;

    // SAFETY: static HKCU hive, UTF-16 NUL-terminated subkey/value strings, and
    // a valid REG_SZ UTF-16 buffer whose lifetime outlives the call.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value_name.as_ptr()),
            REG_SZ.0,
            Some(value_data.as_ptr().cast()),
            value_byte_len,
        )
    }
    .ok()
    .context("write startup registry value")
}

fn read_run_command() -> Result<Option<String>> {
    let value_name = encode_wide(STARTUP_VALUE_NAME);
    let subkey = encode_wide(RUN_SUBKEY);
    let mut buffer = vec![0u16; 2_048];
    let mut byte_len = u32::try_from(std::mem::size_of_val(buffer.as_slice()))
        .context("startup registry buffer too large")?;

    // SAFETY: the subkey/value strings are NUL-terminated and `byte_len`
    // describes the writable size of `buffer`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value_name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&raw mut byte_len),
        )
    };

    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        status.ok().context("read startup registry value")?;
    }
    buffer.truncate(byte_len as usize / 2);
    Ok(Some(
        String::from_utf16_lossy(&buffer)
            .trim_end_matches('\0')
            .to_owned(),
    ))
}

fn unregister_run_at_startup(workspace_name: Option<&str>) -> Result<()> {
    if read_run_command()?.is_some_and(|command| {
        parse_startup_command(&command)
            .is_some_and(|(_, target)| !same_workspace(target, workspace_name))
    }) {
        return Ok(());
    }

    let value_name = encode_wide(STARTUP_VALUE_NAME);
    let subkey = encode_wide(RUN_SUBKEY);

    // SAFETY: static HKCU hive and UTF-16 NUL-terminated subkey/value strings.
    let status = unsafe {
        RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value_name.as_ptr()),
        )
    };

    if status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        status.ok().context("delete startup registry value")
    }
}

/// Run a blocking `WinRT` call away from the UI thread's apartment.
fn on_winrt_thread<T: Send + 'static>(
    call: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    std::thread::spawn(call)
        .join()
        .map_err(|_| anyhow::anyhow!("startup-task worker panicked"))?
}

fn startup_task() -> Result<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))
        .and_then(|operation| operation.join())
        .context("open the package startup task")
}

fn is_enabled(state: StartupTaskState) -> bool {
    state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy
}

fn set_startup_task(enabled: bool) -> Result<bool> {
    let task = startup_task()?;
    if enabled {
        let state = task
            .RequestEnableAsync()
            .and_then(|operation| operation.join())
            .context("enable the package startup task")?;
        if !is_enabled(state) {
            tracing::warn!(
                state = state.0,
                "Windows keeps the startup task disabled; enable it in Settings > Apps > Startup"
            );
        }
        Ok(is_enabled(state))
    } else {
        task.Disable().context("disable the package startup task")?;
        Ok(false)
    }
}

fn reconcile_startup_task(enabled: bool, workspace_name: Option<&str>) -> Result<Option<bool>> {
    // The package task launches without arguments, so only the default
    // workspace adopts a task that was enabled from Windows Settings.
    let is_default = workspace_name.is_none();
    on_winrt_thread(move || {
        let state = startup_task()?.State().context("read startup task state")?;
        Ok(if is_enabled(state) {
            (!enabled && is_default).then_some(true)
        } else if !enabled {
            None
        } else if state == StartupTaskState::Disabled {
            (!set_startup_task(true)?).then_some(false)
        } else {
            Some(false)
        })
    })
}

fn startup_command_for_path(executable: &Path, workspace_name: Option<&str>) -> String {
    let mut command = quote_argument(&executable.display().to_string());
    if let Some(workspace_name) = workspace_name.filter(|value| !value.trim().is_empty()) {
        command.push_str(" --workspace ");
        command.push_str(&quote_argument(workspace_name));
    }
    command
}

fn quote_argument(argument: &str) -> String {
    format!("\"{argument}\"")
}

/// Split a `Run` command written by the app or installer into its executable
/// and workspace. Returns `None` for any other command shape.
fn parse_startup_command(command: &str) -> Option<(&str, Option<&str>)> {
    let (executable, rest) = command.trim().strip_prefix('"')?.split_once('"')?;
    let rest = rest.trim();
    if rest.is_empty() {
        return Some((executable, None));
    }
    let workspace = rest
        .strip_prefix("--workspace ")?
        .trim()
        .strip_prefix('"')?
        .strip_suffix('"')?;
    Some((executable, Some(workspace)))
}

fn same_workspace(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => left.eq_ignore_ascii_case(right),
        (None, None) => true,
        _ => false,
    }
}

fn command_launches(command: &str, executable: &Path, workspace_name: Option<&str>) -> bool {
    parse_startup_command(command).is_some_and(|(target, workspace)| {
        target.to_lowercase() == executable.display().to_string().to_lowercase()
            && same_workspace(workspace, workspace_name)
    })
}

#[cfg(test)]
mod tests {
    use super::{command_launches, parse_startup_command, startup_command_for_path};
    use std::path::Path;

    #[test]
    fn startup_command_quotes_executable_and_omits_default_workspace() {
        let command =
            startup_command_for_path(Path::new(r"C:\Apps\Panopticon\panopticon.exe"), None);

        assert_eq!(command, r#""C:\Apps\Panopticon\panopticon.exe""#);
    }

    #[test]
    fn startup_command_includes_workspace_argument_when_present() {
        let command = startup_command_for_path(
            Path::new(r"C:\Apps\Panopticon\panopticon.exe"),
            Some("focus board"),
        );

        assert_eq!(
            command,
            r#""C:\Apps\Panopticon\panopticon.exe" --workspace "focus board""#
        );
        assert_eq!(
            parse_startup_command(&command),
            Some((r"C:\Apps\Panopticon\panopticon.exe", Some("focus board")))
        );
    }

    #[test]
    fn only_the_matching_executable_and_workspace_own_an_entry() {
        let installer_entry = r#""C:\Apps\Panopticon\panopticon.exe""#;
        let installed = Path::new(r"c:\apps\panopticon\Panopticon.exe");

        assert!(command_launches(installer_entry, installed, None));
        assert!(!command_launches(
            installer_entry,
            installed,
            Some("studio")
        ));
        assert!(!command_launches(
            installer_entry,
            Path::new(r"D:\Portable\panopticon.exe"),
            None
        ));
        assert!(parse_startup_command("panopticon.exe --other").is_none());
    }
}
