//! The work behind the buttons. Runs in the background and reports with events.
use crate::app::{Cmd, Event, How, Job, Lock, Release, Stick, StickAction, UndoPlan};
use crate::plan::{is_newer, make_plan, plan_once_more, Choice, Pc, Step, Switch, Topic, Worked};
use crate::release::{self, LoadError, EXE};
use crate::report::{self, About, Report};
use crate::texts::{fill, text, Lang, T};
use crate::{pc, sys, zip};
use gpu_unlock::model::VERSION_TAG;
use gpu_unlock::win32::{self, UsbTargetInfo, CREATE_NO_WINDOW};
use gpu_unlock::older::{self, Older};
use gpu_unlock::{disks, gpu_speed, install, internal_boot, logs, tweak};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What the work needs to know from the window.
pub struct Context {
    pub lang: Lang,
    pub files: Option<PathBuf>,
    /// For a newer version that takes over.
    pub arguments: Vec<String>,
}

pub fn exe_folder() -> PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default()
}

pub fn run(job: Job, ctx: &Context, send: &dyn Fn(Event)) {
    let result = match job {
        Job::ReadGuard => Ok(read_guard(true)),
        Job::LookAtPc => Ok(Event::Pc(Box::new(pc::look(ctx.files.as_deref())))),
        Job::LookForRelease => Ok(Event::Release(release::find_latest(10_000).ok().flatten())),
        Job::Setup { drive, release, how } => {
            set_up(&ThisPc, drive.as_deref(), how, ctx, send, &mut || get_files(release.clone(), ctx, send))
        }
        Job::Older { tag, report } => go_back(tag, report, ctx),
        Job::Report { message, number, measured, speed } => Ok(Event::Report(problem(message.as_deref(), number, measured, speed.as_deref(), ctx))),
        Job::Share { speed, before } => Ok(Event::Report(share(&speed, before))),
        Job::Measure => {
            let result=gpu_speed::run_isolated();
            crate::history::remember(&result);
            Ok(Event::Speed(result))
        },
        Job::Dashboard => Ok(open_dashboard(ctx)),
        Job::Sticks => Ok(Event::Sticks(find_sticks(ctx))),
        Job::WriteStick(stick, older) => write_stick(&stick, older, ctx, send),
        Job::JoinStick(stick) => join_stick(&stick, ctx),
        Job::SaveLog => save_log(ctx),
        Job::UndoPlan => undo_plan().map(Event::UndoPlan).map_err(|e| failed(e, "E22")),
        Job::Undo(plan) => undo(&plan).map(Event::UndoDone).map_err(|e| failed(e, "E22")),
        Job::Toggle(switch, on) => toggle(switch, on).map_err(|e| failed(e, "")),
        Job::Load { release, .. } => get_files(release, ctx, send).map(|f| f.map_or(Event::Leave, Event::Loaded)),
        // Windows could ask for the key of the drive after a change in the BIOS.
        Job::BiosNow { pause: true } if win32::pause_bitlocker(2).is_err() => Ok(Event::PauseFailed),
        // Some boards refuse the first try.
        Job::BiosNow { .. } => Ok(if sys::restart("/fw") || sys::restart("/fw") { Event::Leave } else { Event::BiosFailed }),
    };
    send(result.unwrap_or_else(|problem| problem));
}

fn failed(message: String, number: &'static str) -> Event {
    Event::Failed { message, number, hint: None }
}

/// The setup stopped. If the partition is the reason, another try does not help.
fn setup_failed(message: String, lang: Lang) -> Event {
    let why = match () {
        _ if internal_boot::is_several_error(&message) => T::TwoPartitions,
        _ if internal_boot::is_encrypted_error(&message) => T::BitLockerPartition,
        _ => return copy_failed(message),
    };
    failed(text(why, lang).into(), "E20")
}

/// The setup or the stick did not work, or files of the program are missing.
fn copy_failed(message: String) -> Event {
    let files = ["EFI version does not match", "Invalid source file", "Firmware asset", "Could not locate"].iter().any(|start| message.starts_with(start));
    failed(message, if files { "E15" } else { "E14" })
}

// --- Files of this version ----------------------------------------------------

/// Without internet the package beside the program is the only way, so what is wrong with it helps more.
fn load_message(online: LoadError, local: Option<&LoadError>, lang: Lang) -> String {
    match (online, local) {
        (LoadError::NoConnection(_), Some(LoadError::Other(text))) => text.clone(),
        (LoadError::Other(text), _) => text,
        (LoadError::NoConnection(code), _) => fill(T::NoGitHub, lang, &[&code.to_string()]),
    }
}

/// Downloads the files. None if they are newer, then their program has already taken over.
fn get_files(known: Option<Release>, ctx: &Context, send: &dyn Fn(Event)) -> Result<Option<PathBuf>, Event> {
    // A damaged package beside the program is not used. The download has its own check.
    let mut local = None;
    if !known.as_ref().is_some_and(|r| is_newer(VERSION_TAG,&r.tag)) {
        match release::offline(&exe_folder(),&mut |h,p|send(Event::Progress(h,p))) {
            Ok(Some(folder)) => return Ok(Some(folder)),
            Ok(None) => (),
            Err(e) => local = Some(e),
        }
    }
    let problem = |e: LoadError| {
        Event::Failed { message: load_message(e, local.as_ref(), ctx.lang), number: "E21", hint: Some(T::LoadFailed) }
    };
    let found = match known {
        Some(release) => Some(release),
        None => release::find_latest(15_000).map_err(problem)?,
    };
    let Some(found) = found else {
        return Err(problem(LoadError::Other(text(T::NotOnGitHub, ctx.lang).into())));
    };
    let folder = release::load(&found, Some(&exe_folder()), &mut |head, percent| send(Event::Progress(head, percent))).map_err(problem)?;
    if !is_newer(VERSION_TAG, &found.tag) {
        return Ok(Some(folder));
    }
    match Command::new(folder.join(EXE)).args(&ctx.arguments).current_dir(&folder).spawn() {
        Ok(_) => Ok(None),
        Err(e) => Err(problem(LoadError::Other(format!("{}: {e}", folder.join(EXE).display())))),
    }
}

// --- Setup ---------------------------------------------------------------------

/// The steps that change this PC, so that the tests can use a stand-in.
trait Machine {
    fn look(&self, files: Option<&Path>) -> Pc;
    fn package(&self, files: &Path) -> Result<(), String>;
    fn gsp(&self) -> Result<(), String>;
    fn resume(&self) -> Result<(), String>;
    /// False if the new partition has kept its drive letter.
    fn partition(&self, drive: &str) -> Result<bool, String>;
    fn check(&self, files: &Path) -> Result<(), String>;
    fn remove(&self) -> Result<(), String>;
    /// `froze`: the menu of the last try froze before it was visible.
    fn install(&self, files: &Path, froze: bool) -> Result<Installed, String>;
    /// So that Windows does not ask for the key of the drive after this many starts.
    fn pause_bitlocker(&self, starts: u32) -> Result<(), String>;
    /// The older version that the user went back to, or None for the newest one.
    fn remember(&self, choice: Option<&Choice>);
}

struct Installed {
    /// The unlock menu goes on by itself after the restart.
    by_itself: bool,
    /// Secure Boot does not know my key yet.
    needs_key: bool,
}

