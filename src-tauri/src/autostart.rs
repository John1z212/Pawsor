//! Windows startup registration using the Task Scheduler 2.0 COM API, with automatic migration
//! from the legacy HKCU\...\Run key, preservation of user-disabled state, moved-executable updates,
//! and graceful fallback to HKCU\...\Run when Task Scheduler is unavailable.

use std::path::Path;
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Security::Authentication::Identity::{GetUserNameExW, NameSamCompatible},
        System::{
            Com::*,
            Registry::*,
            TaskScheduler::*,
            Variant::VARIANT,
            WindowsProgramming::GetComputerNameW,
        },
    },
};

const RUN_SUBKEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const STARTUP_APPROVED_SUBKEY: PCWSTR =
    w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const VALUE_PAWSOR: PCWSTR = w!("Pawsor");
const VALUE_LEGACY_GAU: PCWSTR = w!("Gau");

pub const AUTOSTART_ARG: &str = "--autostart";
pub const TASK_PRIORITY: i32 = 4;
pub const TASK_TIME_LIMIT: &str = "PT0S";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub machine: String,
    pub user: String,
    pub user_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskSpec {
    pub name: String,
    pub exe_path: String,
    pub working_dir: Option<String>,
    pub args: String,
    pub user_id: String,
    pub enabled: bool,
}