/// Only with BitLocker something has to pause.
fn pause(machine: &dyn Machine, pc: &Pc, starts: u32) -> Lock {
    if pc.lock_unknown { return Lock::Unknown; }
    match pc.bitlocker.then(|| machine.pause_bitlocker(starts)) {
        None => Lock::None,
        Some(Ok(())) => Lock::Paused,
        Some(Err(_)) => Lock::Failed,
    }
}

struct ThisPc;

impl Machine for ThisPc {
    fn look(&self, files: Option<&Path>) -> Pc {
        pc::look(files)
    }
    fn package(&self, files: &Path) -> Result<(), String> {
        release::check_package(files)
    }
    fn gsp(&self) -> Result<(), String> {
        tweak::tweak_gsp("enable", false).map(|_| ())
    }
    fn resume(&self) -> Result<(), String> {
        logs::auto_unlock().resume(false).map(|_| ())
    }
    fn partition(&self, drive: &str) -> Result<bool, String> {
        let answer = disk("partition", &[("GU_DISK_DRIVE", drive)])?;
        Ok(answer["warning"].as_str().is_none_or(str::is_empty))
    }
    fn check(&self, files: &Path) -> Result<(), String> {
        internal_boot::install_internal(Some(files), false, true, true, false).map(|_| ())
    }
    fn remove(&self) -> Result<(), String> {
        // The new files are copied next. Without them the card would not be unlocked at all.
        uninstall(false).map(|_| ())
    }
    fn install(&self, files: &Path, froze: bool) -> Result<Installed, String> {
        let report = internal_boot::install_internal(Some(files), true, false, true, froze)?;
        Ok(Installed { by_itself: report.auto_install, needs_key: report.needs_key })
    }
    fn pause_bitlocker(&self, starts: u32) -> Result<(), String> {
        win32::pause_bitlocker(starts)
    }
    fn remember(&self, choice: Option<&Choice>) {
        pc::save_choice(choice);
    }
}

/// Returns what could not be removed. That is no reason to stop half-way, an error is.
fn uninstall(clean_windows: bool) -> Result<Vec<String>, String> {
    install::uninstall(true, clean_windows, false).map(|report| report.warnings)
}

fn set_up(
    machine: &dyn Machine,
    drive: Option<&str>,
    how: How,
    ctx: &Context,
    send: &dyn Fn(Event),
    get_files: &mut dyn FnMut() -> Result<Option<PathBuf>, Event>,
) -> Result<Event, Event> {
    // From an older version that was chosen back to this one.
    let look = |files: Option<&Path>| {
        let mut pc = machine.look(files);
        pc.older = pc.older.filter(|_| how != How::Newest);
        pc
    };
    let make_plan = if how == How::OnceMore { plan_once_more } else { make_plan };
    let mut files = ctx.files.clone();
    let mut pc = look(files.as_deref());
    let mut plan = make_plan(&pc);
    if plan.steps.contains(&Step::Install) && files.is_none() {
        let Some(folder) = get_files()? else { return Ok(Event::Leave) };
        send(Event::Files(folder.clone()));
        send(Event::Progress(T::Working, None));
        // With the files the check knows more about an unlock that is already there.
        pc = look(Some(&folder));
        plan = make_plan(&pc);
        files = Some(folder);
    }
    let needs = |step| plan.steps.contains(&step);
    if plan.steps.is_empty() {
        return Ok(Event::LookAgain(Box::new(pc)));
    }
    // Only a drive that the user has seen may be changed.
    let drive = drive.filter(|d| pc.drives.iter().any(|known| known.letter == **d));
    if needs(Step::Partition) && drive.is_none() {
        return Ok(Event::DrivesChanged(Box::new(pc)));
    }

    if needs(Step::Install) {
        send(Event::Progress(T::DoCheck, Some(0.05)));
        let source = files.as_deref().ok_or_else(|| failed("Missing package".into(), "E15"))?;
        machine.package(source).map_err(|e| failed(e, "E15"))?;
    }
    let gsp_failed = needs(Step::Gsp) && machine.gsp().is_err();
    if needs(Step::Unpause) {
        machine.resume().map_err(copy_failed)?;
    }
    let mut letter_stays = false;
    if let Some(drive) = drive.filter(|_| needs(Step::Partition)) {
        send(Event::Progress(T::DoPartition, Some(0.25)));
        letter_stays = !machine.partition(drive).map_err(|e| {
            let full = e == "NO_SHRINK";
            let bitlocker = e == "BITLOCKER_ENCRYPTED";
            let message = if full {
                fill(T::NoShrink, ctx.lang, &[&format!("{drive}:")])
            } else if bitlocker {
                text(T::BitLockerPartition, ctx.lang).to_string()
            } else {
                e
            };
            let hint = if full { Some(T::DriveUntouched) } else { (!bitlocker).then_some(T::LookAtDrive) };
            Event::Failed { message, number: "E20", hint }
        })?;
    }
    let mut installed = None;
    let mut bitlocker = Lock::None;
    if let Some(files) = files.filter(|_| needs(Step::Install)) {
        send(Event::Progress(T::DoCheck, Some(0.50)));
        // Before an older unlock is removed, everything that can be checked must be fine.
        machine.check(&files).map_err(|e| setup_failed(e, ctx.lang))?;
        if needs(Step::Remove) {
            send(Event::Progress(T::DoRemove, None));
            machine.remove().map_err(copy_failed)?;
        }
        send(Event::Progress(T::DoCopy, Some(0.75)));
        installed = Some(machine.install(&files, pc.console_gap).map_err(|e| setup_failed(e, ctx.lang))?);
        machine.remember(None);
        // The next start and, if that one goes to the BIOS, the one after it.
        bitlocker = pause(machine, &pc, 2);
    }
    let needs = match &installed {
        Some(i) if i.needs_key => Some(Topic::SecureBoot),
        Some(_) if pc.boot == "CSM_STOPPED" => Some(Topic::Csm),
        _ => None,
    };
    Ok(Event::SetupDone { by_itself: installed.as_ref().is_some_and(|i| i.by_itself), installed: installed.is_some(), needs, gsp_failed, letter_stays, bitlocker })
}

// --- An older version and reports --------------------------------------------------------

fn go_back(tag: &'static str, with_report: bool, ctx: &Context) -> Result<Event, Event> {
    let (Some(older), Some(files)) = (Older::find(tag), &ctx.files) else { return Err(failed(format!("{tag} is missing."), "E15")) };
    let pc = pc::look(Some(files));
    // Before the change, because afterwards the state is a different one.
    let report = with_report.then(|| problem(None, None, None, None, ctx));
    older::install_on_pc(files, older, false).map_err(copy_failed)?;
    let bitlocker = pause(&ThisPc, &pc, 1);
    ThisPc.remember(Some(&Choice { version: tag.into(), instead_of: gpu_unlock::model::FIRMWARE_TAG.into(), reported: with_report }));
    Ok(Event::OlderDone { tag, report, bitlocker })
}

fn read_log(log: &logs::RunLogCandidate, cards: &[(String, Option<u16>)]) -> Option<report::Log> {
    let text = if log.unreadable {
        "The boot log was found but could not be read.".to_string()
    } else {
        log.snapshot.as_deref()?.to_owned()
    };
    let older_boot_note = (!log.from_current_boot).then(|| report::older_log_label(sys::local_date(log.mtime_unix)));
    Some(report::Log {
        name: log.name.clone(),
        text,
        is_from_here: report::is_from_here(log, cards),
        older_boot_note,
    })
}

/// Which version a report is about, its error number and if it has unlocked the card.
/// `page_number`: from the page of a setup that failed in Windows, today's start has nothing to do with it.
/// `found`: the version of the log for the report, only if nothing else is known.
fn about(pc: &Pc, failed_setup: bool, page_number: Option<&str>, measured: Option<bool>, speed: Option<&str>, logs: &[logs::RunLogCandidate], found: Option<&str>) -> About {
    let of = |version: &str, why: &str, unlocked| About { version: version.into(), why: why.into(), unlocked, ..About::default() };
    if failed_setup {
        return of(VERSION_TAG, page_number.unwrap_or(pc.boot_number), false);
    }
    // The number of this start belongs to the older version, which runs now.
    if let Some(replaced) = pc.replaced(measured) {
        return of(&replaced.instead_of, "", false);
    }
    let unlocked = measured.unwrap_or(pc.unlocked());
    let why = pc.number(measured);
    // After a setup whose menu did not open, it is about this version. The driver from before still runs then, and its
    // result and number say nothing about this version. Only a log of its own driver from this start does.
    if pc.missed > 0 {
        let own = |l: &logs::RunLogCandidate| l.from_current_boot && l.internal && l.dxe_run && l.version.as_deref() == Some(gpu_unlock::model::FIRMWARE_TAG);
        return if logs.iter().any(own) {
            About { boot: pc.boot.into(), speed: speed.unwrap_or_default().into(), ..of(VERSION_TAG, why, unlocked) }
        } else {
            of(VERSION_TAG, "E17", false)
        };
    }
    let of_this_start = logs.iter().find(|l| l.from_current_boot && !l.menu_action_only).and_then(|l| l.version.as_deref());
    let installed = Some(pc.version.as_str()).filter(|v| !v.is_empty());
    About {
        measured: measured.is_some(),
        boot: pc.boot.into(),
        speed: speed.unwrap_or_default().into(),
        ..of(of_this_start.or(installed).or(found).unwrap_or(VERSION_TAG), why, unlocked)
    }
}

/// Use one scan for the diagnosis and the attached boot log.
fn problem(message: Option<&str>, number: Option<&str>, measured: Option<bool>, speed: Option<&str>, ctx: &Context) -> Report {
    let (pc, scan) = pc::snapshot(ctx.files.as_deref());
    let mut facts = pc::facts(&pc,&scan);
    if !pc.cards.is_empty() && pc.cards.iter().all(|c| !c.supported) && message.is_none() {
        let speed = gpu_speed::run_isolated();
        return report::support_request(&facts, Some(&speed), VERSION_TAG);
    }
    let all_logs=scan.run_logs;
    let replaced = pc.replaced(measured);
    // When E17 is active, filter to internal logs FIRST so a USB stick log never masks an internal run (#83).
    let candidate_logs: Vec<logs::RunLogCandidate> = if facts.menu.is_some() {
        all_logs.into_iter().filter(|l| l.internal).collect()
    } else {
        all_logs
    };
    let frozen = logs::frozen_menu(&candidate_logs, pc.missed, gpu_unlock::model::FIRMWARE_TAG).filter(|_| replaced.is_none());
    let found = frozen.or_else(|| report::find_log(&candidate_logs, replaced.map(|c| c.instead_of.as_str())));
    facts.hybrid = found.is_some_and(|l| l.from_current_boot && l.hybrid_igpu);
    facts.from_stick = found.filter(|l| l.from_current_boot).map(started_from_stick);
    let log = found.and_then(|l| read_log(l, &facts.cards));
    let about = about(&pc, message.is_some(), number, measured, speed, &candidate_logs, found.and_then(|l| l.version.as_deref()));
    // A report about the setup says nothing about how the newer version ran here.
    if let Some(choice) = replaced.filter(|_| message.is_none()) {
        ThisPc.remember(Some(&Choice { reported: true, ..choice.clone() }));
    }
    let now = replaced.map(|c| Worked { version: c.version.clone(), date: sys::today() });
    let worked = now.or(pc.worked.clone()).filter(|w| w.version != about.version);
    report::problem(&facts, &about, message, worked.as_ref(), log.as_ref())
}

/// The automatic driver always comes from this PC, even if its log went to a stick.
fn started_from_stick(log: &logs::RunLogCandidate) -> bool {
    !log.internal && !log.dxe_run
}

fn share(speed: &gpu_speed::SpeedReport, before: Option<f64>) -> Report {
    let (pc,scan) = pc::snapshot(None);
    let facts = pc::facts(&pc,&scan);
    let logs=scan.run_logs;
    let of_this_start = logs.iter().find(|l| l.from_current_boot && l.unlock_ok);
    // An older one from this PC still says more than none.
    let found = of_this_start.or(logs.iter().find(|l| l.internal && !l.menu_action_only));
    let log = found.and_then(|l| read_log(l, &facts.cards));
    let version = of_this_start.and_then(|l| l.version.clone()).unwrap_or_default();
    report::result(&facts, speed, before, (&version, of_this_start.is_some()), log.as_ref())
}

fn read_guard(background: bool) -> Event {
    let state = tweak::inspect_idle_guard_platform();
    Event::Guard {active:state.active, partial:state.partial, aspm:state.ac_aspm, background}
}

fn toggle(switch: Switch, on: bool) -> Result<Event, String> {
    let tweak = |report: Result<tweak::TweakReport, String>| report.map(|_| ());
    match (switch, on) {
        (Switch::Unlock, true) => ThisPc.resume()?,
        (Switch::Unlock, false) => logs::auto_unlock().pause(false).map(|_| ())?,
        (Switch::Hibernate, _) => tweak(tweak::tweak_hibernate(if on { "enable" } else { "disable" }, false))?,
        (Switch::Awake, _) => {
            tweak::tweak_idle_guard(if on { "enable" } else { "disable" }, false)?;
            return Ok(read_guard(false));
        }
        (Switch::Sleep, _) => tweak(tweak::tweak_sleep_button(if on { "hide" } else { "show" }, false, false))?,
        (Switch::Gsp, _) => tweak(tweak::tweak_gsp(if on { "enable" } else { "disable" }, false))?,
    }
    let turing = win32::enumerate_nvidia_display_adapters().iter().any(|a| a.arch_family.as_deref() == Some("Turing"));
    let states = pc::switches(turing);
    Ok(Event::Toggled(switch, states))
}

// --- Partitions ------------------------------------------------------------------