impl TaskSpec {
    pub fn new(name: &str, exe_path: &str, user_id: &str, enabled: bool) -> Self {
        let clean = exe_path.trim().trim_matches('"').to_string();
        let working_dir = Path::new(&clean)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty());
        Self {
            name: name.to_string(),
            exe_path: clean,
            working_dir,
            args: AUTOSTART_ARG.to_string(),
            user_id: user_id.to_string(),
            enabled,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingTask {
    pub enabled: bool,
    pub path: Option<String>,
    pub args: Option<String>,
    pub priority: Option<i32>,
    pub execution_time_limit: Option<String>,
    pub disallow_on_batteries: Option<bool>,
    pub stop_on_batteries: Option<bool>,
    pub run_level_least_privilege: bool,
    pub logon_user_id: Option<String>,
    pub logon_delay: Option<String>,
}

impl ExistingTask {
    pub fn matches_spec(&self, spec: &TaskSpec) -> bool {
        self.enabled == spec.enabled
            && self
                .path
                .as_deref()
                .is_some_and(|p| same_exe_path(p, &spec.exe_path))
            && self.args.as_deref().unwrap_or("").trim() == spec.args
            && self.priority == Some(TASK_PRIORITY)
            && self
                .execution_time_limit
                .as_deref()
                .is_some_and(|s| s.trim().eq_ignore_ascii_case(TASK_TIME_LIMIT))
            && self.disallow_on_batteries == Some(false)
            && self.stop_on_batteries == Some(false)
            && self.run_level_least_privilege
            && self
                .logon_user_id
                .as_deref()
                .is_some_and(|u| same_user_id(u, &spec.user_id))
            && self
                .logon_delay
                .as_deref()
                .is_none_or(|d| d.trim().is_empty() || d.trim().eq_ignore_ascii_case("PT0S"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Disabled,
    TaskUnchanged { enabled: bool },
    TaskUpserted { enabled: bool },
    FallbackRun { preserved_disabled: bool },
}

pub trait AutostartBackend {
    fn get_task(&mut self, name: &str) -> std::result::Result<Option<ExistingTask>, String>;
    fn upsert_task(&mut self, spec: &TaskSpec) -> std::result::Result<(), String>;
    fn delete_task(&mut self, name: &str) -> std::result::Result<(), String>;
    fn write_run_entry(&mut self, cmd: &str) -> std::result::Result<(), String>;
    fn delete_run_entry(&mut self);
    fn delete_legacy_gau_run(&mut self);
    fn read_startup_approved(&mut self) -> Option<Vec<u8>>;
    fn clear_startup_approved(&mut self);
}

fn sanitize_task_segment(raw: &str, fallback: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.trim().chars() {
        let bad = ch.is_control()
            || matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|');
        out.push(if bad { '_' } else { ch });
    }
    let trimmed = out.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Builds a Task Scheduler task name scoped to the current machine and user so it never collides
/// with the legacy `"Pawsor"` task name or with other user accounts on the same PC.
pub fn task_name_for(machine: &str, user: &str) -> String {
    let m = sanitize_task_segment(machine, "PC");
    let u = sanitize_task_segment(user, "User");
    format!("Pawsor-{m}-{u}")
}

/// Parses Windows `Explorer\StartupApproved\Run` REG_BINARY data.
/// Bit 0 of the first byte is set (`0x03`, `0x07`, `0x01`, ...) when the user disabled the item
/// in Task Manager -> Startup apps, and clear (`0x02`, `0x06`) when enabled.
pub fn is_startup_approved_disabled(data: Option<&[u8]>) -> bool {
    data.and_then(|b| b.first()).is_some_and(|&b0| (b0 & 1) != 0)
}

pub fn format_quoted_exe(exe_path: &str) -> String {
    format!("\"{}\"", exe_path.trim().trim_matches('"'))
}

pub fn format_run_command(exe_path: &str) -> String {
    format!("{} {AUTOSTART_ARG}", format_quoted_exe(exe_path))
}

pub fn same_exe_path(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().trim_matches('"').replace('/', "\\");
    norm(a).eq_ignore_ascii_case(&norm(b))
}

fn same_user_id(existing: &str, expected: &str) -> bool {
    let a = existing.trim();
    let b = expected.trim();
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    // Windows may normalize local user IDs to bare username or SID in some views; match bare user if unambiguous
    if let Some((_, short_b)) = b.rsplit_once('\\') {
        if a.eq_ignore_ascii_case(short_b) {
            return true;
        }
    }
    false
}

/// Pure reconciliation state machine shared by production Windows code and unit tests.
///
/// - `explicit == false`: background startup sync (preserves Task Manager `StartupApproved\Run`
///   and Task Scheduler disabled state while still migrating or updating moved exe paths).
/// - `explicit == true`: user toggled "Launch on Windows startup" in Settings (explicitly enables
///   or deletes startup registration).
pub fn reconcile(
    backend: &mut dyn AutostartBackend,
    on: bool,
    explicit: bool,
    exe_path: &str,
    id: &Identity,
) -> std::result::Result<Outcome, String> {
    let task_name = task_name_for(&id.machine, &id.user);
    backend.delete_legacy_gau_run();

    if !on {
        let _ = backend.delete_task(&task_name);
        backend.delete_run_entry();
        return Ok(Outcome::Disabled);
    }

    let approved_disabled = is_startup_approved_disabled(backend.read_startup_approved().as_deref());

    match backend.get_task(&task_name) {
        Ok(Some(existing)) => {
            let desired_enabled = if explicit { true } else { existing.enabled };
            let spec = TaskSpec::new(&task_name, exe_path, &id.user_id, desired_enabled);
            if existing.matches_spec(&spec) {
                backend.delete_run_entry();
                if explicit {
                    backend.clear_startup_approved();
                }
                Ok(Outcome::TaskUnchanged {
                    enabled: desired_enabled,
                })
            } else {
                match backend.upsert_task(&spec) {
                    Ok(()) => {
                        backend.delete_run_entry();
                        if explicit {
                            backend.clear_startup_approved();
                        }
                        Ok(Outcome::TaskUpserted {
                            enabled: desired_enabled,
                        })
                    }
                    Err(e) => {
                        if !desired_enabled {
                            // Existing task is already disabled; do not fall back to an enabled Run entry
                            Err(e)
                        } else {
                            write_run_fallback(backend, exe_path, explicit, approved_disabled)
                        }
                    }
                }
            }
        }
        Ok(None) => {
            let desired_enabled = if explicit { true } else { !approved_disabled };
            let spec = TaskSpec::new(&task_name, exe_path, &id.user_id, desired_enabled);
            match backend.upsert_task(&spec) {
                Ok(()) => {
                    // Delete Run entry ONLY AFTER the Task Scheduler task is registered successfully
                    backend.delete_run_entry();
                    if explicit {
                        backend.clear_startup_approved();
                    }
                    Ok(Outcome::TaskUpserted {
                        enabled: desired_enabled,
                    })
                }
                Err(_) => write_run_fallback(backend, exe_path, explicit, approved_disabled),
            }
        }
        Err(_) => write_run_fallback(backend, exe_path, explicit, approved_disabled),
    }
}

fn write_run_fallback(
    backend: &mut dyn AutostartBackend,
    exe_path: &str,
    explicit: bool,
    approved_disabled: bool,
) -> std::result::Result<Outcome, String> {
    let cmd = format_run_command(exe_path);
    backend.write_run_entry(&cmd)?;
    if explicit {
        backend.clear_startup_approved();
    }
    Ok(Outcome::FallbackRun {
        preserved_disabled: !explicit && approved_disabled,
    })
}

pub fn current_identity() -> Identity {
    let machine = query_computer_name()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "PC".to_string());

    if let Some(sam) = query_sam_user_name() {
        if let Some((_, u)) = sam.rsplit_once('\\') {
            if !u.trim().is_empty() {
                return Identity {
                    machine,
                    user: u.to_string(),
                    user_id: sam,
                };
            }
        }
    }

    let user = std::env::var("USERNAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "User".to_string());
    let domain = std::env::var("USERDOMAIN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| machine.clone());
    let user_id = format!("{domain}\\{user}");
    Identity {
        machine,
        user,
        user_id,
    }
}

fn query_computer_name() -> Option<String> {
    unsafe {
        let mut len = 64u32;
        let mut buf = vec![0u16; len as usize];
        if GetComputerNameW(Some(PWSTR(buf.as_mut_ptr())), &mut len).is_ok() && len > 0 {
            let s = String::from_utf16_lossy(&buf[..len as usize]);
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn query_sam_user_name() -> Option<String> {
    unsafe {
        let mut len = 0u32;
        let _ = GetUserNameExW(NameSamCompatible, None, &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        if GetUserNameExW(NameSamCompatible, Some(PWSTR(buf.as_mut_ptr())), &mut len)
            && len > 0
        {
            let slice = &buf[..len as usize];
            let trimmed = slice.iter().take_while(|&&c| c != 0).copied().collect::<Vec<_>>();
            let s = String::from_utf16_lossy(&trimmed);
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
    }
    None
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn init() -> Result<Self> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr.is_ok() {
                Ok(Self {
                    should_uninit: true,
                })
            } else if hr == RPC_E_CHANGED_MODE {
                Ok(Self {
                    should_uninit: false,
                })
            } else {
                Err(Error::from_hresult(hr))
            }
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

struct WinBackend {
    root: Option<ITaskFolder>,
    service: Option<ITaskService>,
    // Must drop last so COM interfaces release before CoUninitialize().
    _com: Option<ComGuard>,
}

impl WinBackend {
    fn new() -> Self {
        let com = ComGuard::init().ok();
        Self {
            root: None,
            service: None,
            _com: com,
        }
    }

    fn connect(&mut self) -> std::result::Result<(ITaskService, ITaskFolder), String> {
        if let (Some(svc), Some(root)) = (&self.service, &self.root) {
            return Ok((svc.clone(), root.clone()));
        }
        if self._com.is_none() {
            return Err("COM initialization failed".to_string());
        }
        unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("CoCreateInstance(TaskScheduler): {e}"))?;
            let empty = VARIANT::default();
            service
                .Connect(&empty, &empty, &empty, &empty)
                .map_err(|e| format!("ITaskService::Connect: {e}"))?;
            let root = service
                .GetFolder(&BSTR::from("\\"))
                .map_err(|e| format!("ITaskService::GetFolder: {e}"))?;
            self.service = Some(service.clone());
            self.root = Some(root.clone());
            Ok((service, root))
        }
    }
}

fn is_not_found(err: &Error) -> bool {
    let code = err.code();
    code == HRESULT::from_win32(ERROR_FILE_NOT_FOUND.0)
        || code == HRESULT::from_win32(ERROR_PATH_NOT_FOUND.0)
}

fn inspect_registered_task(task: &IRegisteredTask) -> Result<ExistingTask> {
    unsafe {
        let enabled = task.Enabled()?.as_bool();
        let def = task.Definition()?;

        let mut path = None;
        let mut args = None;
        if let Ok(actions) = def.Actions() {
            let mut count = 0i32;
            if actions.Count(&mut count).is_ok() {
                for i in 1..=count {
                    if let Ok(action) = actions.get_Item(i) {
                        if let Ok(exec) = action.cast::<IExecAction>() {
                            let mut p = BSTR::new();
                            if exec.Path(&mut p).is_ok() {
                                path = Some(p.to_string());
                            }
                            let mut a = BSTR::new();
                            if exec.Arguments(&mut a).is_ok() {
                                args = Some(a.to_string());
                            }
                            break;
                        }
                    }
                }
            }
        }

        let (priority, execution_time_limit, disallow_on_batteries, stop_on_batteries) =
            if let Ok(settings) = def.Settings() {
                let mut prio = 0i32;
                let priority = settings.Priority(&mut prio).ok().map(|()| prio);
                let mut lim = BSTR::new();
                let execution_time_limit = settings
                    .ExecutionTimeLimit(&mut lim)
                    .ok()
                    .map(|()| lim.to_string());
                let mut dis = VARIANT_BOOL::default();
                let disallow_on_batteries = settings
                    .DisallowStartIfOnBatteries(&mut dis)
                    .ok()
                    .map(|()| dis.as_bool());
                let mut stp = VARIANT_BOOL::default();
                let stop_on_batteries = settings
                    .StopIfGoingOnBatteries(&mut stp)
                    .ok()
                    .map(|()| stp.as_bool());
                (
                    priority,
                    execution_time_limit,
                    disallow_on_batteries,
                    stop_on_batteries,
                )
            } else {
                (None, None, None, None)
            };

        let mut lvl = TASK_RUNLEVEL_TYPE::default();
        let run_level_least_privilege = def
            .Principal()
            .and_then(|p| p.RunLevel(&mut lvl))
            .is_ok()
            && lvl == TASK_RUNLEVEL_LUA;

        let mut logon_user_id = None;
        let mut logon_delay = None;
        if let Ok(triggers) = def.Triggers() {
            let mut count = 0i32;
            if triggers.Count(&mut count).is_ok() {
                for i in 1..=count {
                    if let Ok(trigger) = triggers.get_Item(i) {
                        if let Ok(logon) = trigger.cast::<ILogonTrigger>() {
                            let mut u = BSTR::new();
                            if logon.UserId(&mut u).is_ok() {
                                logon_user_id = Some(u.to_string());
                            }
                            let mut d = BSTR::new();
                            if logon.Delay(&mut d).is_ok() {
                                logon_delay = Some(d.to_string());
                            }
                            break;
                        }
                    }
                }
            }
        }

        Ok(ExistingTask {
            enabled,
            path,
            args,
            priority,
            execution_time_limit,
            disallow_on_batteries,
            stop_on_batteries,
            run_level_least_privilege,
            logon_user_id,
            logon_delay,
        })
    }
}

impl AutostartBackend for WinBackend {
    fn get_task(&mut self, name: &str) -> std::result::Result<Option<ExistingTask>, String> {
        let (_, root) = self.connect()?;
        unsafe {
            match root.GetTask(&BSTR::from(name)) {
                Ok(task) => inspect_registered_task(&task)
                    .map(Some)
                    .map_err(|e| format!("inspect_registered_task: {e}")),
                Err(e) if is_not_found(&e) => Ok(None),
                Err(e) => Err(format!("ITaskFolder::GetTask: {e}")),
            }
        }
    }

    fn upsert_task(&mut self, spec: &TaskSpec) -> std::result::Result<(), String> {
        let (service, root) = self.connect()?;
        unsafe {
            let def: ITaskDefinition = service
                .NewTask(0)
                .map_err(|e| format!("ITaskService::NewTask: {e}"))?;

            if let Ok(info) = def.RegistrationInfo() {
                let _ = info.SetDescription(&BSTR::from(
                    "Launch Pawsor desktop pet cursor when you sign in.",
                ));
            }

            let principal = def
                .Principal()
                .map_err(|e| format!("ITaskDefinition::Principal: {e}"))?;
            principal
                .SetUserId(&BSTR::from(&spec.user_id))
                .map_err(|e| format!("IPrincipal::SetUserId: {e}"))?;
            principal
                .SetLogonType(TASK_LOGON_INTERACTIVE_TOKEN)
                .map_err(|e| format!("IPrincipal::SetLogonType: {e}"))?;
            principal
                .SetRunLevel(TASK_RUNLEVEL_LUA)
                .map_err(|e| format!("IPrincipal::SetRunLevel: {e}"))?;

            let settings = def
                .Settings()
                .map_err(|e| format!("ITaskDefinition::Settings: {e}"))?;
            settings
                .SetEnabled(VARIANT_BOOL::from(spec.enabled))
                .map_err(|e| format!("ITaskSettings::SetEnabled: {e}"))?;
            settings
                .SetPriority(TASK_PRIORITY)
                .map_err(|e| format!("ITaskSettings::SetPriority: {e}"))?;
            settings
                .SetExecutionTimeLimit(&BSTR::from(TASK_TIME_LIMIT))
                .map_err(|e| format!("ITaskSettings::SetExecutionTimeLimit: {e}"))?;
            settings
                .SetDisallowStartIfOnBatteries(VARIANT_BOOL::from(false))
                .map_err(|e| format!("ITaskSettings::SetDisallowStartIfOnBatteries: {e}"))?;
            settings
                .SetStopIfGoingOnBatteries(VARIANT_BOOL::from(false))
                .map_err(|e| format!("ITaskSettings::SetStopIfGoingOnBatteries: {e}"))?;
            let _ = settings.SetAllowDemandStart(VARIANT_BOOL::from(true));
            let _ = settings.SetStartWhenAvailable(VARIANT_BOOL::from(false));
            let _ = settings.SetMultipleInstances(TASK_INSTANCES_IGNORE_NEW);

            let triggers = def
                .Triggers()
                .map_err(|e| format!("ITaskDefinition::Triggers: {e}"))?;
            let trigger = triggers
                .Create(TASK_TRIGGER_LOGON)
                .map_err(|e| format!("ITriggerCollection::Create: {e}"))?;
            let logon: ILogonTrigger = trigger
                .cast()
                .map_err(|e| format!("ITrigger::cast(ILogonTrigger): {e}"))?;
            logon
                .SetUserId(&BSTR::from(&spec.user_id))
                .map_err(|e| format!("ILogonTrigger::SetUserId: {e}"))?;
            logon
                .SetEnabled(VARIANT_BOOL::from(true))
                .map_err(|e| format!("ILogonTrigger::SetEnabled: {e}"))?;

            let actions = def
                .Actions()
                .map_err(|e| format!("ITaskDefinition::Actions: {e}"))?;
            let action = actions
                .Create(TASK_ACTION_EXEC)
                .map_err(|e| format!("IActionCollection::Create: {e}"))?;
            let exec: IExecAction = action
                .cast()
                .map_err(|e| format!("IAction::cast(IExecAction): {e}"))?;
            exec.SetPath(&BSTR::from(format_quoted_exe(&spec.exe_path)))
                .map_err(|e| format!("IExecAction::SetPath: {e}"))?;
            exec.SetArguments(&BSTR::from(&spec.args))
                .map_err(|e| format!("IExecAction::SetArguments: {e}"))?;
            if let Some(dir) = &spec.working_dir {
                let _ = exec.SetWorkingDirectory(&BSTR::from(dir));
            }

            let empty = VARIANT::default();
            root.RegisterTaskDefinition(
                &BSTR::from(&spec.name),
                &def,
                TASK_CREATE_OR_UPDATE.0,
                &empty,
                &empty,
                TASK_LOGON_INTERACTIVE_TOKEN,
                &empty,
            )
            .map_err(|e| format!("ITaskFolder::RegisterTaskDefinition: {e}"))?;
            Ok(())
        }
    }

    fn delete_task(&mut self, name: &str) -> std::result::Result<(), String> {
        let (_, root) = self.connect()?;
        unsafe {
            match root.DeleteTask(&BSTR::from(name), 0) {
                Ok(()) => Ok(()),
                Err(e) if is_not_found(&e) => Ok(()),
                Err(e) => Err(format!("ITaskFolder::DeleteTask: {e}")),
            }
        }
    }

    fn write_run_entry(&mut self, cmd: &str) -> std::result::Result<(), String> {
        unsafe {
            let h = HSTRING::from(cmd);
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_SUBKEY,
                VALUE_PAWSOR,
                REG_SZ.0,
                Some(h.as_ptr().cast()),
                (h.len() as u32 + 1) * 2,
            )
            .ok()
            .map_err(|e| format!("RegSetKeyValueW(Run\\Pawsor): {e}"))
        }
    }

    fn delete_run_entry(&mut self) {
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_SUBKEY, VALUE_PAWSOR);
        }
    }

    fn delete_legacy_gau_run(&mut self) {
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_SUBKEY, VALUE_LEGACY_GAU);
        }
    }

    fn read_startup_approved(&mut self) -> Option<Vec<u8>> {
        unsafe {
            let mut size = 0u32;
            let mut kind = REG_VALUE_TYPE::default();
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                STARTUP_APPROVED_SUBKEY,
                VALUE_PAWSOR,
                RRF_RT_REG_BINARY,
                Some(&mut kind),
                None,
                Some(&mut size),
            );
            if status != ERROR_SUCCESS || size == 0 || size > 256 {
                return None;
            }
            let mut buf = vec![0u8; size as usize];
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                STARTUP_APPROVED_SUBKEY,
                VALUE_PAWSOR,
                RRF_RT_REG_BINARY,
                Some(&mut kind),
                Some(buf.as_mut_ptr().cast()),
                Some(&mut size),
            );
            if status == ERROR_SUCCESS {
                buf.truncate(size as usize);
                Some(buf)
            } else {
                None
            }
        }
    }

    fn clear_startup_approved(&mut self) {
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, STARTUP_APPROVED_SUBKEY, VALUE_PAWSOR);
        }
    }
}

/// Applies the Windows startup setting synchronously on the current thread.
pub fn apply(on: bool, explicit: bool) -> Result<()> {
    let exe = std::env::current_exe()?;
    let exe_s = exe.display().to_string();
    let id = current_identity();
    let mut backend = WinBackend::new();
    reconcile(&mut backend, on, explicit, &exe_s, &id)
        .map(|_| ())
        .map_err(|msg| Error::new(E_FAIL, msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MockBackend {
        task: Option<ExistingTask>,
        task_name_seen: Option<String>,
        last_upserted: Option<TaskSpec>,
        run_entry: Option<String>,
        legacy_gau_present: bool,
        startup_approved: Option<Vec<u8>>,
        fail_get_task: bool,
        fail_upsert_task: bool,
        events: Vec<String>,
    }

    impl MockBackend {
        fn matching_task(exe: &str, user_id: &str, enabled: bool) -> ExistingTask {
            ExistingTask {
                enabled,
                path: Some(format_quoted_exe(exe)),
                args: Some(AUTOSTART_ARG.into()),
                priority: Some(TASK_PRIORITY),
                execution_time_limit: Some(TASK_TIME_LIMIT.into()),
                disallow_on_batteries: Some(false),
                stop_on_batteries: Some(false),
                run_level_least_privilege: true,
                logon_user_id: Some(user_id.into()),
                logon_delay: None,
            }
        }
    }

    impl AutostartBackend for MockBackend {
        fn get_task(&mut self, name: &str) -> std::result::Result<Option<ExistingTask>, String> {
            self.task_name_seen = Some(name.to_string());
            self.events.push(format!("get_task:{name}"));
            if self.fail_get_task {
                return Err("task scheduler unavailable".into());
            }
            Ok(self.task.clone())
        }

        fn upsert_task(&mut self, spec: &TaskSpec) -> std::result::Result<(), String> {
            self.events
                .push(format!("upsert_task:{}:enabled={}", spec.name, spec.enabled));
            if self.fail_upsert_task {
                return Err("access denied".into());
            }
            self.task = Some(ExistingTask {
                enabled: spec.enabled,
                path: Some(format_quoted_exe(&spec.exe_path)),
                args: Some(spec.args.clone()),
                priority: Some(TASK_PRIORITY),
                execution_time_limit: Some(TASK_TIME_LIMIT.into()),
                disallow_on_batteries: Some(false),
                stop_on_batteries: Some(false),
                run_level_least_privilege: true,
                logon_user_id: Some(spec.user_id.clone()),
                logon_delay: None,
            });
            self.last_upserted = Some(spec.clone());
            Ok(())
        }

        fn delete_task(&mut self, name: &str) -> std::result::Result<(), String> {
            self.events.push(format!("delete_task:{name}"));
            self.task = None;
            Ok(())
        }

        fn write_run_entry(&mut self, cmd: &str) -> std::result::Result<(), String> {
            self.events.push(format!("write_run:{cmd}"));
            self.run_entry = Some(cmd.to_string());
            Ok(())
        }

        fn delete_run_entry(&mut self) {
            self.events.push("delete_run".into());
            self.run_entry = None;
        }

        fn delete_legacy_gau_run(&mut self) {
            self.events.push("delete_gau".into());
            self.legacy_gau_present = false;
        }

        fn read_startup_approved(&mut self) -> Option<Vec<u8>> {
            self.startup_approved.clone()
        }

        fn clear_startup_approved(&mut self) {
            self.events.push("clear_approved".into());
            self.startup_approved = None;
        }
    }

    fn test_id() -> Identity {
        Identity {
            machine: "DESKTOP-ABC".into(),
            user: "alice".into(),
            user_id: "DESKTOP-ABC\\alice".into(),
        }
    }

    #[test]
    fn task_name_includes_machine_and_user_and_sanitizes() {
        assert_eq!(task_name_for("DESKTOP-ABC", "alice"), "Pawsor-DESKTOP-ABC-alice");
        assert_eq!(task_name_for("PC/1:2", "my*user?"), "Pawsor-PC_1_2-my_user_");
        assert_ne!(task_name_for("DESKTOP-ABC", "alice"), "Pawsor");
    }

    #[test]
    fn startup_approved_binary_flags_match_windows_spec() {
        assert!(!is_startup_approved_disabled(None));
        assert!(!is_startup_approved_disabled(Some(&[])));
        assert!(!is_startup_approved_disabled(Some(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])));
        assert!(!is_startup_approved_disabled(Some(&[0x06, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])));
        assert!(is_startup_approved_disabled(Some(&[0x03, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8])));
        assert!(is_startup_approved_disabled(Some(&[0x07, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8])));
        assert!(is_startup_approved_disabled(Some(&[0x01, 0, 0, 0])));
    }

    #[test]
    fn migrates_legacy_run_creates_task_before_deleting_run() {
        let mut b = MockBackend {
            run_entry: Some("\"C:\\Old\\Pawsor.exe\" --autostart".into()),
            legacy_gau_present: true,
            startup_approved: Some(vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Pawsor\\Pawsor.exe", &test_id()).unwrap();
        assert_eq!(out, Outcome::TaskUpserted { enabled: true });
        assert!(b.run_entry.is_none());
        assert!(!b.legacy_gau_present);
        let spec = b.last_upserted.as_ref().unwrap();
        assert_eq!(spec.name, "Pawsor-DESKTOP-ABC-alice");
        assert_eq!(spec.exe_path, "D:\\Pawsor\\Pawsor.exe");
        assert_eq!(spec.args, "--autostart");
        assert!(spec.enabled);

        let upsert_pos = b.events.iter().position(|e| e.starts_with("upsert_task:")).unwrap();
        let delete_run_pos = b.events.iter().position(|e| e == "delete_run").unwrap();
        assert!(upsert_pos < delete_run_pos, "must register task before deleting Run");
    }

    #[test]
    fn migrates_disabled_startup_approved_run_and_keeps_it_disabled() {
        let mut b = MockBackend {
            run_entry: Some("\"D:\\Pawsor\\Pawsor.exe\" --autostart".into()),
            startup_approved: Some(vec![0x03, 0, 0, 0, 9, 8, 7, 6, 5, 4, 3, 2]),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Pawsor\\Pawsor.exe", &test_id()).unwrap();
        assert_eq!(out, Outcome::TaskUpserted { enabled: false });
        assert!(!b.task.as_ref().unwrap().enabled);
        assert!(b.run_entry.is_none());
    }

    #[test]
    fn preserves_task_disabled_in_task_scheduler_on_startup_sync() {
        let id = test_id();
        let mut b = MockBackend {
            task: Some(MockBackend::matching_task(
                "D:\\Pawsor\\Pawsor.exe",
                &id.user_id,
                false,
            )),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Pawsor\\Pawsor.exe", &id).unwrap();
        assert_eq!(out, Outcome::TaskUnchanged { enabled: false });
        assert!(!b.task.as_ref().unwrap().enabled);
        assert!(b.last_upserted.is_none());
    }

    #[test]
    fn updates_moved_exe_path_and_preserves_disabled_state() {
        let id = test_id();
        let mut b = MockBackend {
            task: Some(MockBackend::matching_task(
                "C:\\Downloads\\Pawsor.exe",
                &id.user_id,
                false,
            )),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Apps\\Pawsor\\Pawsor.exe", &id).unwrap();
        assert_eq!(out, Outcome::TaskUpserted { enabled: false });
        let t = b.task.as_ref().unwrap();
        assert!(!t.enabled);
        assert!(same_exe_path(t.path.as_deref().unwrap(), "D:\\Apps\\Pawsor\\Pawsor.exe"));
    }

    #[test]
    fn updates_moved_exe_path_when_enabled() {
        let id = test_id();
        let mut b = MockBackend {
            task: Some(MockBackend::matching_task(
                "C:\\Downloads\\Pawsor.exe",
                &id.user_id,
                true,
            )),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Tools\\Pawsor.exe", &id).unwrap();
        assert_eq!(out, Outcome::TaskUpserted { enabled: true });
        let t = b.task.as_ref().unwrap();
        assert!(t.enabled);
        assert!(same_exe_path(t.path.as_deref().unwrap(), "D:\\Tools\\Pawsor.exe"));
    }

    #[test]
    fn falls_back_to_run_when_task_creation_fails_without_deleting_run() {
        let mut b = MockBackend {
            run_entry: Some("\"C:\\Old\\Pawsor.exe\" --autostart".into()),
            fail_upsert_task: true,
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Pawsor\\Pawsor.exe", &test_id()).unwrap();
        assert_eq!(out, Outcome::FallbackRun { preserved_disabled: false });
        assert_eq!(
            b.run_entry.as_deref(),
            Some("\"D:\\Pawsor\\Pawsor.exe\" --autostart")
        );
        assert!(!b.events.iter().any(|e| e == "delete_run"));
    }

    #[test]
    fn fallback_to_run_keeps_startup_approved_disabled_on_non_explicit_sync() {
        let mut b = MockBackend {
            run_entry: Some("\"D:\\Pawsor\\Pawsor.exe\" --autostart".into()),
            startup_approved: Some(vec![0x03, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
            fail_get_task: true,
            ..Default::default()
        };
        let out = reconcile(&mut b, true, false, "D:\\Pawsor\\Pawsor.exe", &test_id()).unwrap();
        assert_eq!(out, Outcome::FallbackRun { preserved_disabled: true });
        assert!(b.startup_approved.is_some());
    }

    #[test]
    fn explicit_enable_reenables_disabled_task_and_clears_approved() {
        let id = test_id();
        let mut b = MockBackend {
            task: Some(MockBackend::matching_task(
                "D:\\Pawsor\\Pawsor.exe",
                &id.user_id,
                false,
            )),
            startup_approved: Some(vec![0x03, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
            ..Default::default()
        };
        let out = reconcile(&mut b, true, true, "D:\\Pawsor\\Pawsor.exe", &id).unwrap();
        assert_eq!(out, Outcome::TaskUpserted { enabled: true });
        assert!(b.task.as_ref().unwrap().enabled);
        assert!(b.startup_approved.is_none());
    }

    #[test]
    fn turning_off_deletes_both_task_and_run_entry() {
        let id = test_id();
        let mut b = MockBackend {
            task: Some(MockBackend::matching_task(
                "D:\\Pawsor\\Pawsor.exe",
                &id.user_id,
                true,
            )),
            run_entry: Some("\"D:\\Pawsor\\Pawsor.exe\" --autostart".into()),
            ..Default::default()
        };
        let out = reconcile(&mut b, false, true, "D:\\Pawsor\\Pawsor.exe", &id).unwrap();
        assert_eq!(out, Outcome::Disabled);
        assert!(b.task.is_none());
        assert!(b.run_entry.is_none());
        assert!(b.events.contains(&"delete_task:Pawsor-DESKTOP-ABC-alice".to_string()));
        assert!(b.events.contains(&"delete_run".to_string()));
    }
}