/// Runs disk.ps1 with one action. The script comes through stdin, so no file is left behind.
fn disk<V: AsRef<std::ffi::OsStr>>(action: &str, values: &[(&str, V)]) -> Result<serde_json::Value, String> {
    let powershell = win32::trusted_windows_exe(r"WindowsPowerShell\v1.0\powershell.exe").ok_or("powershell.exe not found.")?;
    let mut child = Command::new(powershell)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command"])
        .arg("& ([scriptblock]::Create([Console]::In.ReadToEnd()))")
        .env("GU_DISK_ACTION", action)
        .env("GU_ASSET_FILES", gpu_unlock::model::FIRMWARE_ASSETS.iter().map(|a| a.relative_path).collect::<Vec<_>>().join("|"))
        .envs(values.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("powershell.exe: {e}"))?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(include_bytes!("disk.ps1")).map_err(|e| format!("powershell.exe: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| format!("powershell.exe: {e}"))?;
    read_answer(&String::from_utf8_lossy(&out.stdout))
        .unwrap_or_else(|| Err(format!("PowerShell gave no answer. {}", String::from_utf8_lossy(&out.stderr).trim())))
}

/// The last line that starts with GU-RESULT.
fn read_answer(output: &str) -> Option<Result<serde_json::Value, String>> {
    let answer: serde_json::Value = output.lines().rev().find_map(|l| serde_json::from_str(l.strip_prefix("GU-RESULT ")?).ok())?;
    if answer["ok"] == true {
        return Some(Ok(answer));
    }
    Some(Err(answer["error"].as_str().filter(|e| !e.is_empty()).unwrap_or("Unknown error.").to_string()))
}

fn undo_plan() -> Result<UndoPlan, String> {
    let answer = disk::<&str>("undo-plan", &[])?;
    serde_json::from_value(answer["plan"].clone()).map_err(|e| e.to_string())
}

fn undo(plan: &UndoPlan) -> Result<Lock, String> {
    let pc = pc::look(None);
    remove_all(&mut || uninstall(true), &mut || {
        ThisPc.remember(None);
        let bitlocker = pause(&ThisPc, &pc, 1);
        if plan.action == "delete" {
            disk("undo", &[("GU_DISK_IDENTITY", &plan.identity)])?;
        }
        Ok(bitlocker)
    })
}

/// Everything that can go goes, also if something else stays. Much of that is gone with the partition,
/// so only what is still there after a second look is a problem.
fn remove_all(
    unlock: &mut dyn FnMut() -> Result<Vec<String>, String>,
    partition: &mut dyn FnMut() -> Result<Lock, String>,
) -> Result<Lock, String> {
    let first = unlock()?;
    let bitlocker = partition()?;
    let left = if first.is_empty() { first } else { unlock()? };
    if left.is_empty() { Ok(bitlocker) } else { Err(left.join("\n")) }
}

// --- USB sticks --------------------------------------------------------------------

fn find_sticks(ctx: &Context) -> Vec<Stick> {
    let found = win32::enumerate_usb_targets();
    let folders = [Some(exe_folder()), ctx.files.clone()];
    let mut sticks = Vec::new();
    for target in &found {
        let disk = disks::stick_disk(target, &found);
        let sibling = |label: &str| {
            found.iter().any(|o| o.disk_number.is_some() && o.disk_number == target.disk_number && o.letter != target.letter && o.label == label)
        };
        // The large half of a split stick only holds files, the small one is the stick to update.
        if target.label == "USB_DATA" && sibling("GPU_UNLOCK") {
            continue;
        }
        let root = Path::new(&target.root);
        let prepared = ["EFI\\BOOT\\AdaUnlockDxe.efi", "src\\version.h", "AD102-UNLOCK", "GPU-UNLOCK"].iter().any(|f| root.join(f).exists());
        let mut stick = describe_stick(target, disk.as_ref());
        stick.prepared = prepared && stick.action == StickAction::Copy;
        stick.is_split = target.label == "GPU_UNLOCK" && sibling("USB_DATA")
            && disk.as_ref().is_some_and(|d| d.data_partitions == 2 && d.letters.len() == 2);
        stick.is_own = folders.iter().flatten().any(|f| install::path_is_on_drive_root(f, &target.root)
            || (stick.is_split && disk.as_ref().is_some_and(|d| d.letters.iter().any(|l| install::path_is_on_drive_root(f, l)))));
        if stick.is_split { stick.sibling = disk.as_ref().and_then(|d| d.letters.iter().find(|l| **l != stick.letter).cloned()); }
        sticks.push(stick);
    }
    sticks
}

const GIB: u64 = 1 << 30;

fn describe_stick(target: &UsbTargetInfo, disk: Option<&disks::StickDisk>) -> Stick {
    let size = target.partition_bytes.max(target.total_bytes);
    let action = if target.filesystem.eq_ignore_ascii_case("FAT32") {
        StickAction::Copy
    } else if size > 32 * GIB {
        StickAction::Split
    } else {
        StickAction::Format
    };
    // Splitting deletes the whole disk, so it must be known and hold only this one partition.
    let (bytes, partitions) = match (action, disk) {
        (StickAction::Split, None) => (size, Some("?".to_string())),
        (StickAction::Split, Some(disk)) => (disk.total_bytes, (disk.data_partitions != 1).then(|| disk.letters.join(", "))),
        _ => (size, None),
    };
    Stick {
        letter: target.letter.clone(),
        label: target.label.clone(),
        size_gb: bytes as f64 / GIB as f64,
        action,
        prepared: false,
        is_own: false,
        partitions,
        looks_external: disk.is_some_and(|d| d.looks_external),
        is_split: false,
        sibling: None,
        identity: target.identity.clone(),
        disk_bytes: disk.map_or(0, |d| d.total_bytes),
    }
}

/// The same stick as the one on the page, seen right now.
fn same_stick(shown: &Stick, ctx: &Context) -> Result<Stick, Event> {
    let now = find_sticks(ctx).into_iter().find(|s| s.letter == shown.letter);
    now.filter(|s| s == shown).ok_or_else(|| failed(text(T::StickGone, ctx.lang).into(), ""))
}

fn write_stick(shown: &Stick, older: Option<&'static str>, ctx: &Context, send: &dyn Fn(Event)) -> Result<Event, Event> {
    let stick = same_stick(shown, ctx)?;
    let folder = ctx.files.as_deref().ok_or_else(|| failed("Missing package".into(),"E15"))?;
    release::check_folder(folder,VERSION_TAG).map_err(|e|failed(e,"E15"))?;
    let mut letter = stick.letter.clone();
    let mut confirmed = stick.identity.clone();
    if stick.action == StickAction::Split {
        send(Event::Progress(T::DoCheck, Some(0.05)));
        let source = install::build_usb_manifest(folder, older.and_then(Older::find)).map_err(copy_failed)?;
        if source.iter().map(|f| f.size_bytes).sum::<u64>() + (4 << 20) > GIB {
            return Err(copy_failed("Package too large for the USB boot volume.".into()));
        }
        same_stick(shown, ctx)?;
        send(Event::Progress(T::DoFormat, Some(0.3)));
        let answer = disk("split", &disk_values(&stick)).map_err(copy_failed)?;
        letter = format!("{}:", answer["drive"].as_str().unwrap_or_default());
        // Splitting creates a new partition. Use the one returned by the split operation.
        confirmed = answer["identity"].as_str().unwrap_or_default().to_ascii_lowercase();
        send(Event::Progress(T::DoStick, None));
    }
    let format = stick.action == StickAction::Format;
    let report = install::install_usb(Some(&letter), Some(&confirmed), ctx.files.as_deref(), false, format, true, false, older.and_then(Older::find)).map_err(copy_failed)?;
    if report.ok { Ok(Event::StickDone) } else { Err(copy_failed(report.message)) }
}

fn join_stick(shown: &Stick, ctx: &Context) -> Result<Event, Event> {
    let stick = same_stick(shown, ctx)?;
    disk("join", &disk_values(&stick)).map(|_| Event::StickJoined).map_err(copy_failed)
}

fn disk_values(stick: &Stick) -> [(&'static str, String); 3] {
    [("GU_DISK_DRIVE", stick.letter.trim_end_matches(':').to_string()), ("GU_DISK_BYTES", stick.disk_bytes.to_string()), ("GU_DISK_IDENTITY", stick.identity.clone())]
}

// --- Log and Dashboard ----------------------------------------------------------------

fn log_folder(ctx: &Context) -> Option<PathBuf> {
    let places = [ctx.files.clone(), Some(exe_folder()), sys::downloads()];
    places.into_iter().flatten().find(|p| sys::can_write(p)).map(|p| p.join("Boot-Logs"))
}

fn save_log(ctx: &Context) -> Result<Event, Event> {
    let base = log_folder(ctx).ok_or_else(|| failed("There is no folder for the log.".into(), ""))?;
    let stamp = sys::timestamp();
    std::fs::create_dir_all(&base).map_err(|e| failed(e.to_string(), ""))?;
    let folder = (0..1000).map(|i| base.join(format!("{stamp}-{i}")))
        .find(|p| std::fs::create_dir(p).is_ok()).ok_or_else(|| failed(format!("Cannot create a folder in {}",base.display()),""))?;
    let admin = win32::is_elevated();
    let report = logs::export_boot_logs(&folder, 10, admin, false);
    if !report.ok {
        let _ = std::fs::remove_dir(&folder);
        if !report.message.starts_with("No RUN") { return Err(failed(report.message, "")); }
        // The log may be on the boot partition of Windows, which only an administrator can read.
        return Ok(if admin { Event::LogNone } else { Event::NeedsAdmin(Cmd::SaveLog) });
    }
    bundle_log(&folder, &stamp, &report.exported_files).map_err(|e| failed(e, ""))
}

/// Only files from this export, in the scan order (newest first).
fn bundle_log(folder: &Path, stamp: &str, exported: &[String]) -> Result<Event, String> {
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut paths: Vec<_> = exported.iter().map(PathBuf::from).collect();
    if paths.iter().any(|p| p.parent() != Some(folder) || !name(p).to_ascii_uppercase().starts_with("RUN")) {
        return Err("Unexpected log path.".into());
    }
    let run_count = paths.len();
    let latest_run = paths.first().map(|p| name(p)).unwrap_or_default();
    paths.push(folder.join("BOOT_LOG_INFO.txt"));
    let files = paths.iter().map(|p| Ok((name(p), std::fs::read(p)?))).collect::<std::io::Result<Vec<_>>>().map_err(|e| e.to_string())?;
    let bundle = folder.join(format!("Support_Bundle_{stamp}.zip"));
    std::fs::write(&bundle, zip::pack(&files)).map_err(|e| format!("{}: {e}", bundle.display()))?;
    Ok(Event::LogDone { path: bundle, count: run_count, latest: latest_run })
}

fn open_dashboard(ctx: &Context) -> Event {
    let Some(files) = &ctx.files else { return failed("The Dashboard is missing.".into(), "E15") };
    if !sys::can_start_as_user() {return Event::NotOpened;}
    let script = files.join("tools\\gpu_dashboard.py");
    if !script.is_file() {return failed(format!("{} is missing.",script.display()),"E15");}
    let mut installed = false;
    let Some(python) = find_python(&mut installed) else {
        return if installed {failed(text(T::TkMissing,ctx.lang).into(),"")} else {Event::PythonMissing};
    };
    let Some(process)=sys::start_as_user(&python,&sys::quote(&script.to_string_lossy()),Some(files)) else {return Event::NotOpened};
    match sys::wait(&process,1200) {
        Some(code) if code!=0 => failed(format!("Dashboard exit {code}"),"E15"),
        _ => Event::DashboardOpen,
    }
}

fn find_python(installed:&mut bool) -> Option<PathBuf> {
    gpu_unlock::verify::discover_python_candidates().into_iter().flat_map(|p| {
        let w = if p.ends_with("py.exe") { "pyw.exe" } else { "pythonw.exe" };
        [p.with_file_name(w),p]
    }).filter(|p|gpu_unlock::verify::is_real_executable(p)).find(|python| {
        // A Store alias is a candidate, not proof that an interpreter exists.
        let version = sys::start_as_user(python, "--version", None);
        if version.and_then(|p| sys::wait(&p, 5_000)) != Some(0) { return false; }
        *installed = true;
        let process = sys::start_as_user(python, "-c \"import tkinter\"", None);
        process.is_some_and(|p| sys::wait(&p, 20_000) == Some(0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::sample_pc;
    use std::cell::RefCell;

    #[test]
    fn a_damaged_package_only_counts_without_internet() {
        let damaged = LoadError::Other("damaged".into());
        assert_eq!(load_message(LoadError::NoConnection(12007), Some(&damaged), Lang::En), "damaged");
        assert_eq!(load_message(LoadError::Other("full".into()), Some(&damaged), Lang::En), "full");
        assert!(load_message(LoadError::NoConnection(12007), None, Lang::En).contains("12007"));
    }

    /// Whatever stays, the partition goes too. Only an error before it stops everything.
    #[test]
    fn a_leftover_does_not_stop_the_removal_half_way() {
        let run = |answers: &[Result<&[&str], &str>], partition: Result<Lock, String>| {
            let (mut looks, mut deleted) = (0, 0);
            let result = remove_all(
                &mut || {
                    looks += 1;
                    answers[looks - 1].map(|left| left.iter().map(|s| s.to_string()).collect()).map_err(String::from)
                },
                &mut || {
                    deleted += 1;
                    partition.clone()
                },
            );
            (result, looks, deleted)
        };
        assert_eq!(run(&[Ok(&[])], Ok(Lock::Paused)), (Ok(Lock::Paused), 1, 1));
        assert_eq!(run(&[Ok(&["folder"]), Ok(&[])], Ok(Lock::None)), (Ok(Lock::None), 2, 1));
        assert_eq!(run(&[Ok(&["folder", "task"]), Ok(&["task"])], Ok(Lock::None)), (Err("task".into()), 2, 1));
        assert_eq!(run(&[Err("NVRAM")], Ok(Lock::None)), (Err("NVRAM".into()), 1, 0));
        assert_eq!(run(&[Ok(&["folder"])], Err("drives".into())), (Err("drives".into()), 1, 1));
    }

    /// A partition that is in the way needs its own words, and with two of them never the button that deletes none.
    #[test]
    fn a_setup_that_stops_at_the_partition_says_what_to_do() {
        let of = |message: &str| match setup_failed(message.into(), Lang::En) {
            Event::Failed { message, number, .. } => (message, number),
            _ => panic!("no error"),
        };
        let (text, number) = of("Found 2 internal partitions named GPU_UNLOCK. Please keep only one.");
        assert!(number == "E20" && text.contains("Disk Management") && !text.contains("Remove the unlock"), "{text}");
        let (text, number) = of("Found an internal GPU_UNLOCK partition (x), but it is encrypted with BitLocker.");
        assert!(number == "E20" && text.contains("BitLocker"));
        assert_eq!(of("disk full"), ("disk full".to_string(), "E14"));
    }

    #[derive(Default)]
    struct Mock {
        pc: Pc,
        done: RefCell<Vec<String>>,
        broken: &'static str,
        needs_key: bool,
        letter_stays: bool,
        encrypted: bool,
    }

    impl Mock {
        fn step(&self, name: &str) -> Result<(), String> {
            self.done.borrow_mut().push(name.into());
            match self.broken == name {
                true if name.starts_with("partition") => Err("NO_SHRINK".into()),
                true if self.encrypted => Err("Found an internal GPU_UNLOCK partition (x), but it is encrypted with BitLocker. Turn".into()),
                true => Err(format!("{name} broke")),
                false => Ok(()),
            }
        }
    }

    impl Machine for Mock {
        fn look(&self, files: Option<&Path>) -> Pc {
            let mut pc = self.pc.clone();
            if files.is_none() && pc.status == "reinstall_via_remove_recommended" {
                pc.status = "in_place_ok".into();
            }
            pc
        }
        fn package(&self, _: &Path) -> Result<(), String> {
            if self.broken == "package" { return self.step("package"); }
            assert!(self.done.borrow().iter().all(|s| s == "load"));
            Ok(())
        }
        fn gsp(&self) -> Result<(), String> {
            self.step("gsp")
        }
        fn resume(&self) -> Result<(), String> {
            self.step("resume")
        }
        fn partition(&self, drive: &str) -> Result<bool, String> {
            self.step(&format!("partition {drive}")).map(|()| !self.letter_stays)
        }
        fn check(&self, _: &Path) -> Result<(), String> {
            self.step("check")
        }
        fn remove(&self) -> Result<(), String> {
            self.step("remove")
        }
        fn install(&self, _: &Path, froze: bool) -> Result<Installed, String> {
            self.step(if froze { "install as text" } else { "install" }).map(|()| Installed { by_itself: true, needs_key: self.needs_key })
        }
        fn pause_bitlocker(&self, starts: u32) -> Result<(), String> {
            self.step(&format!("bitlocker {starts}"))
        }
        fn remember(&self, choice: Option<&Choice>) {
            assert_eq!(choice, None);
        }
    }

    fn go(mock: &Mock, drive: Option<&str>, files: Option<&str>) -> (Vec<String>, Event) {
        go_to(mock, drive, files, How::Normal)
    }

    fn go_to(mock: &Mock, drive: Option<&str>, files: Option<&str>, how: How) -> (Vec<String>, Event) {
        let ctx = Context { lang: Lang::De, files: files.map(PathBuf::from), arguments: Vec::new() };
        let mut load = || {
            mock.done.borrow_mut().push("load".into());
            Ok(Some(PathBuf::from("C:/new")))
        };
        let event = set_up(mock, drive, how, &ctx, &|_| (), &mut load).unwrap_or_else(|e| e);
        (mock.done.take(), event)
    }

    fn with(change: impl Fn(&mut Pc)) -> Mock {
        let mut pc = sample_pc();
        change(&mut pc);
        Mock { pc, ..Mock::default() }
    }

    #[test]
    fn incomplete_package_does_not_change_the_pc() {
        let mut mock = with(|p| { p.paused = true; p.cards[0].needs_gsp = true; });
        mock.broken = "package";
        let (done, event) = go(&mock,Some("D"),Some("bad-package"));
        assert_eq!(done, ["package"]);
        assert!(matches!(event, Event::Failed { number:"E15", .. }));
    }

    #[test]
    fn a_new_pc_is_set_up_in_the_right_order() {
        let mut mock = with(|p| p.cards[0].needs_gsp = true);
        let (done, event) = go(&mock, Some("D"), Some("C:/files"));
        assert_eq!(done, ["gsp", "partition D", "check", "install"]);
        assert!(matches!(event, Event::SetupDone { installed: true, by_itself: true, gsp_failed: false, letter_stays: false, needs: None, bitlocker: Lock::None }));

        // The setting for RTX 20 cards can also be made later, so it does not stop the setup.
        mock.broken = "gsp";
        assert!(matches!(go(&mock, Some("D"), Some("C:/files")).1, Event::SetupDone { gsp_failed: true, .. }));
    }

    #[test]
    fn prepare_again_copies_everything_once_more() {
        let again = |mock: &Mock, files| go_to(mock, None, files, How::OnceMore);
        let mock = with(|p| {
            (p.has_partition, p.prepared) = (true, true);
            p.drives.clear();
        });
        // The normal setup sees that only the restart is missing.
        assert!(matches!(go(&mock, None, Some("C:/files")), (done, Event::LookAgain(_)) if done.is_empty()));
        let (done, event) = again(&mock, Some("C:/files"));
        assert_eq!(done, ["check", "install"]);
        assert!(matches!(event, Event::SetupDone { installed: true, by_itself: true, .. }));
        assert_eq!(again(&mock, None).0, ["load", "check", "install"]);
        // The unlock on the PC has this version already, but the menu has not run yet.
        let current = with(|p| (p.has_partition, p.prepared, p.installed, p.status) = (true, true, true, "up_to_date".into()));
        assert_eq!(again(&current, Some("C:/files")).0, ["check", "install"]);
        // A damaged file: the unlock is set up and nothing else is missing (#147).
        let broken = with(|p| (p.has_partition, p.installed, p.status, p.boot, p.damaged) = (true, true, "up_to_date".into(), "FAILED", Some(false)));
        assert_eq!(again(&broken, Some("C:/files")).0, ["check", "install"]);
        // On the boot partition of Windows, which is almost full now. No drive gives up space for it.
        let turing = with(|p| p.prepared = true);
        assert_eq!(again(&turing, Some("C:/files")).0, ["check", "install"]);
    }

    #[test]
    fn an_encrypted_partition_is_explained() {
        let mock = Mock { broken: "check", encrypted: true, ..with(|p| (p.has_partition, p.has_log) = (true, true)) };
        let (_, event) = go(&mock, None, Some("C:/files"));
        assert!(matches!(event, Event::Failed { number: "E20", ref message, .. } if message == text(T::BitLockerPartition, Lang::De)));
        // Known before the first step.
        let (done, event) = go(&with(|p| (p.has_partition, p.encrypted) = (true, true)), None, Some("C:/files"));
        assert!(done.is_empty() && matches!(event, Event::LookAgain(_)));
    }

    #[test]
    fn a_drive_letter_that_stays_is_not_kept_secret() {
        let mock = Mock { letter_stays: true, ..with(|_| ()) };
        assert!(matches!(go(&mock, Some("D"), Some("C:/files")).1, Event::SetupDone { letter_stays: true, .. }));
    }

    #[test]
    fn nothing_changes_if_the_pc_is_different_now() {
        let mock = with(|_| ());
        for drive in [None, Some("E")] {
            let (done, event) = go(&mock, drive, Some("C:/files"));
            assert!(done.is_empty() && matches!(event, Event::DrivesChanged(_)));
        }
        let (done, event) = go(&with(|p| p.uefi = false), Some("D"), Some("C:/files"));
        assert!(done.is_empty() && matches!(event, Event::LookAgain(_)));
    }

    #[test]
    fn the_way_to_the_bios_comes_after_everything_is_prepared() {
        let mut mock = with(|p| (p.key_missing, p.bitlocker, p.has_partition) = (true, true, true));
        mock.needs_key = true;
        let (done, event) = go(&mock, None, Some("C:/files"));
        assert_eq!(done, ["check", "install", "bitlocker 2"]);
        assert!(matches!(event, Event::SetupDone { needs: Some(Topic::SecureBoot), bitlocker: Lock::Paused, .. }));
        // The setup is done anyway, the user only has to write down the key.
        mock.broken = "bitlocker 2";
        assert!(matches!(go(&mock, None, Some("C:/files")).1, Event::SetupDone { bitlocker: Lock::Failed, .. }));

        let mock = with(|p| (p.boot, p.has_partition) = ("CSM_STOPPED", true));
        assert!(matches!(go(&mock, None, Some("C:/files")).1, Event::SetupDone { needs: Some(Topic::Csm), .. }));
    }

    #[test]
    fn an_older_version_is_only_replaced_on_purpose() {
        let mock = with(|p| {
            (p.has_partition, p.installed, p.has_log, p.boot) = (true, true, true, "UNLOCKED");
            p.status = "in_place_ok".into();
            p.older = Some(Choice { version: "v2.6.0".into(), ..Choice::default() });
        });
        let (done, event) = go(&mock, None, Some("C:/files"));
        assert!(done.is_empty() && matches!(event, Event::LookAgain(_)));
        assert_eq!(go_to(&mock, None, Some("C:/files"), How::Newest).0, ["check", "install"]);
    }

    #[test]
    fn an_older_unlock_is_only_removed_after_the_check() {
        let mut mock = with(|p| {
            p.has_partition = true;
            p.paused = true;
            p.status = "reinstall_via_remove_recommended".into();
        });
        // Without the files the version alone says "older". After the download the check knows better.
        assert_eq!(go(&mock, None, None).0, ["load", "resume", "check", "remove", "install"]);
        mock.broken = "check";
        let (done, event) = go(&mock, None, Some("C:/files"));
        assert_eq!(done, ["resume", "check"]);
        assert!(matches!(event, Event::Failed { number: "E14", .. }));
    }

    /// Issue #117: the next try goes without the older driver and without graphics.
    #[test]
    fn after_a_frozen_update_the_menu_only_uses_text() {
        let mock = with(|p| {
            (p.has_partition, p.installed, p.console_gap, p.missed) = (true, true, true, 1);
            p.status = "in_place_ok".into();
        });
        assert_eq!(go(&mock, None, Some("C:/files")).0, ["check", "remove", "install as text"]);
    }

    #[test]
    fn a_pause_ends_without_a_download() {
        let mock = with(|p| {
            p.has_partition = true;
            p.paused = true;
            p.status = "up_to_date".into();
        });
        let (done, event) = go(&mock, None, None);
        assert_eq!(done, ["resume"]);
        assert!(matches!(event, Event::SetupDone { installed: false, .. }));
    }

    #[test]
    fn a_full_drive_is_explained() {
        let mut mock = with(|_| ());
        mock.broken = "partition D";
        let (done, event) = go(&mock, Some("D"), Some("C:/files"));
        assert_eq!(done, ["partition D"]);
        assert!(matches!(event, Event::Failed { number: "E20", hint: Some(T::DriveUntouched), ref message } if message.contains("D:")));
    }

    #[test]
    fn a_stick_is_split_only_if_it_is_the_only_partition() {
        let target = |filesystem: &str, gib: u64| UsbTargetInfo {
            letter: "F:".into(),
            root: "F:\\".into(),
            label: "MUSIK".into(),
            filesystem: filesystem.into(),
            read_only: false,
            total_bytes: gib * GIB - 4096,
            partition_bytes: gib * GIB,
            free_bytes: 0,
            bus_type: 7,
            disk_number: Some(3),
            identity: "disk-3|1|2".into(),
        };
        let disk = |data_partitions| disks::StickDisk { total_bytes: 58 * GIB, data_partitions, letters: vec!["F:".into(), "G:".into()], looks_external: false };
        assert_eq!(describe_stick(&target("FAT32", 29), Some(&disk(2))).action, StickAction::Copy);
        assert_eq!(describe_stick(&target("NTFS", 32), Some(&disk(1))).action, StickAction::Format);
        assert_eq!(describe_stick(&target("RAW/Unformatted", 16), None).action, StickAction::Format);
        let one = describe_stick(&target("exFAT", 57), Some(&disk(1)));
        assert!(one.action == StickAction::Split && one.partitions.is_none() && one.can_write() && one.size_gb == 58.0);
        let two = describe_stick(&target("exFAT", 40), Some(&disk(2)));
        assert!(two.partitions.as_deref() == Some("F:, G:") && !two.can_write());
        assert!(!describe_stick(&target("exFAT", 57), None).can_write());
    }

    #[test]
    fn the_answer_of_the_partition_script_is_read() {
        let good = read_answer("noise\r\nGU-RESULT {\"ok\":true,\"drive\":\"G\"}\r\n").unwrap().unwrap();
        assert_eq!(good["drive"], "G");
        assert_eq!(read_answer("GU-RESULT {\"ok\":false,\"error\":\"L\\u00e4uft nicht\"}").unwrap().unwrap_err(), "Läuft nicht");
        assert_eq!(read_answer("GU-RESULT {\"ok\":false,\"error\":\"\"}").unwrap().unwrap_err(), "Unknown error.");
        assert!(read_answer("something else").is_none());
        // Only a word that means nothing. The real actions are tested with stand-ins in tests/Run-WindowsHostTests.ps1.
        assert_eq!(disk::<&str>("nonsense", &[]).unwrap_err(), "Unexpected action.");
    }

    #[test]
    fn the_log_bundle_excludes_unrelated_text_files() {
        let folder = std::env::temp_dir().join(format!("gu-log-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (name, content) in [("RUN0002.TXT", "two"), ("RUN0001.TXT", "one"), ("BOOT_LOG_INFO.txt", "info"), ("old.zip", "x")] {
            std::fs::write(folder.join(name), content).unwrap();
        }
        // Only files exported by this run count toward (count, latest); stale prior files stay out of the count.
        let exported = vec![folder.join("RUN0001.TXT").to_string_lossy().into_owned()];
        let Ok(Event::LogDone { path, count, latest }) = bundle_log(&folder, "20261222-120000", &exported) else { panic!() };
        assert_eq!((count, latest.as_str()), (1, "RUN0001.TXT"));
        assert!(path.ends_with("Support_Bundle_20261222-120000.zip"));
        let target = folder.join("out");
        zip::unpack(&std::fs::read(&path).unwrap(), &target).unwrap();
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 2);
        assert!(!target.join("RUN0002.TXT").exists());
        // The newest one by its time, not by its number: the numbers start again on a new stick.
        let exported: Vec<_> = ["RUN0001.TXT", "RUN0002.TXT"].map(|n| folder.join(n).to_string_lossy().into_owned()).into();
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&exported[1]).unwrap().set_modified(hour_ago).unwrap();
        let Ok(Event::LogDone { count, latest, .. }) = bundle_log(&folder, "20261222-120001", &exported) else { panic!() };
        assert_eq!((count, latest.as_str()), (2, "RUN0001.TXT"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_report_is_about_the_version_that_did_not_work() {
        // The version, the number and if it says "unlocked".
        let of = |change: &dyn Fn(&mut Pc), page: Option<&str>, measured, logs: &[logs::RunLogCandidate], found: Option<&str>| {
            let mut pc = sample_pc();
            pc.version = "v3.0.1".into();
            change(&mut pc);
            let a = about(&pc, page.is_some(), page, measured, None, logs, found);
            (a.version, a.why, a.unlocked)
        };
        let is = |version: &str, why: &str, unlocked| (version.to_string(), why.to_string(), unlocked);
        let boot = |code: &'static str, number: &'static str| move |pc: &mut Pc| (pc.boot, pc.boot_number) = (code, number);
        // The user went back from 3.0.2 to 2.6.
        let back = |code: &'static str, number: &'static str| {
            move |pc: &mut Pc| {
                boot(code, number)(pc);
                pc.version = "v2.6.0".into();
                pc.older = Some(Choice { version: "v2.6.0".into(), instead_of: "v3.0.2".into(), reported: false });
            }
        };
        let log = |version: &str, now| logs::RunLogCandidate { version: Some(version.into()), from_current_boot: now, ..Default::default() };

        // 2.6 has unlocked the card, so it is about 3.0.2. That one never did, whatever this start says.
        for state in [back("UNLOCKED", ""), back("UNLOCKED_BEFORE_SLEEP", "E13")] {
            assert_eq!(of(&state, None, None, &[log("v2.6.0", true)], None), is("v3.0.2", "", false));
        }
        assert_eq!(of(&back("UNKNOWN", "E12"), None, Some(true), &[], None), is("v3.0.2", "", false));
        // 2.6 itself did not work, so it is about that one.
        for (code, number) in [("FAILED", "E02"), ("AUTO_DISABLED", "E08"), ("SKIPPED_ONCE", "E05"), ("FAST_BOOT", "E10"), ("UNKNOWN", "E12")] {
            assert_eq!(of(&back(code, number), None, None, &[log("v3.0.2", false)], Some("v3.0.2")), is("v2.6.0", number, false));
        }
        assert_eq!(of(&back("UNLOCKED", ""), None, Some(false), &[], None), is("v2.6.0", "E11", false));
        // 3.0.2 has worked here before, so there is nothing to say about it.
        assert_eq!(of(&|pc| (back("UNLOCKED", "")(pc), pc.instead_ran = true).1, None, None, &[], None), is("v2.6.0", "", true));

        // The speed test knows better than the log.
        assert_eq!(of(&boot("UNLOCKED", ""), None, None, &[], None), is("v3.0.1", "", true));
        assert_eq!(of(&boot("UNLOCKED", ""), None, Some(false), &[], None), is("v3.0.1", "E11", false));
        assert_eq!(of(&boot("FAILED", "E02"), None, Some(false), &[], None), is("v3.0.1", "E02", false));
        // The number stays the one that the page shows.
        assert_eq!(of(&boot("UNLOCKED_BEFORE_SLEEP", "E13"), None, Some(false), &[], None), is("v3.0.1", "E13", false));
        let mut slept = sample_pc();
        boot("UNLOCKED_BEFORE_SLEEP", "E13")(&mut slept);
        assert!(about(&slept, false, None, Some(false), None, &[], None).measured && !about(&slept, false, None, None, None, &[], None).measured);
        // Boot state and speed stay attached to the version they describe, never to a setup failure, rollback or stale E17.
        let mut slow = sample_pc();
        boot("UNLOCKED", "")(&mut slow);
        let e11 = about(&slow, false, None, Some(false), Some("31.4 TFLOPS, 50%, stock"), &[], None);
        assert_eq!((e11.why.as_str(), e11.boot.as_str(), e11.speed.as_str()), ("E11", "UNLOCKED", "31.4 TFLOPS, 50%, stock"));
        let setup_fail = about(&slow, true, Some("E14"), Some(false), Some("31.4 TFLOPS"), &[], None);
        assert!(setup_fail.boot.is_empty() && setup_fail.speed.is_empty());
        let mut rolled_back = sample_pc();
        back("UNLOCKED", "")(&mut rolled_back);
        let rb = about(&rolled_back, false, None, None, Some("31.4 TFLOPS"), &[], None);
        assert!(rb.boot.is_empty() && rb.speed.is_empty());
        // A setup that failed in Windows is always one of this version.
        assert_eq!(of(&back("UNLOCKED", ""), Some("E14"), None, &[], None), is(VERSION_TAG, "E14", false));
        // The menu of this version did not open.
        assert_eq!(of(&|pc| (boot("MENU_NOT_STARTED", "E17")(pc), pc.missed = 1).1, None, None, &[], Some("v2.6.0")), is(VERSION_TAG, "E17", false));
        // The menu of the update did not open. What the older driver did at this start says nothing about this version.
        let missed = |code: &'static str, number: &'static str| move |pc: &mut Pc| (boot(code, number)(pc), pc.missed = 1).1;
        let driver = |version: &str, now| logs::RunLogCandidate { internal: true, dxe_run: true, ..log(version, now) };
        let mut stale_e17 = sample_pc();
        missed("UNLOCKED", "")(&mut stale_e17);
        let e17 = about(&stale_e17, false, None, Some(false), Some("31.4 TFLOPS"), &[driver("v3.0.1", true)], Some("v3.0.1"));
        assert!(e17.boot.is_empty() && e17.speed.is_empty());
        for (code, number, measured) in [("UNLOCKED", "", None), ("UNLOCKED", "", Some(false)), ("UNLOCKED", "", Some(true)), ("FAILED", "E02", None), ("AUTO_DISABLED", "E08", None)] {
            assert_eq!(of(&missed(code, number), None, measured, &[driver("v3.0.1", true)], Some("v3.0.1")), is(VERSION_TAG, "E17", false), "{code}");
        }
        // Its own driver has run at this start, although the file of the setup is still there.
        assert_eq!(of(&missed("FAILED", "E02"), None, None, &[driver(gpu_unlock::model::FIRMWARE_TAG, true)], None), is(VERSION_TAG, "E02", false));
        assert_eq!(of(&missed("UNLOCKED", ""), None, None, &[driver(gpu_unlock::model::FIRMWARE_TAG, true)], None), is(VERSION_TAG, "", true));
        // Not at this start, or only on a stick.
        for other in [driver(VERSION_TAG, false), log(VERSION_TAG, true)] {
            assert_eq!(of(&missed("UNLOCKED", ""), None, None, &[other], None), is(VERSION_TAG, "E17", false));
        }
        // The log of this start knows best, for example from a stick. An old log only counts if nothing else is known.
        let logs = [log("v3.0.0", true), log("v2.5.0", false)];
        assert_eq!(of(&boot("FAILED", "E02"), None, None, &logs, None).0, "v3.0.0");
        assert_eq!(of(&boot("UNKNOWN", "E12"), None, None, &logs[1..], Some("v2.5.0")).0, "v3.0.1");
        let nothing = |pc: &mut Pc| pc.version = String::new();
        assert_eq!(of(&nothing, None, None, &logs[1..], Some("v2.5.0")).0, "v2.5.0");
        assert_eq!(of(&nothing, None, None, &[], None).0, VERSION_TAG);
    }

    /// Looks for Python, for sticks and at the extra partition of this PC. Only reads.
    #[test]
    #[ignore]
    fn this_pc() {
        let ctx = Context { lang: Lang::De, files: None, arguments: Vec::new() };
        println!("{:?}\n{:#?}\n{:?}", find_python(&mut false), find_sticks(&ctx), undo_plan());
        let logs = logs::scan_run_logs(&win32::get_s3_capabilities()).logs;
        println!("{:#?}", logs.iter().take(8).map(|l| (&l.name, &l.version, &l.cards, l.internal, l.unlock_ok)).collect::<Vec<_>>());
        println!("{}", share(&crate::app::tests::speed(245.0, "UNLOCKED"), Some(149.0)).body.chars().take(900).collect::<String>());
    }
}
