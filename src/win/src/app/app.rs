//! The state of the window: what a click or a message changes. What it shows is in view.rs.
//! No system calls here, so the tests can click through it.
use crate::plan::{is_newer, make_plan, Offer, Pc, Plan, Step, Switch, Topic};
use crate::report::Report;
use crate::texts::{text, Lang, T};
use gpu_unlock::gpu_speed::SpeedReport;
use gpu_unlock::model::VERSION_TAG;
use gpu_unlock::older::VERSIONS;
use std::path::PathBuf;

/// A newer or equal release on GitHub.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub tag: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickAction {
    Copy,
    Format,
    Split,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stick {
    pub letter: String,
    pub label: String,
    pub size_gb: f64,
    pub action: StickAction,
    /// It already has an older or the same version of the unlock.
    pub prepared: bool,
    /// The program itself runs from it.
    pub is_own: bool,
    /// More than one partition with data, so it is never erased. The text names them.
    pub partitions: Option<String>,
    pub looks_external: bool,
    /// Made by this program: a small partition for the start and a large one for files.
    pub is_split: bool,
    pub sibling: Option<String>,
    /// The partition and the size of the disk that were shown. Checked again right before a change.
    pub identity: String,
    pub disk_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
pub struct UndoPlan {
    /// none, keep or delete
    pub action: String,
    /// many, strange or foreign
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub size_mb: u64,
    /// The drive that gets the space back.
    #[serde(default)]
    pub grow: String,
    #[serde(default)]
    pub identity: String,
}

/// What happened to BitLocker, so that Windows does not ask for its key at the next start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    None,
    Paused,
    Unknown,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Setup,
    /// The setup once more, and then the restart without another question.
    Again,
    /// The setup once more, although only the restart seems to be missing.
    Prepare,
    /// From an older version that was chosen to the newest one.
    Newest,
    Measure,
    Share,
    Report,
    ReportPage,
    /// The list of older versions.
    Older,
    /// The version, and if a problem is reported at the same time.
    OlderPc(&'static str, bool),
    /// None is the newest one.
    OlderStick(Option<&'static str>),
    Dashboard,
    Stick,
    PickStick(usize),
    WriteStick,
    JoinStick,
    JoinStickNow,
    SaveLog,
    ShowLog,
    Bios(Topic),
    /// Keep Secure Boot and add my key.
    Key,
    BiosNow,
    Undo,
    UndoNow,
    Toggle(Switch, bool),
    /// Keep the card awake, and restart if that has worked.
    AwakeRestart,
    Restart,
    RestartToStick,
    Drives,
    PickDrive(String),
    Load,
    Update,
    /// The same again after a download that failed.
    Retry,
    Language(Lang),
    Link(String),
    Back,
}

impl Cmd {
    /// The word after `--do` when the program starts itself again as administrator.
    pub fn word(&self) -> Option<String> {
        Some(match self {
            Cmd::Setup => "setup".into(),
            Cmd::Again => "again".into(),
            Cmd::Prepare => "prepare".into(),
            Cmd::Report => "report".into(),
            Cmd::Share => "share".into(),
            Cmd::Newest => "newest".into(),
            Cmd::OlderPc(tag, false) => format!("older-pc-{tag}"),
            Cmd::OlderPc(tag, true) => format!("older-report-{tag}"),
            Cmd::OlderStick(Some(tag)) => format!("older-stick-{tag}"),
            Cmd::Stick => "stick".into(),
            Cmd::AwakeRestart => "awake-restart".into(),
            Cmd::Undo => "undo".into(),
            Cmd::SaveLog => "log".into(),
            Cmd::Update => "update".into(),
            Cmd::Dashboard => "dashboard".into(),
            Cmd::BiosNow => "bios".into(),
            Cmd::Toggle(s, on) => format!("{}-{}", s.name(), if *on { "on" } else { "off" }),
            _ => return None,
        })
    }

    pub fn from_word(word: &str) -> Option<Cmd> {
        let fixed = [Cmd::Setup, Cmd::Again, Cmd::Prepare, Cmd::Newest, Cmd::Report, Cmd::Share, Cmd::Stick, Cmd::Undo, Cmd::SaveLog, Cmd::Update, Cmd::Dashboard, Cmd::BiosNow, Cmd::AwakeRestart];
        let toggles = Switch::ALL.iter().flat_map(|&s| [Cmd::Toggle(s, true), Cmd::Toggle(s, false)]);
        let older = VERSIONS.iter().flat_map(|v| {
            let on_pc = [false, true].map(|report| v.on_pc.then_some(Cmd::OlderPc(v.tag, report)));
            on_pc.into_iter().flatten().chain([Cmd::OlderStick(Some(v.tag))])
        });
        fixed.into_iter().chain(toggles).chain(older).find(|c| c.word().as_deref() == Some(word))
    }

    /// These change something on the PC. SaveLog only needs it if the log is on a protected partition.
    fn needs_admin(&self) -> bool {
        use Cmd::*;
        matches!(self, Setup | Again | Prepare | Newest | Stick | OlderPc(..) | OlderStick(_) | Undo | BiosNow | Toggle(..) | AwakeRestart)
    }

    fn needs_files(&self) -> bool {
        matches!(self, Cmd::Stick | Cmd::Dashboard | Cmd::OlderPc(..) | Cmd::OlderStick(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Normal,
    /// Even if the user went back to an older version.
    Newest,
    /// Even if everything is prepared already.
    OnceMore,
}

/// Work that runs in the background.
#[derive(Debug, Clone, PartialEq)]
pub enum Job {
    ReadGuard,
    LookAtPc,
    LookForRelease,
    Setup { drive: Option<String>, release: Option<Release>, how: How },
    Older { tag: &'static str, report: bool },
    /// `message` and `number` are what the setup said, if it did not work in Windows already.
    /// `measured`: what the speed test says about the card, if there was one.
    /// `speed`: compact measured readout for the report header (`refs #102`).
    Report { message: Option<String>, number: Option<&'static str>, measured: Option<bool>, speed: Option<String> },
    Share { speed: SpeedReport, before: Option<f64> },
    Measure,
    Dashboard,
    Sticks,
    /// With this older version, or None for the newest one.
    WriteStick(Stick, Option<&'static str>),
    JoinStick(Stick),
    SaveLog,
    UndoPlan,
    Undo(UndoPlan),
    Toggle(Switch, bool),
    /// Get the files. If the release is newer, its program takes over and goes on with the word `then`.
    Load { release: Option<Release>, then: Option<String> },
    /// `pause`: BitLocker first, so that Windows does not ask for its key afterwards.
    BiosNow { pause: bool },
}

impl Job {
    /// The window must not be closed in the middle of these.
    pub fn is_critical(&self) -> bool {
        use Job::*;
        matches!(self, Setup { .. } | Older { .. } | WriteStick(..) | JoinStick(_) | Undo(_) | Toggle(..))
    }
}

/// What the window has to do after a click or after a message from the background.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    Run(Job),
    /// Start again as administrator and go on there with this word.
    Elevate(String),
    Open(String),
    /// Copies the text of a report and opens the page where it belongs.
    CopyAndOpen(Report),
    ShowFile(PathBuf),
    Restart { to_stick: bool },
    Close,
}

/// Messages from the background.
#[derive(Debug, Clone)]
pub enum Event {
    Guard { active: bool, partial: bool, aspm: Option<u32>, background: bool },
    Pc(Box<Pc>),
    Release(Option<Release>),
    Progress(T, Option<f32>),
    /// `needs`: this must be changed in the BIOS, then it goes on by itself.
    /// `letter_stays`: Windows did not take the drive letter from the new partition.
    SetupDone { installed: bool, by_itself: bool, needs: Option<Topic>, gsp_failed: bool, letter_stays: bool, bitlocker: Lock },
    OlderDone { tag: &'static str, report: Option<Report>, bitlocker: Lock },
    Report(Report),
    /// The plan is a different one with administrator rights, so the start page shows it.
    LookAgain(Box<Pc>),
    DrivesChanged(Box<Pc>),
    Speed(SpeedReport),
    Sticks(Vec<Stick>),
    StickDone,
    StickJoined,
    LogDone { path: PathBuf, count: usize, latest: String },
    LogNone,
    NeedsAdmin(Cmd),
    UndoPlan(UndoPlan),
    UndoDone(Lock),
    Toggled(Switch, Vec<(Switch, bool)>),
    Loaded(PathBuf),
    /// The setup has downloaded the files and goes on.
    Files(PathBuf),
    /// Another window has taken over.
    Leave,
    DashboardOpen,
    /// Windows did not let the program start it without administrator rights.
    NotOpened,
    PythonMissing,
    BiosFailed,
    PauseFailed,
    RestartFailed,
    Failed { message: String, number: &'static str, hint: Option<T> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Start,
    Working(T, Option<T>, Option<f32>),
    /// The unlock is on again after a pause.
    SwitchedOn,
    SetupDone { by_itself: bool, gsp_failed: bool, bitlocker: Lock },
    /// Also the page after a report. `older` is the version that starts from now on.
    Report { report: Report, is_result: bool, older: Option<&'static str>, bitlocker: Lock },
    OlderDone(&'static str, Lock),
    Older,
    Drives,
    Sticks(Vec<Stick>),
    Stick(Stick),
    JoinStick(Stick),
    StickDone,
    StickJoined,
    /// `prepared`: the setup is done and goes on by itself after the BIOS.
    Bios { topic: Topic, prepared: bool, bitlocker: Lock },
    /// `on_stick`: the file with my key is on the stick and not on this PC.
    Key { bitlocker: Lock, on_stick: bool },
    /// BitLocker could not be paused, so the user has to write down its key.
    PauseFailed,
    Log { path: PathBuf, count: usize, latest: String },
    LogNone,
    Undo(UndoPlan),
    UndoDone(Lock),
    NeedFiles(Cmd),
    PythonMissing,
    Failed { message: String, number: &'static str, hint: Option<T> },
}

pub struct App {
    pub lang: Lang,
    pub admin: bool,
    pub page: Page,
    pub pc: Option<Pc>,
    /// The folder with the files of this version, if there is one.
    pub files: Option<PathBuf>,
    pub release: Option<Release>,
    /// GitHub has answered.
    pub asked: bool,
    pub speed: Option<SpeedReport>,
    /// The drive that the user has seen on the start page.
    pub drive: Option<String>,
    pub note: Option<T>,
    /// Goes on with this as soon as the PC is checked.
    pub pending: Option<Cmd>,
    /// A click on this page is still being worked on.
    waiting: bool,
    /// The green button has tried to keep the card awake, and it only worked in part. A second try would not help.
    pub(crate) awake_tried: bool,
    /// The older version for the stick.
    pub stick_version: Option<&'static str>,
    /// The restart follows right after the setup.
    restart_after: bool,
    /// The report is about a measured result.
    sharing: bool,
    /// The report about the result follows right after the test.
    share_after: bool,
    /// The user knows that Windows may ask for the key of the drive.
    knows_key: bool,
    /// The last click that can need a download, and the page it was on.
    pub(crate) tried: Option<(Page, Cmd)>,
}

impl App {
    pub fn new(lang: Lang, admin: bool, files: Option<PathBuf>) -> App {
        App {
            lang,
            admin,
            files,
            page: Page::Working(T::Checking, None, None),
            pc: None,
            release: None,
            asked: false,
            speed: None,
            drive: None,
            note: None,
            pending: None,
            waiting: false,
            awake_tried: false,
            stick_version: None,
            restart_after: false,
            sharing: false,
            share_after: false,
            knows_key: false,
            tried: None,
        }
    }

    fn working(&mut self, head: T, why: Option<T>, job: Job) -> Action {
        self.page = Page::Working(head, why, None);
        Action::Run(job)
    }

    pub fn plan(&self) -> Option<Plan> {
        self.pc.as_ref().map(make_plan)
    }

    /// The plan for the newest version, if an older one was chosen.
    fn newest_plan(&self) -> Option<Plan> {
        self.pc.as_ref().map(|pc| make_plan(&Pc { older: None, ..pc.clone() }))
    }

    /// BitLocker pauses right before the restart into the BIOS.
    fn lock_ahead(&self) -> Lock {
        if self.pc.as_ref().is_some_and(|p| p.lock_unknown) { Lock::Unknown }
        else if self.pc.as_ref().is_some_and(|p| p.bitlocker) { Lock::Paused } else { Lock::None }
    }

    /// How another program goes on with this work.
    pub fn word_for(&self, job: &Job) -> Option<String> {
        match job {
            Job::Setup { how: How::Newest, .. } => Cmd::Newest.word(),
            Job::Setup { how: How::OnceMore, .. } => Cmd::Prepare.word(),
            Job::Setup { .. } if self.restart_after => Cmd::Again.word(),
            Job::Setup { .. } => Cmd::Setup.word(),
            Job::Load { then, .. } => then.clone(),
            _ => None,
        }
    }

    fn is_busy(&self) -> bool {
        self.waiting || matches!(self.page, Page::Working(..))
    }

    /// Only a release that is newer than this program.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| is_newer(VERSION_TAG, &r.tag))
    }

    pub fn chosen_drive(&self) -> Option<String> {
        let drives = &self.pc.as_ref()?.drives;
        let chosen = drives.iter().find(|d| Some(&d.letter) == self.drive.as_ref());
        chosen.or(drives.first()).map(|d| d.letter.clone())
    }

    /// The setup may only shrink a drive that the user has seen on the start page.
    fn drive_was_shown(&self) -> bool {
        let plan = if self.pending == Some(Cmd::Newest) { self.newest_plan() } else { self.plan() };
        let needed = plan.is_some_and(|p| p.steps.contains(&Step::Partition));
        !needed || self.drive.is_some() && self.chosen_drive() == self.drive
    }

    /// What a second start of this program has to know: the language, the chosen drive and the measured speed.
    pub fn arguments(&self, word: Option<&str>) -> Vec<String> {
        let mut args = vec!["--lang".to_string(), self.lang.code().into()];
        args.extend(word.iter().flat_map(|w| ["--do".to_string(), w.to_string()]));
        args.extend(self.chosen_drive().iter().flat_map(|d| ["--drive".to_string(), d.clone()]));
        // Without it the new window believes the log again, although the card runs at stock speed (#105).
        let speed = self.speed.as_ref().filter(|s| s.unlocked().is_some()).and_then(|s| serde_json::to_string(s).ok());
        args.extend(speed.into_iter().flat_map(|s| ["--speed".to_string(), s]));
        args
    }

    pub fn press(&mut self, cmd: Cmd) -> Action {
        // Nothing may be started twice.
        if self.is_busy() && !matches!(cmd, Cmd::Language(_) | Cmd::Link(_)) {
            return Action::None;
        }
        self.note = None;
        if matches!(cmd, Cmd::Setup | Cmd::Again | Cmd::Prepare | Cmd::Newest | Cmd::Load | Cmd::Update) {
            self.tried = Some((self.page.clone(), cmd.clone()));
        }
        // Without a log only the boot entries and the partition can say why the menu did not open.
        // And without the version and the log a report about an RTX 20 card says nothing.
        // The page of a failed job is not among them: its message would be lost.
        let can_ask = matches!(self.page, Page::Start | Page::LogNone | Page::Log { .. });
        let protected = can_ask && self.pc.as_ref().is_some_and(|p| match cmd {
            Cmd::Report => {
                p.cards.iter().any(|c| c.supported)
                    && (p.out_of_sight
                        || ((p.installed || p.has_partition)
                            && (p.missed > 0 || matches!(p.boot, "FAST_BOOT" | "UNKNOWN" | "UNLOCKED_BEFORE_SLEEP"))))
            }
            Cmd::Share => p.out_of_sight,
            _ => false,
        });
        if (cmd.needs_admin() || protected) && !self.admin {
            self.page = Page::Working(T::AskWindows, None, None);
            return Action::Elevate(cmd.word().unwrap_or_default());
        }
        if cmd.needs_files() && self.files.is_none() {
            self.page = Page::NeedFiles(cmd);
            return Action::None;
        }
        match cmd {
            Cmd::Setup | Cmd::Again | Cmd::Prepare | Cmd::Newest => {
                self.restart_after = cmd == Cmd::Again;
                let (how, plan) = match cmd {
                    Cmd::Newest => (How::Newest, self.newest_plan()),
                    // What is prepared already has its place, so it never needs a drive.
                    Cmd::Prepare => (How::OnceMore, None),
                    _ => (How::Normal, self.plan()),
                };
                let drive = plan.filter(|p| p.steps.contains(&Step::Partition)).and_then(|_| self.chosen_drive());
                self.working(T::Working, None, Job::Setup { drive, release: self.release.clone(), how })
            }
            Cmd::Retry => match self.tried.clone() {
                Some((page, cmd)) => {
                    self.page = page;
                    self.press(cmd)
                }
                None => Action::None,
            },
            Cmd::Measure => {
                self.share_after = false;
                self.working(T::Measuring, Some(T::MeasuringWhy), Job::Measure)
            }
            Cmd::Share => match self.speed.clone() {
                Some(speed) => {
                    self.sharing = true;
                    let before = self.pc.as_ref().and_then(|p| p.before);
                    self.working(T::DoReport, None, Job::Share { speed, before })
                }
                // Nothing is measured yet.
                None => {
                    self.share_after = true;
                    self.working(T::Measuring, Some(T::MeasuringWhy), Job::Measure)
                }
            },
            Cmd::Report => {
                self.sharing = false;
                let (message, number) = match &self.page {
                    Page::Failed { message, number, .. } => (Some(message.clone()), Some(*number)),
                    _ => (None, None),
                };
                let measured = self.speed.as_ref().and_then(|s| s.unlocked());
                let speed = self.speed.as_ref().and_then(crate::report::speed_summary);
                self.working(T::DoReport, None, Job::Report { message, number, measured, speed })
            }
            Cmd::ReportPage => match &self.page {
                Page::Report { report, .. } => Action::CopyAndOpen(report.clone()),
                _ => Action::None,
            },
            Cmd::Older => {
                self.page = Page::Older;
                Action::None
            }
            Cmd::OlderPc(tag, report) => self.working(T::DoOlder, None, Job::Older { tag, report }),
            Cmd::Dashboard => {
                self.waiting = true;
                Action::Run(Job::Dashboard)
            }
            Cmd::Stick | Cmd::OlderStick(_) => {
                self.stick_version = if let Cmd::OlderStick(tag) = cmd { tag } else { None };
                self.page = Page::Sticks(Vec::new());
                Action::Run(Job::Sticks)
            }
            Cmd::PickStick(i) => {
                let Page::Sticks(list) = &self.page else { return Action::None };
                let Some(stick) = list.get(i).cloned() else { return Action::None };
                // Nothing is deleted, so there is nothing to ask.
                let go_on = stick.action == StickAction::Copy && stick.can_write() && !stick.is_split;
                self.page = Page::Stick(stick);
                if go_on { self.press(Cmd::WriteStick) } else { Action::None }
            }
            Cmd::WriteStick => match self.page.clone() {
                Page::Stick(stick) if stick.can_write() => {
                    let head = if stick.action == StickAction::Copy { T::DoStick } else { T::DoFormat };
                    self.working(head, None, Job::WriteStick(stick, self.stick_version))
                }
                _ => Action::None,
            },
            Cmd::JoinStick => {
                if let Page::Stick(stick) = &self.page {
                    self.page = Page::JoinStick(stick.clone());
                }
                Action::None
            }
            Cmd::JoinStickNow => match self.page.clone() {
                Page::JoinStick(stick) if stick.is_split && !stick.is_own => {
                    self.working(T::DoFormat, None, Job::JoinStick(stick))
                }
                _ => Action::None,
            },
            Cmd::SaveLog => self.working(T::DoLog, None, Job::SaveLog),
            Cmd::ShowLog => match &self.page {
                Page::Log { path, .. } => Action::ShowFile(path.clone()),
                _ => Action::None,
            },
            Cmd::Bios(topic) => {
                // BitLocker is paused already if everything went well, otherwise it still has to be.
                let prepared = self.pc.as_ref().is_some_and(|p| p.prepared && !p.bitlocker);
                self.page = Page::Bios { topic, prepared, bitlocker: self.lock_ahead() };
                Action::None
            }
            Cmd::Key => {
                self.page = match self.page {
                    Page::Bios { bitlocker, .. } => Page::Key { bitlocker, on_stick: false },
                    Page::StickDone => Page::Key { bitlocker: self.lock_ahead(), on_stick: true },
                    _ => return Action::None,
                };
                Action::None
            }
            Cmd::BiosNow => {
                // After the setup it is paused already.
                let done = matches!(self.page, Page::Bios { prepared: true, .. } | Page::Key { on_stick: false, .. });
                let pause = !done && !self.knows_key && self.pc.as_ref().is_some_and(|p| p.bitlocker);
                self.working(T::ToBios, None, Job::BiosNow { pause })
            }
            Cmd::Undo => self.working(T::Checking, None, Job::UndoPlan),
            Cmd::UndoNow => match self.page.clone() {
                Page::Undo(plan) => self.working(T::DoUndo, None, Job::Undo(plan)),
                _ => Action::None,
            },
            Cmd::Toggle(switch, on) => {
                let known = self.pc.as_ref().is_some_and(|p| p.switches.iter().any(|(s, _)| *s == switch));
                self.waiting = known;
                self.restart_after = false;
                if known { Action::Run(Job::Toggle(switch, on)) } else { Action::None }
            }
            Cmd::AwakeRestart => {
                let action = self.press(Cmd::Toggle(Switch::Awake, true));
                self.restart_after = action != Action::None;
                action
            }
            Cmd::Restart => Action::Restart { to_stick: false },
            Cmd::RestartToStick => Action::Restart { to_stick: true },
            Cmd::Drives => {
                self.page = Page::Drives;
                Action::None
            }
            Cmd::PickDrive(letter) => {
                self.drive = Some(letter);
                self.page = Page::Start;
                Action::None
            }
            Cmd::Load => match self.page.clone() {
                Page::NeedFiles(cmd) => {
                    let then = cmd.word();
                    self.pending = Some(cmd);
                    self.working(T::Working, None, Job::Load { release: self.release.clone(), then })
                }
                _ => Action::None,
            },
            Cmd::Update => {
                self.pending=None;
                let release = self.newer().cloned();
                self.working(T::Working, None, Job::Load { release, then: None })
            }
            Cmd::Language(lang) => {
                self.lang = lang;
                Action::None
            }
            Cmd::Link(url) => Action::Open(url),
            Cmd::Back => match &self.page {
                Page::Stick(_) => self.press(self.stick_version.map_or(Cmd::Stick, |tag| Cmd::OlderStick(Some(tag)))),
                Page::Sticks(_) if self.stick_version.is_some() => self.press(Cmd::Older),
                Page::Key { on_stick: true, .. } => {
                    self.page = Page::StickDone;
                    Action::None
                }
                Page::Key { bitlocker, .. } => {
                    self.page = Page::Bios { topic: Topic::SecureBoot, prepared: true, bitlocker: *bitlocker };
                    Action::None
                }
                Page::JoinStick(stick) => {
                    self.page = Page::Stick(stick.clone());
                    Action::None
                }
                Page::Start => Action::None,
                // The state of the PC may be a different one now.
                Page::SetupDone { .. } | Page::SwitchedOn | Page::Bios { prepared: true, .. } | Page::Report { is_result: false, .. }
                | Page::OlderDone(..) | Page::UndoDone(_) | Page::Failed { .. } => {
                    self.speed = None;
                    self.working(T::Checking, None, Job::LookAtPc)
                }
                _ => {
                    self.page = Page::Start;
                    Action::None
                }
            },
        }
    }

    pub fn can_read_guard(&self) -> bool {
        !self.waiting && matches!(self.page, Page::Start) && self.pc.as_ref().is_some_and(|p|
            p.guard_partial || p.switches.contains(&(Switch::Awake,true)))
    }

    pub fn receive(&mut self, event: Event) -> Action {
        // Background reads must never complete an unrelated job.
        if !matches!(event, Event::Release(_) | Event::Sticks(_) | Event::Guard {background:true,..}) {
            self.waiting = false;
        }
        match event {
            Event::Pc(pc) => {
                self.pc = Some(*pc);
                self.page = Page::Start;
                let setup = matches!(self.pending, Some(Cmd::Setup | Cmd::Again | Cmd::Newest));
                // An RTX 20 card can be set up already. Only as administrator the program sees that.
                if self.pending == Some(Cmd::Setup) && self.plan().is_some_and(|p| p.offer == Offer::Done) {
                    self.pending = None;
                }
                if setup && !self.drive_was_shown() {
                    self.pending = None;
                    self.note = Some(T::DrivesChanged);
                }
                if let Some(cmd) = self.pending.take() {
                    return self.press(cmd);
                }
            }
            Event::Files(folder) => self.files = Some(folder),
            Event::LookAgain(pc) => {
                self.pc = Some(*pc);
                self.page = Page::Start;
            }
            Event::DrivesChanged(pc) => {
                self.pc = Some(*pc);
                self.page = Page::Start;
                self.note = Some(T::DrivesChanged);
            }
            Event::Release(release) => {
                self.release = release;
                self.asked = true;
            }
            Event::Progress(head, percent) => {
                let why = match head {
                    T::DoPartition | T::DoFormat => Some(T::WaitForDrive),
                    T::DoCheck if percent==Some(0.50) => Some(T::ResumeCheck),
                    _ => None,
                };
                self.page = Page::Working(head,why,percent);
            },
            Event::SetupDone { installed, by_itself, needs, gsp_failed, letter_stays, bitlocker } => {
                let restart = std::mem::take(&mut self.restart_after);
                self.note = letter_stays.then_some(T::LetterStays);
                self.page = match needs {
                    Some(topic) => Page::Bios { topic, prepared: true, bitlocker },
                    None if installed => Page::SetupDone { by_itself, gsp_failed, bitlocker },
                    None => Page::SwitchedOn,
                };
                // Anything that the user has to read comes first.
                if restart && needs.is_none() && by_itself && !gsp_failed && matches!(bitlocker, Lock::None | Lock::Paused) {
                    return Action::Restart { to_stick: false };
                }
            }
            Event::OlderDone { tag, report: None, bitlocker } => self.page = Page::OlderDone(tag, bitlocker),
            Event::OlderDone { tag, report: Some(report), bitlocker } => {
                self.page = Page::Report { report: report.clone(), is_result: false, older: Some(tag), bitlocker };
                return Action::CopyAndOpen(report);
            }
            Event::Report(report) => {
                self.page = Page::Report { report: report.clone(), is_result: self.sharing, older: None, bitlocker: Lock::None };
                return Action::CopyAndOpen(report);
            }
            Event::Speed(report) => {
                let share = std::mem::take(&mut self.share_after) && report.unlocked() == Some(true);
                if let (Some(pc),[gpu]) = (&mut self.pc,report.gpus.as_slice()) {
                    if let Some(own) = pc.baselines.get(&crate::history::key(gpu)) {
                        pc.before = Some(*own);
                    }
                }
                self.speed = Some(report);
                self.page = Page::Start;
                if share {
                    return self.press(Cmd::Share);
                }
            }
            Event::Sticks(list) => {
                // The user may have gone on already.
                if matches!(self.page, Page::Sticks(_)) {
                    self.page = Page::Sticks(list);
                }
            }
            Event::StickDone => self.page = Page::StickDone,
            Event::StickJoined => self.page = Page::StickJoined,
            Event::LogDone { path, count, latest } => self.page = Page::Log { path, count, latest },
            Event::LogNone => self.page = Page::LogNone,
            Event::NeedsAdmin(cmd) => return Action::Elevate(cmd.word().unwrap_or_default()),
            Event::UndoPlan(plan) => self.page = Page::Undo(plan),
            Event::UndoDone(bitlocker) => self.page = Page::UndoDone(bitlocker),
            Event::Guard {active, partial, aspm, background} => {
                if !background || self.can_read_guard() {
                    if let Some(pc) = &mut self.pc {
                        pc.guard_partial = partial;
                        pc.guard_aspm = aspm;
                        for (s, on) in &mut pc.switches {
                            if *s == Switch::Awake { *on = active; }
                        }
                    }
                }
                if !background && std::mem::take(&mut self.restart_after) {
                    self.awake_tried = true;
                    if active { return Action::Restart { to_stick: false }; }
                }
            }
            Event::Toggled(switch, states) => {
                if let Some(pc) = &mut self.pc {
                    pc.paused = states.iter().any(|(s, on)| *s == Switch::Unlock && !on);
                    if switch == Switch::Awake { pc.guard_partial=false; }
                    pc.switches = states;
                }
                self.note = match switch {
                    Switch::Unlock | Switch::Gsp => Some(T::NextStart),
                    Switch::Sleep | Switch::Hibernate => Some(T::NextSignIn),
                    Switch::Awake => None,
                };
            }
            Event::Loaded(folder) => {
                self.files = Some(folder);
                self.page = Page::Start;
                if let Some(cmd) = self.pending.take() {
                    return self.press(cmd);
                }
            }
            Event::Leave => return Action::Close,
            Event::DashboardOpen => (),
            Event::NotOpened => self.say(T::NotOpened),
            Event::PythonMissing => self.page = Page::PythonMissing,
            Event::PauseFailed => {
                self.knows_key = true;
                self.page = Page::PauseFailed;
            }
            Event::BiosFailed | Event::RestartFailed => {
                let key = if matches!(event, Event::BiosFailed) { T::BiosFailed } else { T::RestartFailed };
                self.page = Page::Failed { message: text(key, self.lang).into(), number: "", hint: None }
            }
            Event::Failed { message, number, hint } => {
                let stage = match self.page {
                    Page::Working(head,_,_) if matches!(head,T::DoPartition|T::DoCheck|T::DoCopy|T::DoRemove|T::DoFormat|T::DoStick) => Some(head),
                    _ => None
                };
                let message = if let Some(head)=stage { format!("{}\n{}",text(head,self.lang),message) } else {message};
                self.pending = None;
                self.page = Page::Failed { message, number, hint }
            }
        }
        Action::None
    }

    /// What Windows did not do after a click, for example open the browser.
    pub fn say(&mut self, problem: T) {
        self.note = Some(problem);
    }

    /// The user said no to the question of Windows.
    pub fn stopped(&mut self) {
        self.page = Page::Start;
        self.note = Some(T::Stopped);
    }
}

impl Stick {
    pub fn can_write(&self) -> bool {
        !self.is_own && (self.action == StickAction::Copy || self.partitions.is_none())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::plan::{sample_pc, Choice, Worked};
    use crate::view::{Look, Tone, View, PROJECTS};
    use gpu_unlock::gpu_speed::GpuSpeed;

    pub fn speed(value: f64, verdict: &str) -> SpeedReport {
        let gpu = GpuSpeed {
            name: "NVIDIA GeForce RTX 4090".into(),
            pci_bus: 1,
            pci_device_id: 0x2684,
            sm_count: 128,
            sm_clock_mhz: Some(2800),
            matmul_tflops: Some(value),
            busy: false,
            tensor_tflops: value * 1.3,
            tensor_fp16_sum_tflops: None,
            shader_fp32_tflops: 90.0,
            percent_of_peak: Some(98.0),
            verdict: verdict.into(),
        };
        SpeedReport { ok: true, gpus: vec![gpu], error: None }
    }

    pub fn stick(action: StickAction) -> Stick {
        Stick {
            letter: "F:".into(),
            label: "MUSIK".into(),
            size_gb: 58.0,
            action,
            prepared: false,
            is_own: false,
            partitions: None,
            looks_external: false,
            is_split: false, sibling: None,
            identity: "disk-3".into(),
            disk_bytes: 58 << 30,
        }
    }

    pub fn app(admin: bool, change: impl Fn(&mut Pc)) -> App {
        let mut app = App::new(Lang::De, admin, Some("C:/files".into()));
        let mut pc = sample_pc();
        change(&mut pc);
        assert_eq!(app.receive(Event::Pc(Box::new(pc))), Action::None);
        app
    }

    pub fn installed(pc: &mut Pc) {
        pc.status = "up_to_date".into();
        pc.installed = true;
        pc.has_partition = true;
        pc.version = gpu_unlock::model::FIRMWARE_TAG.into();
        pc.has_log = true;
        pc.boot = "UNLOCKED";
        pc.boot_number = "";
        pc.before = Some(149.0);
        pc.switches = vec![(Switch::Unlock, true), (Switch::Hibernate, false), (Switch::Awake, false), (Switch::Sleep, false)];
    }

    /// The unlock is set up and ran, but the card is not unlocked. Version 2.6 has worked here before.
    pub fn failed(pc: &mut Pc) {
        installed(pc);
        (pc.boot, pc.boot_number) = ("FAILED", "E02");
        pc.worked = Some(Worked { version: "v2.6.0".into(), date: (2026, 12, 21) });
    }

    pub fn went_back(pc: &mut Pc) {
        installed(pc);
        (pc.version, pc.status) = ("v2.6.0".into(), "in_place_ok".into());
        pc.older = Some(Choice { version: "v2.6.0".into(), instead_of: gpu_unlock::model::FIRMWARE_TAG.into(), reported: false });
    }

    fn report_of(app: &App) -> Report {
        let Page::Report { report, .. } = &app.page else { panic!("no report") };
        report.clone()
    }

    fn has(app: &App, cmd: &Cmd) -> bool {
        app.view().buttons().any(|b| b.cmd == *cmd)
    }

    fn look_of(app: &App, cmd: &Cmd) -> Option<Look> {
        app.view().buttons().find(|b| b.cmd == *cmd).map(|b| b.look)
    }

    fn setup(drive: Option<&str>) -> Action {
        Action::Run(Job::Setup { drive: drive.map(Into::into), release: None, how: How::Normal })
    }

    fn setup_done(needs: Option<Topic>, bitlocker: Lock) -> Event {
        Event::SetupDone { installed: true, by_itself: true, needs, gsp_failed: false, letter_stays: false, bitlocker }
    }

    fn foot(app: &App) -> String {
        app.view().card.foot.map(|f| f.text).unwrap_or_default()
    }

    fn release(tag: &str) -> Release {
        Release { tag: tag.into(), url: String::new(), size: 92_000_000, sha256: String::new() }
    }

    #[test]
    fn setup_asks_windows_first_and_keeps_the_drive_that_was_shown() {
        let mut a = app(false, |_| ());
        assert_eq!(foot(&a), "„Karte entsperren“ nimmt 512 MB von Laufwerk D:. Deine Dateien bleiben.");
        assert_eq!(a.press(Cmd::Drives), Action::None);
        assert_eq!(a.press(Cmd::PickDrive("C".into())), Action::None);
        assert!(foot(&a).contains("Laufwerk C:"));
        assert_eq!(a.press(Cmd::Setup), Action::Elevate("setup".into()));
        // While Windows asks, nothing else can be started.
        assert_eq!(a.press(Cmd::Stick), Action::None);
        a.stopped();
        assert!(a.view().card.lines.iter().any(|(_, l)| l.starts_with("Abgebrochen")));

        let mut admin = App::new(Lang::De, true, None);
        admin.drive = Some("C".into());
        admin.pending = Cmd::from_word("setup");
        let action = admin.receive(Event::Pc(Box::new(sample_pc())));
        assert_eq!(action, setup(Some("C")));
        // An RTX 20 card uses the boot partition of Windows.
        let turing = app(false, |pc| pc.no_partition_needed = true);
        assert_eq!(foot(&turing), "Deine Laufwerke bleiben, wie sie sind.");
        assert!(!has(&turing, &Cmd::Drives));

        // The drive that was shown is gone, so another one must not be used without a click.
        for drive in [Some("E".to_string()), None] {
            let mut admin = App::new(Lang::De, true, None);
            admin.drive = drive;
            admin.pending = Some(Cmd::Setup);
            assert_eq!(admin.receive(Event::Pc(Box::new(sample_pc()))), Action::None);
            assert_eq!((admin.page.clone(), admin.note), (Page::Start, Some(T::DrivesChanged)));
        }
    }

    #[test]
    fn a_finished_pc_shows_the_result_and_the_switches() {
        let mut a = app(false, installed);
        let v = a.view();
        assert_eq!((v.card.head.as_str(), v.card.tone), ("Deine Karte ist entsperrt", Tone::Good));
        assert!(v.card.buttons.is_empty() && v.card.pair.is_empty() && v.card.beside.len() == 1);
        // The unlock switch stands in the first card; Idle Guard (Awake) shows on laptops or when already on.
        assert!(v.card.switch.is_some() && v.switches.len() == 2);
        let laptop_v = app(false, |p| {
            installed(p);
            p.laptop = true;
        }).view();
        assert_eq!(laptop_v.switches.len(), 3);
        assert_eq!(v.tools.iter().map(|b| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Stick, Cmd::Dashboard, Cmd::SaveLog]);
        assert!(v.remove.is_some() && !has(&a, &Cmd::Share));
        assert_eq!(a.press(Cmd::Measure), Action::Run(Job::Measure));
        a.receive(Event::Speed(speed(245.0, "UNLOCKED")));
        let bars: Vec<_> = a.view().card.bars.iter().map(|b| (b.value, b.good)).collect();
        assert_eq!(bars, [(149.0, false), (245.0, true)]);
        let shared = Action::Run(Job::Share { speed: speed(245.0, "UNLOCKED"), before: Some(149.0) });
        assert_eq!(a.press(Cmd::Share), shared);
        let report = Report { url: "https://x".into(), body: "text".into(), ..Report::default() };
        assert_eq!(a.receive(Event::Report(report.clone())), Action::CopyAndOpen(report));
        assert!(!has(&a, &Cmd::Restart));
        assert!(a.view().card.points.len() == 2 && a.view().card.under.iter().any(|l| l == text(T::ReportSafe, Lang::De)));
        a.press(Cmd::Back);
        // A slow result beats the log.
        a.receive(Event::Speed(speed(150.0, "STOCK")));
        let v = a.view();
        assert_eq!((v.card.tone, v.card.bars.len()), (Tone::Bad, 1));
        assert!(!has(&a, &Cmd::Share) && has(&a, &Cmd::Report));
    }

    #[test]
    fn a_result_from_the_boot_partition_is_measured_again_as_administrator() {
        let mut a = app(false, |p| p.out_of_sight = true);
        a.receive(Event::Speed(speed(47.0, "UNLOCKED")));
        assert_eq!(a.press(Cmd::Share), Action::Elevate("share".into()));

        // The first page does not claim to know what it cannot see.
        let first = app(false, |p| p.out_of_sight = true);
        assert_eq!(first.view().card.head, text(T::CanUnlock, Lang::De));
        assert!(has(&first, &Cmd::Measure) && has(&first, &Cmd::Setup) && !has(&first, &Cmd::Undo));
        // After the test it knows, and removing it is possible too.
        a.page = Page::Start;
        let v = a.view();
        assert_eq!((v.card.head.as_str(), v.card.pair.len()), (text(T::Unlocked, Lang::De), 0));
        assert!(has(&a, &Cmd::Undo) && has(&a, &Cmd::Share) && !has(&a, &Cmd::Setup) && v.card.foot.is_none());
        let mut slow = app(false, |p| p.out_of_sight = true);
        slow.receive(Event::Speed(speed(28.0, "STOCK")));
        assert_eq!(slow.view().card.head, text(T::Ready, Lang::De));
        assert!(has(&slow, &Cmd::Setup));
        // It was set up already, so nothing is copied again.
        let mut again = App::new(Lang::De, true, None);
        again.pending = Some(Cmd::Setup);
        let mut pc = sample_pc();
        installed(&mut pc);
        assert_eq!(again.receive(Event::Pc(Box::new(pc))), Action::None);
        assert_eq!((again.page.clone(), again.note), (Page::Start, None));

        let second = |result: SpeedReport| {
            let mut a = App::new(Lang::De, true, None);
            a.pending = Cmd::from_word("share");
            assert_eq!(a.receive(Event::Pc(Box::new(sample_pc()))), Action::Run(Job::Measure));
            a.receive(Event::Speed(result))
        };
        let shared = Action::Run(Job::Share { speed: speed(47.0, "UNLOCKED"), before: None });
        assert_eq!(second(speed(47.0, "UNLOCKED")), shared);
        assert_eq!(second(speed(28.0, "STOCK")), Action::None);
    }

    #[test]
    fn a_pause_can_be_ended_with_the_main_button() {
        let paused = |pc: &mut Pc| {
            installed(pc);
            pc.paused = true;
            pc.switches[0].1 = false;
        };
        let mut a = app(true, paused);
        assert_eq!(a.view().card.head, "Die Entsperrung macht Pause");
        assert_eq!(a.press(Cmd::Setup), setup(None));
        a.receive(Event::SetupDone { installed: false, by_itself: false, needs: None, gsp_failed: false, letter_stays: false, bitlocker: Lock::None });
        assert!(a.page == Page::SwitchedOn && has(&a, &Cmd::Restart));

        let mut b = app(true, installed);
        assert_eq!(b.press(Cmd::Toggle(Switch::Unlock, false)), Action::Run(Job::Toggle(Switch::Unlock, false)));
        // A second click has to wait for the first one, also if GitHub answers in between.
        b.receive(Event::Release(None));
        assert_eq!(b.press(Cmd::Toggle(Switch::Unlock, false)), Action::None);
        b.receive(Event::Toggled(Switch::Unlock, vec![(Switch::Unlock, false)]));
        assert_eq!(b.view().card.head, "Die Entsperrung macht Pause");
        // An RTX 20 card needs its setting before the first start from the stick.
        let mut c = app(true, |pc| pc.switches = vec![(Switch::Unlock, false), (Switch::Gsp, false)]);
        assert!(matches!(&c.view().switches[..], [s] if s.button.cmd == Cmd::Toggle(Switch::Gsp, true)));
        c.receive(Event::StickDone);
        assert!(c.view().card.lines.iter().any(|(_, line)| line == text(T::StickGsp, Lang::De)));
        // A switch that this PC does not have cannot be used through the command line.
        assert_eq!(b.press(Cmd::Toggle(Switch::Gsp, true)), Action::None);
    }

    #[test]
    fn without_files_the_program_downloads_only_after_a_click() {
        let mut a = app(true, |_| ());
        a.files = None;
        a.receive(Event::Release(Some(release("v9.0.0"))));
        assert!(foot(&a).contains("lädt 88 MB von GitHub") && foot(&a).contains("Laufwerk D:"));
        assert!(has(&a, &Cmd::Update));
        assert_eq!(a.press(Cmd::Stick), Action::None);
        assert_eq!(a.page, Page::NeedFiles(Cmd::Stick));
        let load = |tag, then: Option<&str>| Action::Run(Job::Load { release: Some(release(tag)), then: then.map(Into::into) });
        assert_eq!(a.press(Cmd::Load), load("v9.0.0", Some("stick")));
        assert_eq!(a.receive(Event::Loaded("C:/x".into())), Action::Run(Job::Sticks));
        a.page = Page::Start;
        assert_eq!(a.press(Cmd::Update), load("v9.0.0", None));
        a.receive(Event::Release(Some(release(VERSION_TAG))));
        a.page = Page::Start;
        assert!(!has(&a, &Cmd::Update));
    }

    #[test]
    fn nothing_is_offered_twice() {
        for change in [|p: &mut Pc| p.drives.clear(), |p: &mut Pc| p.cards.clear(), |p: &mut Pc| p.cards[0].supported = false, |_: &mut Pc| (), installed, failed, went_back] {
            let v = app(false, change).view();
            assert_eq!(v.buttons().filter(|b| b.cmd == Cmd::Stick).count(), 1);
            let all: Vec<_> = v.buttons().map(|b| &b.cmd).collect();
            assert!(all.iter().enumerate().all(|(i, cmd)| !all[..i].contains(cmd)), "{all:?}");
        }
    }

    #[test]
    fn the_strip_only_shows_when_there_is_no_problem() {
        let links = |v: &View| v.buttons().filter(|b| b.cmd == Cmd::Link(PROJECTS[0].2.into())).count();
        let mut a = app(false, installed);
        assert!(a.view().strip.is_some());
        a.receive(Event::Speed(speed(245.0, "UNLOCKED")));
        assert!(a.view().strip.is_some());
        assert_eq!(links(&a.view()), 1);
        a.note = Some(T::Stopped);
        assert!(a.view().strip.is_none());
        a.note = None;
        a.receive(Event::Speed(speed(149.0, "STOCK")));
        assert!(a.view().strip.is_none());

        let paused = |p: &mut Pc| {
            installed(p);
            p.paused = true;
        };
        for change in [|_: &mut Pc| (), |p: &mut Pc| p.boot = "UNLOCKED", went_back] {
            let v = app(false, change).view();
            assert_eq!((v.strip.is_some(), links(&v)), (true, 1));
        }
        for change in [failed, |p: &mut Pc| p.boot = "MENU_NOT_STARTED", |p: &mut Pc| p.boot = "CSM_STOPPED", |p: &mut Pc| p.cards.clear(), paused] {
            let v = app(false, change).view();
            assert_eq!((v.strip.is_none(), links(&v)), (true, 1));
        }
        let mut a = app(true, installed);
        a.page = Page::UndoDone(Lock::None);
        assert!(a.view().strip.is_none());
    }

    #[test]
    fn a_stick_is_only_erased_after_a_second_click() {
        let mut a = app(true, |_| ());
        assert_eq!(a.press(Cmd::Stick), Action::Run(Job::Sticks));
        a.receive(Event::Sticks(vec![stick(StickAction::Copy), stick(StickAction::Split)]));
        assert_eq!(a.press(Cmd::WriteStick), Action::None);
        a.press(Cmd::PickStick(1));
        let v = a.view();
        assert_eq!(v.card.tone, Tone::Bad);
        // The first button is the harmless one, because it has the keyboard focus.
        assert_eq!((v.card.buttons[0].cmd.clone(), v.card.buttons[1].look), (Cmd::Back, Look::Danger));
        assert!(v.card.lines[0].1.contains("57 GB"));
        assert_eq!(a.press(Cmd::WriteStick), Action::Run(Job::WriteStick(stick(StickAction::Split), None)));

        // Nothing is deleted on this one, so one click is enough. A single stick is shown too.
        a.page = Page::Sticks(Vec::new());
        a.receive(Event::Sticks(vec![stick(StickAction::Copy)]));
        assert_eq!((look_of(&a, &Cmd::PickStick(0)), foot(&a)), (Some(Look::StickRow), format!("Auf den Stick kommt die neueste Version, {}.", &gpu_unlock::model::FIRMWARE_TAG[1..])));
        assert_eq!(a.press(Cmd::PickStick(0)), Action::Run(Job::WriteStick(stick(StickAction::Copy), None)));
        // One that was split can also become a whole drive again, so it asks.
        let split = Stick { is_split: true, ..stick(StickAction::Copy) };
        a.page = Page::Sticks(vec![split.clone()]);
        assert_eq!((a.press(Cmd::PickStick(0)), a.page.clone()), (Action::None, Page::Stick(split)));
        assert!(has(&a, &Cmd::WriteStick) && has(&a, &Cmd::JoinStick) && has(&a, &Cmd::Back));

        for change in [
            |s: &mut Stick| s.partitions = Some("F:, G:".into()),
            |s: &mut Stick| s.is_own = true,
        ] {
            let mut s = stick(StickAction::Format);
            change(&mut s);
            a.page = Page::Stick(s);
            assert!(!has(&a, &Cmd::WriteStick));
            assert_eq!(a.press(Cmd::WriteStick), Action::None);
        }
    }

    #[test]
    fn older_versions_are_only_offered_in_small_places() {
        // A small link beside the version, in the place where the way back to the newest one is later.
        let link = |a: &App| a.view().by_link.map(|b| (b.text, b.cmd));
        for change in [|_: &mut Pc| (), installed] {
            assert_eq!(link(&app(true, change)), Some(("Ältere Version".into(), Cmd::Older)));
        }
        assert_eq!(link(&app(true, went_back)).map(|(_, cmd)| cmd), Some(Cmd::Newest));
        // After a failed unlock the card below offers it.
        assert_eq!(link(&app(true, failed)), None);
        // "USB-Stick vorbereiten" does only that, with the newest version.
        let mut a = app(true, |_| ());
        a.page = Page::Sticks(vec![stick(StickAction::Copy)]);
        assert!(!has(&a, &Cmd::Older) && link(&a).is_none());
        a.page = Page::Start;
        a.press(Cmd::Older);
        // Without an unlock on this PC there is nothing that an older version could take the place of.
        assert!(!has(&a, &Cmd::OlderPc("v2.6.0", false)));
        assert_eq!(a.press(Cmd::OlderStick(Some("v2.5.0"))), Action::Run(Job::Sticks));
        a.receive(Event::Sticks(vec![stick(StickAction::Copy)]));
        assert_eq!(foot(&a), "Auf den Stick kommt die Version 2.5.0.");
        assert_eq!(a.press(Cmd::PickStick(0)), Action::Run(Job::WriteStick(stick(StickAction::Copy), Some("v2.5.0"))));
        // The next stick gets the newest version again.
        a.page = Page::Start;
        a.press(Cmd::Stick);
        assert_eq!(a.stick_version, None);

        let mut a = app(true, installed);
        a.page = Page::Older;
        assert!(has(&a, &Cmd::OlderPc("v2.6.0", false)) && !has(&a, &Cmd::OlderPc("v2.5.0", false)));
    }

    #[test]
    fn after_a_failed_unlock_the_way_back_and_the_report_are_one_click() {
        let mut a = app(false, failed);
        let v = a.view();
        assert_eq!((v.card.head.as_str(), v.card.tone), ("Die Entsperrung hat nicht geklappt", Tone::Failed));
        let pair: Vec<_> = v.card.pair.iter().map(|(b, why)| (b.text.as_str(), why.as_str(), b.look)).collect();
        assert_eq!(pair, [
            ("Zurück zur 2.6 und melden", "Die 2.6 lief hier zuletzt am 21.12.", Look::Main),
            ("Problem melden", &*format!("Bei der {} bleiben und mir Bescheid geben.", crate::plan::short(gpu_unlock::model::FIRMWARE_TAG)), Look::Second),
        ]);
        let small = [Cmd::Setup, Cmd::OlderPc("v2.6.0", false)];
        assert!(small.iter().all(|cmd| look_of(&a, cmd) == Some(Look::SmallLink)));
        assert!(!has(&a, &Cmd::Measure) && !has(&a, &Cmd::Dashboard) && v.switches.is_empty() && v.card.switch.is_none());
        assert_eq!(a.press(Cmd::OlderPc("v2.6.0", true)), Action::Elevate("older-report-v2.6.0".into()));

        let mut a = app(true, failed);
        assert_eq!(a.press(Cmd::OlderPc("v2.6.0", true)), Action::Run(Job::Older { tag: "v2.6.0", report: true }));
        let report = Report { url: "https://x".into(), body: "log".into(), filled_in: true, whole: "text and log".into() };
        let done = Event::OlderDone { tag: "v2.6.0", report: Some(report.clone()), bitlocker: Lock::Paused };
        assert_eq!(a.receive(done), Action::CopyAndOpen(report.clone()));
        assert!(a.view().card.points.len() == 3 && has(&a, &Cmd::Restart));
        assert_eq!(a.press(Cmd::ReportPage), Action::CopyAndOpen(report));
        // Nothing is in the clipboard and the page is not open, so there is nothing to click or to paste there yet.
        assert_eq!(a.view().card.head, text(T::AlmostDone, Lang::De));
        a.say(T::CopyFailed);
        let v = a.view();
        assert_eq!((v.card.head.as_str(), v.card.lines.len()), (text(T::NotCopied, Lang::De), 1));
        assert_eq!(v.card.lines[0].1, text(T::CopyFailed, Lang::De));
        assert!(v.card.points.is_empty() && v.card.foot.is_none());
        assert_eq!(v.card.under, [text(T::LockPaused, Lang::De)]);
        assert_eq!(v.card.all_buttons().map(|b| (b.cmd.clone(), b.look)).collect::<Vec<_>>(), [(Cmd::ReportPage, Look::Main)]);
        a.press(Cmd::ReportPage);
        assert_eq!(a.view().card.head, text(T::AlmostDone, Lang::De));

        // The browser did not open. Nothing is filled in on the page that the user opens, so all of it has to be pasted.
        a.say(T::ReportClosed);
        let v = a.view();
        let points: Vec<String> = v.card.points.iter().map(|p| p.parts.iter().map(|(_, t)| t.as_str()).collect()).collect();
        assert_eq!((v.card.head.as_str(), points.len()), (text(T::ReportClosed, Lang::De), 4));
        assert!(points[0].contains("github.com/BrightRaider/universal-gpu-unlock/issues/new") && points[1].contains("alles einzufügen"), "{points:?}");
        a.press(Cmd::ReportPage);
        assert_eq!(a.view().card.points.len(), 3);

        // Without a log there is nothing to paste.
        a.page = Page::Report { report: Report { body: String::new(), ..report_of(&a) }, is_result: false, older: None, bitlocker: Lock::None };
        assert_eq!(a.view().card.points.len(), 1);

        // No older version has worked here, or the unlock came from a stick.
        let mut a = app(true, |p| {
            failed(p);
            p.worked = None;
        });
        let v = a.view();
        assert_eq!(v.card.pair.iter().map(|(b, _)| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Report, Cmd::Setup]);
        assert_eq!(look_of(&a, &Cmd::Older), Some(Look::SmallLink));
        assert_eq!(a.press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        let a = app(true, |p| p.boot = "FAILED");
        assert!(has(&a, &Cmd::RestartToStick) && !has(&a, &Cmd::Setup) && a.view().remove.is_none());
    }

    #[test]
    fn on_an_older_version_only_a_newer_one_than_the_failed_one_is_news() {
        let mut a = app(true, went_back);
        let v = a.view();
        let beside = |a: &App| a.view().card.beside.iter().map(|b| b.text.clone()).collect::<Vec<_>>();
        assert_eq!(beside(&a), ["Tempo messen".to_string(), format!("Problem mit {} melden", crate::plan::short(gpu_unlock::model::FIRMWARE_TAG))]);
        // It ran here, so the way back was a free choice.
        assert_eq!(beside(&app(true, |p| (went_back(p), p.instead_ran = true).1)), ["Tempo messen"]);
        assert_eq!((v.by.as_str(), v.by_link.unwrap().cmd), ("Du nutzt die 2.6.0", Cmd::Newest));
        a.pc.as_mut().unwrap().older.as_mut().unwrap().reported = true;
        assert_eq!(beside(&a), ["Tempo messen"]);
        assert_eq!(a.press(Cmd::Newest), Action::Run(Job::Setup { drive: None, release: None, how: How::Newest }));

        let mut a = app(true, went_back);
        a.receive(Event::Release(Some(release("v9.1.0"))));
        assert_eq!(update_of(&a), ("Du nutzt die 2.6.0".into(), Some(("9.1 ausprobieren".into(), Cmd::Update))));
        // It is not lost if the card is not unlocked: then the line at the top has it.
        a.pc.as_mut().unwrap().boot = "FAILED";
        let v = a.view();
        assert!(v.card.beside.is_empty() && v.by_link.unwrap().cmd == Cmd::Update);
    }

    /// The line at the top and the green button beside "Tempo messen", which never replaces it.
    fn update_of(a: &App) -> (String, Option<(String, Cmd)>) {
        let v = a.view();
        assert_eq!((v.card.tone, v.card.beside[0].cmd.clone()), (Tone::Good, Cmd::Measure));
        assert!(v.by_link.is_none_or(|l| l.cmd == Cmd::Older));
        assert!(v.card.beside.len() <= 2);
        (v.by, v.card.beside.get(1).map(|b| (b.text.clone(), b.cmd.clone())))
    }

    #[test]
    fn an_update_is_a_button_beside_the_speed_test() {
        let old = |version: &str| {
            app(true, |p| {
                went_back(p);
                (p.older, p.version) = (None, version.into());
            })
        };
        let update = |text: &str, cmd: Cmd| Some((text.to_string(), cmd));
        assert_eq!(update_of(&old("v2.6.0")), ("Du nutzt die 2.6.0".into(), update(&format!("Auf {} aktualisieren", crate::plan::short(gpu_unlock::model::FIRMWARE_TAG)), Cmd::Setup)));
        // An earlier build of the same version, or a version that is not known.
        for version in [gpu_unlock::model::FIRMWARE_TAG, ""] {
            assert_eq!(update_of(&old(version)), (VERSION_TAG.into(), update("Aktualisieren", Cmd::Setup)));
        }
        // GitHub has something newer than this program, which goes first.
        let newer = |mut a: App| {
            a.receive(Event::Release(Some(release("v9.1.0"))));
            update_of(&a)
        };
        assert_eq!(newer(old("v2.6.0")), ("Du nutzt die 2.6.0".into(), update("Auf 9.1 aktualisieren", Cmd::Update)));
        assert_eq!(newer(app(true, installed)), (VERSION_TAG.into(), update("Auf 9.1 aktualisieren", Cmd::Update)));
        // Nothing newer: the button is not there.
        assert_eq!(update_of(&app(true, installed)).1, None);
    }

    #[test]
    fn a_setup_that_waits_for_the_restart_is_not_offered_again() {
        // The driver from before the setup is still the installed one, so only `prepared` tells the difference.
        let ready = |change: fn(&mut Pc)| {
            app(true, |p| {
                went_back(p);
                (p.older, p.version, p.prepared) = (None, "v2.6.0".into(), true);
                change(p);
            })
        };
        // Only the small link "Prepare again" (#53) stays.
        let copies = |a: &App| a.view().buttons().any(|b| matches!(b.cmd, Cmd::Setup | Cmd::Again));
        let a = ready(|_| ());
        let v = a.view();
        assert_eq!((v.card.head.as_str(), v.card.tiles.len()), ("Alles vorbereitet. Starte jetzt einmal neu", 3));
        assert_eq!((v.card.buttons[0].cmd.clone(), v.card.beside.len()), (Cmd::Restart, 0));
        assert_eq!(look_of(&a, &Cmd::Prepare), Some(Look::SmallLink));
        assert!(!copies(&a) && v.remove.is_some() && v.switches.len() == 2 && v.strip.is_some());
        assert_eq!(v.tools.iter().map(|b| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Stick, Cmd::Dashboard, Cmd::SaveLog]);
        // The same after a try that failed, and on a new PC.
        assert!(!copies(&ready(|p| p.boot = "FAILED")) && !copies(&app(false, |p| (p.has_partition, p.prepared) = (true, true))));
        // BitLocker should pause. If it does not, the user has to know before the restart.
        assert!(ready(|p| p.bitlocker = true).view().card.lines[0].1.contains("aka.ms/myrecoverykey"));

        // The way through the BIOS is still missing. The rest is ready.
        for (change, topic) in [((|p| p.key_missing = true) as fn(&mut Pc), Topic::SecureBoot), (|p| p.boot = "CSM_STOPPED", Topic::Csm)] {
            let mut a = ready(change);
            assert!(!copies(&a));
            a.press(a.view().card.buttons[0].cmd.clone());
            assert_eq!(a.page, Page::Bios { topic, prepared: true, bitlocker: Lock::None });
            assert_eq!(a.press(Cmd::BiosNow), Action::Run(Job::BiosNow { pause: false }));
        }
        // After a pause the setup has to switch it on first.
        assert!(copies(&ready(|p| p.paused = true)));
        // The link does its own work. A normal setup would only look and come back to this page.
        let mut a = a;
        let once_more = Job::Setup { drive: None, release: None, how: How::OnceMore };
        assert_eq!(a.press(Cmd::Prepare), Action::Run(once_more.clone()));
        assert_eq!(a.word_for(&once_more).as_deref(), Some("prepare"));
        a.receive(setup_done(None, Lock::None));
        assert!(matches!(a.page, Page::SetupDone { .. }));
        let mut a = app(false, |p| (p.has_partition, p.prepared) = (true, true));
        assert_eq!(a.press(Cmd::Prepare), Action::Elevate("prepare".into()));
    }

    #[test]
    fn the_bios_opens_after_everything_is_prepared() {
        let mut a = app(true, |p| (p.key_missing, p.bitlocker) = (true, true));
        assert_eq!(a.press(Cmd::Setup), setup(Some("D")));
        a.receive(setup_done(Some(Topic::SecureBoot), Lock::Paused));
        let v = a.view();
        assert!(v.card.qr.is_some() && v.card.points.len() == 2 && v.card.points[0].ends && v.card.under.len() == 1);
        a.press(Cmd::Key);
        assert_eq!((a.page.clone(), a.view().card.points.len()), (Page::Key { bitlocker: Lock::Paused, on_stick: false }, 4));
        // BitLocker is paused already.
        assert_eq!(a.press(Cmd::BiosNow), Action::Run(Job::BiosNow { pause: false }));

        // Without the setup it pauses first, and if that fails the user has to know before the restart.
        let mut a = app(true, |p| {
            installed(p);
            (p.boot, p.has_log, p.fast_boot, p.bitlocker) = ("NO_LOG", false, true, true);
        });
        a.press(Cmd::Bios(Topic::FastBoot));
        assert_eq!(a.press(Cmd::BiosNow), Action::Run(Job::BiosNow { pause: true }));
        a.receive(Event::PauseFailed);
        assert!(a.view().card.lines[0].1.contains("aka.ms/myrecoverykey"));
        assert_eq!(a.press(Cmd::BiosNow), Action::Run(Job::BiosNow { pause: false }));

        // "Jetzt neu starten" opens the blue menu, so that comes first.
        let mut a = app(true, |_| ());
        a.receive(Event::StickDone);
        let v = a.view();
        assert!(format!("{:?}", v.card.points[0]).contains("Ein Gerät verwenden") && v.card.under[0].contains("Kein blaues Menü?"));

        // The stick needs the same step, and my key is on it.
        let mut a = app(true, |p| p.key_missing = true);
        a.receive(Event::StickDone);
        assert!(has(&a, &Cmd::BiosNow) && !has(&a, &Cmd::RestartToStick));
        a.press(Cmd::Key);
        assert_eq!(a.page, Page::Key { bitlocker: Lock::None, on_stick: true });
        a.press(Cmd::Back);
        assert_eq!(a.page, Page::StickDone);
    }

    #[test]
    fn the_green_button_does_what_helps_now() {
        let at = |boot: &'static str| {
            app(true, move |p| {
                installed(p);
                (p.boot, p.boot_number, p.has_log) = (boot, "E13", false);
            })
        };
        let measures = |a: &App| a.view().buttons().filter(|b| b.cmd == Cmd::Measure).count();
        // After sleep mode the test shows if the card is still unlocked, and that is not an error.
        let mut a = at("UNLOCKED_BEFORE_SLEEP");
        assert_eq!((look_of(&a, &Cmd::Measure), look_of(&a, &Cmd::Restart), measures(&a)), (Some(Look::Main), Some(Look::Second), 1));
        assert_eq!(a.view().card.inline.unwrap().text, "Was heißt das?");
        a.receive(Event::Speed(speed(245.0, "UNLOCKED")));
        assert_eq!((look_of(&a, &Cmd::Measure), a.view().card.tone), (Some(Look::Blue), Tone::Good));
        // One step is missing, and before it the test could only show the old speed.
        for boot in ["SKIPPED_ONCE", "MENU_NOT_STARTED", "CSM_STOPPED"] {
            assert_eq!((boot, measures(&at(boot))), (boot, 0));
        }
        for change in [(|p| p.key_missing = true) as fn(&mut Pc), |p| p.fast_boot = true] {
            let a = app(true, |p| {
                installed(p);
                p.has_log = false;
                change(p);
            });
            assert_eq!((a.view().card.buttons[0].text.as_str(), measures(&a)), ("Zum letzten Schritt", 0));
        }
    }

    #[test]
    fn a_failed_download_can_be_tried_again() {
        let no_download = || Event::Failed { message: "GitHub ist nicht erreichbar (12007).".into(), number: "E21", hint: Some(T::LoadFailed) };
        // The setup, an update, and the files for a stick: always the same click once more.
        let mut a = app(true, |_| ());
        let first = a.press(Cmd::Setup);
        a.receive(no_download());
        let v = a.view();
        assert!(v.card.lines[0].1.starts_with("Die Dateien ließen sich nicht von GitHub laden."));
        assert_eq!(v.card.pair.iter().map(|(b, _)| b.text.as_str()).collect::<Vec<_>>(), ["Noch einmal versuchen", "Download-Seite öffnen"]);
        assert_eq!(a.press(Cmd::Retry), first);

        let mut a = app(true, |_| ());
        a.files = None;
        a.press(Cmd::Stick);
        let first = a.press(Cmd::Load);
        a.receive(no_download());
        assert_eq!(a.press(Cmd::Retry), first);
        assert_eq!(a.receive(Event::Loaded("C:/x".into())), Action::Run(Job::Sticks));

        // Other technical messages have a plain sentence first too.
        a.receive(Event::Failed { message: "Cannot write x (5).".into(), number: "E14", hint: None });
        let v = a.view();
        assert_eq!(v.card.lines, [(crate::view::Line::Normal, "Ich konnte das nicht zu Ende bringen.".into()), (crate::view::Line::Dim, "Cannot write x (5).".into())]);
    }

    #[test]
    fn a_missed_restart_is_repeated_with_one_click() {
        let missed = |p: &mut Pc| {
            installed(p);
            (p.boot, p.boot_number, p.has_log) = ("MENU_NOT_STARTED", "E17", false);
        };
        let mut a = app(true, missed);
        assert_eq!(a.view().card.head, "Fast fertig. Starte noch einmal neu");
        assert_eq!(a.press(Cmd::Again), setup(None));
        assert_eq!(a.word_for(&Job::Setup { drive: None, release: None, how: How::Normal }).as_deref(), Some("again"));
        assert_eq!(a.receive(setup_done(None, Lock::None)), Action::Restart { to_stick: false });
        // Not if there is something to read first.
        let mut a = app(true, missed);
        a.press(Cmd::Again);
        assert_eq!(a.receive(setup_done(None, Lock::Failed)), Action::None);
        let mut a = app(true, missed);
        a.press(Cmd::Again);
        a.receive(Event::Failed { message: "x".into(), number: "E14", hint: None });
        a.press(Cmd::Report);
        // And never by a later setup.
        a.page = Page::Start;
        a.press(Cmd::Setup);
        assert_eq!(a.receive(setup_done(None, Lock::None)), Action::None);
    }

    /// The green button turns the switch on and restarts, but only if that has worked.
    #[test]
    fn a_laptop_that_falls_back_needs_one_click() {
        let laptop = |admin| {
            let mut a = app(admin, |p| {
                installed(p);
                (p.boot, p.boot_number, p.laptop) = ("UNLOCKED", "", true);
            });
            a.receive(Event::Speed(speed(31.0, "STOCK")));
            a
        };
        let guard = |active, background| Event::Guard { active, partial: !active, aspm: Some(2), background };
        let on = Action::Run(Job::Toggle(Switch::Awake, true));

        let mut a = laptop(true);
        let card = a.view().card;
        assert!(card.pair.is_empty() && card.note == text(T::SaveFirst, Lang::De));
        // The report is only a small link as long as the green button has not been tried (#149).
        assert_eq!(card.buttons.iter().map(|b| (b.cmd.clone(), b.look)).collect::<Vec<_>>(), [(Cmd::AwakeRestart, Look::Main), (Cmd::Report, Look::Link)]);
        assert_eq!(a.press(Cmd::AwakeRestart), on);
        assert_eq!(a.receive(guard(true, true)), Action::None, "only a reading in between");
        assert_eq!(a.receive(guard(true, false)), Action::Restart { to_stick: false });

        // Only in part: no restart by itself, and the button does not ask for the same again.
        let mut a = laptop(true);
        a.press(Cmd::AwakeRestart);
        assert_eq!(a.receive(guard(false, false)), Action::None);
        let v = a.view();
        assert_eq!(v.card.pair.iter().map(|(b, _)| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Restart, Cmd::Report]);
        assert!(v.card.lines.iter().any(|(_, l)| l == text(T::PlanChanged, Lang::De)));

        // After an error the switch itself does not restart the PC.
        let mut a = laptop(true);
        a.press(Cmd::AwakeRestart);
        assert_eq!(a.receive(Event::Failed { message: "no".into(), number: "", hint: None }), Action::None);
        a.press(Cmd::Back);
        let pc = a.pc.clone().unwrap();
        a.receive(Event::LookAgain(Box::new(pc)));
        assert_eq!(a.press(Cmd::Toggle(Switch::Awake, true)), on);
        assert_eq!(a.receive(guard(true, false)), Action::None);

        // As administrator the program goes on with the same button.
        assert_eq!(laptop(false).press(Cmd::AwakeRestart), Action::Elevate("awake-restart".into()));
        assert_eq!(Cmd::from_word("awake-restart"), Some(Cmd::AwakeRestart));
    }

    /// The advice comes before the first restart, not after a bad result (#149).
    #[test]
    fn a_laptop_learns_about_staying_awake_right_after_the_setup() {
        let done = || Page::SetupDone { by_itself: true, gsp_failed: false, bitlocker: Lock::None };
        let after_setup = |change: &dyn Fn(&mut Pc)| {
            let mut a = app(true, |p| {
                p.laptop = true;
                p.switches = vec![(Switch::Unlock, true), (Switch::Awake, false)];
                change(p);
            });
            a.page = done();
            a
        };
        let cmds = |a: &App| {
            let card = a.view().card;
            card.pair.iter().map(|(b, _)| b.cmd.clone()).chain(card.buttons.iter().map(|b| b.cmd.clone())).collect::<Vec<_>>()
        };
        let guard = |active| Event::Guard { active, partial: !active, aspm: Some(2), background: false };

        let mut a = after_setup(&|_| ());
        assert_eq!(cmds(&a), [Cmd::AwakeRestart, Cmd::Restart]);
        assert_eq!(a.view().card.lines[0].1, text(T::SaveAndCharger, Lang::De));
        assert_eq!(a.press(Cmd::AwakeRestart), Action::Run(Job::Toggle(Switch::Awake, true)));
        assert_eq!(a.receive(guard(true)), Action::Restart { to_stick: false });
        assert_eq!(cmds(&a), [Cmd::Restart], "if Windows did not restart");

        // Only in part: the page stays, says so and leaves the normal restart.
        let mut a = after_setup(&|_| ());
        a.press(Cmd::AwakeRestart);
        assert_eq!(a.receive(guard(false)), Action::None);
        assert_eq!(cmds(&a), [Cmd::Restart]);
        assert!(a.view().card.lines.iter().any(|(kind, l)| *kind == crate::view::Line::Warn && l == text(T::PartialGuard, Lang::De)));

        // The normal restart changes nothing on the PC.
        assert_eq!(after_setup(&|_| ()).press(Cmd::Restart), Action::Restart { to_stick: false });

        // A desktop, a laptop that is awake or unlocked already, and one whose switch cannot be read: as before.
        for change in [
            &(|p: &mut Pc| p.laptop = false) as &dyn Fn(&mut Pc),
            &|p: &mut Pc| p.switches[1].1 = true,
            &|p: &mut Pc| p.boot = "UNLOCKED",
            &|p: &mut Pc| p.switches.truncate(1),
        ] {
            let a = after_setup(change);
            assert_eq!(cmds(&a), [Cmd::Restart]);
            assert!(a.view().card.lines.is_empty());
        }
    }

    /// Nothing is broken then, and a report would not help (#129).
    #[test]
    fn a_full_drive_leads_to_a_stick_or_another_drive() {
        for (drives, buttons) in [(1, vec![Cmd::Stick]), (2, vec![Cmd::Stick, Cmd::Drives])] {
            let mut a = app(true, |p| p.drives.truncate(drives));
            a.receive(Event::Failed { message: "C:".into(), number: "E20", hint: Some(T::DriveUntouched) });
            assert_eq!(a.view().card.pair.iter().map(|(b, _)| b.cmd.clone()).collect::<Vec<_>>(), buttons);
            assert!(!has(&a, &Cmd::Report));
        }
    }

    #[test]
    fn valorant_players_are_told_before_the_first_setup() {
        let hint = |change: fn(&mut Pc)| {
            let a = app(true, |p| {
                p.vanguard = true;
                change(p);
            });
            a.view().card.hints.contains(&text(T::VanguardNote, Lang::De).to_string())
        };
        assert!(hint(|_| ()) && !hint(|p| p.vanguard = false));
        // They know it already, and an update changes nothing about it.
        assert!(!hint(|p| {
            installed(p);
            p.status = "in_place_ok".into();
        }));
    }

    /// The page before the restart promises that the program shows how to go on, also if the old version still works.
    #[test]
    fn an_update_that_did_not_start_is_not_silent() {
        let at = |missed: u32| {
            app(true, move |p: &mut Pc| {
                installed(p);
                (p.status, p.version, p.missed) = ("in_place_ok".into(), "v3.0.1".into(), missed);
            })
        };
        let line = |missed: u32| at(missed).view().card.lines.iter().map(|(_, l)| l.clone()).collect::<Vec<_>>();
        assert_eq!(line(0), [text(T::UpdateOptional, Lang::De)]);
        assert_eq!(line(1), [text(T::UpdateMissed, Lang::De)]);
        assert!(line(2).len() == 1 && line(2)[0].contains("GPU Unlock Setup") && !line(2)[0].contains("{0}"));
        // It froze (#117). The next try takes the older driver away first, so one sentence is enough.
        let mut frozen = at(1);
        frozen.pc.as_mut().unwrap().console_gap = true;
        assert_eq!(frozen.view().card.lines, [(crate::view::Line::Normal, text(T::UpdateFroze, Lang::De).to_string())]);
        for missed in 0..3 {
            assert!(has(&at(missed), &Cmd::Setup) && has(&at(missed), &Cmd::Measure));
        }
        // The older version rests for this start. Without the menu nothing has unlocked the card, and one click repeats it.
        let mut resting = at(1);
        let pc = resting.pc.as_mut().unwrap();
        (pc.boot, pc.boot_number) = ("MENU_NOT_STARTED", "E17");
        let card = resting.view().card;
        assert_eq!((card.head.as_str(), &card.buttons[0].cmd), (text(T::RestartAgain, Lang::De), &Cmd::Again));
    }

    #[test]
    fn a_menu_that_never_opens_is_no_dead_end() {
        let missed = |times: u32| {
            move |p: &mut Pc| {
                installed(p);
                (p.installed, p.has_log, p.status) = (false, false, "not_installed".into());
                (p.boot, p.boot_number, p.missed) = ("MENU_NOT_STARTED", "E17", times);
            }
        };
        // Once can happen. After that the same click does not help any more.
        assert_eq!(app(true, missed(1)).view().card.buttons[0].cmd, Cmd::Again);
        let mut a = app(true, missed(2));
        let v = a.view();
        assert!(v.card.lines[0].1.contains("2-mal") && v.card.under[0].contains("GPU Unlock Setup"));
        assert_eq!(v.card.pair.iter().map(|(b, _)| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Stick, Cmd::Report]);
        assert_eq!((look_of(&a, &Cmd::Again), has(&a, &Cmd::Measure)), (Some(Look::SmallLink), false));
        assert_eq!(a.press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        // The boot entries are only readable as administrator.
        assert_eq!(app(false, missed(2)).press(Cmd::Report), Action::Elevate("report".into()));
        assert_eq!(app(false, failed).press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        // An RTX 20 card can be unlocked from the boot partition of Windows, where only an administrator finds the log.
        let hidden = |p: &mut Pc| p.out_of_sight = true;
        assert_eq!(app(false, hidden).press(Cmd::Report), Action::Elevate("report".into()));
        assert_eq!(app(true, hidden).press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        // There is no log, but the report still says why. Also from the pages that the log button leads to.
        for change in [missed(1), missed(2)] {
            for found in [Event::LogNone, Event::LogDone { path: "x.zip".into(), count: 1, latest: "RUN0001.TXT".into() }] {
                let mut a = app(false, change);
                a.press(Cmd::SaveLog);
                a.receive(found.clone());
                assert!(has(&a, &Cmd::Report));
                assert_eq!(a.press(Cmd::Report), Action::Elevate("report".into()));
                let mut a = app(true, change);
                a.receive(found);
                assert_eq!(a.press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
            }
        }
        let mut a = app(false, hidden);
        a.receive(Event::LogNone);
        assert_eq!(a.press(Cmd::Report), Action::Elevate("report".into()));
        // The message of a failed job would be lost with the question of Windows.
        let mut a = app(false, missed(2));
        a.receive(Event::Failed { message: "x".into(), number: "E14", hint: None });
        assert_eq!(a.press(Cmd::Report), Action::Run(Job::Report { message: Some("x".into()), number: Some("E14"), measured: None, speed: None }));
        let mut a = app(true, |_| ());
        a.receive(Event::LogNone);
        assert!(!has(&a, &Cmd::Report));

        // Windows has encrypted the partition: removing it is the way out, and the button is there once.
        let mut a = app(true, |p| (p.has_partition, p.encrypted) = (true, true));
        let v = a.view();
        assert_eq!(v.card.lines[0].1, text(T::BitLockerPartition, Lang::De));
        assert_eq!(v.buttons().filter(|b| b.cmd == Cmd::Undo).count(), 1);
        assert_eq!(a.press(Cmd::Undo), Action::Run(Job::UndoPlan));

        // With a second partition removing deletes none, so the only ways are the one in Windows and the stick.
        let a = app(true, |p| (p.has_partition, p.encrypted, p.two_partitions) = (true, true, true));
        let v = a.view();
        assert_eq!(v.card.lines[0].1, text(T::TwoPartitions, Lang::De));
        assert!(v.card.lines[0].1.contains("Datenträgerverwaltung") && !v.card.all_buttons().any(|b| matches!(b.cmd, Cmd::Undo | Cmd::Setup)));
        assert!(v.card.all_buttons().any(|b| b.cmd == Cmd::Stick));
    }

    #[test]
    fn a_click_that_windows_does_not_carry_out_is_never_silent() {
        for page in [Page::Start, Page::LogNone, Page::Log { path: "x.zip".into(), count: 1, latest: "RUN0001.TXT".into() }, Page::Older, Page::PythonMissing, Page::StickDone] {
            let mut a = app(true, installed);
            a.page = page.clone();
            a.say(T::NotOpened);
            let shown = |a: &App| a.view().card.lines.iter().filter(|(kind, l)| *kind == crate::view::Line::Warn && l == text(T::NotOpened, Lang::De)).count();
            assert_eq!(shown(&a), 1, "{page:?}");
            a.press(Cmd::Link("https://x".into()));
            assert_eq!(shown(&a), 0);
        }
        let mut a = app(true, installed);
        a.press(Cmd::Dashboard);
        a.receive(Event::NotOpened);
        assert!(a.page == Page::Start && a.view().card.lines.iter().any(|(_, l)| l == text(T::NotOpened, Lang::De)));
    }

    #[test]
    fn a_small_problem_of_the_setup_is_shown() {
        let mut a = app(true, |_| ());
        a.press(Cmd::Setup);
        a.receive(Event::SetupDone { installed: true, by_itself: true, needs: None, gsp_failed: false, letter_stays: true, bitlocker: Lock::None });
        assert!(a.view().card.lines.iter().any(|(_, l)| l == text(T::LetterStays, Lang::De)));
    }

    #[test]
    fn support_is_only_offered_for_cards_that_can_work() {
        let other = |no_tensor: bool| app(false, move |p| {
            (p.cards[0].supported, p.cards[0].no_tensor) = (false, no_tensor);
            p.boot = "UNKNOWN";
        });
        let mut a = other(false);
        assert!(has(&a, &Cmd::Report));
        assert_eq!(a.press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        let mut uninstalled = app(false, |p| p.boot = "UNKNOWN");
        assert_eq!(uninstalled.press(Cmd::Report), Action::Run(Job::Report { message: None, number: None, measured: None, speed: None }));
        let a = other(true);
        assert!(!has(&a, &Cmd::Report) && has(&a, &Cmd::Stick) && a.view().card.lines[0].1.contains("Tensor"));
    }

    #[test]
    fn at_most_two_hints_stand_below_the_setup() {
        // BitLocker, the ASRock board, Fast Boot, laptop, Modern Standby: the first two that apply.
        let hints = |on: [bool; 5], boot: &'static str| {
            let a = app(true, |p| {
                if on[1] {
                    p.board = crate::plan::Board::new("ASRock", "B760M PG Lightning/D4");
                }
                (p.bitlocker, p.fast_boot, p.laptop, p.modern_standby, p.boot) = (on[0], on[2], on[3], on[4], boot);
                p.switches = vec![(Switch::Awake, false)];
            });
            assert!(a.view().card.under.is_empty());
            a.view().card.hints
        };
        let is = |keys: &[T]| keys.iter().map(|&k| text(k, Lang::De).to_string()).collect::<Vec<_>>();
        use T::*;
        assert_eq!(hints([true; 5], "UNKNOWN"), is(&[LockPaused, BoardB760mTip]));
        // The board already has its own line about Fast Boot.
        assert_eq!(hints([false, true, true, false, false], "UNKNOWN"), is(&[BoardB760mTip]));
        assert_eq!(hints([false, false, true, true, true], "UNKNOWN"), is(&[FastBootNote, LaptopChargerTip]));
        assert_eq!(hints([false, false, false, true, true], "UNKNOWN"), is(&[LaptopChargerTip, ModernStandby]));
        // Only a start that did not work brings up the BIOS (#115, #121).
        for boot in ["FAILED", "CSM_STOPPED", "AUTO_DISABLED"] {
            let a = app(true, |p| {
                installed(p);
                (p.boot, p.boot_number, p.laptop) = (boot, "E02", true);
            });
            assert_eq!(a.view().card.hints, is(&[LaptopMuxTip]), "{boot}");
        }
        // Awake already, so there is nothing to show after the setup.
        assert!(app(true, |p| (p.laptop, p.switches) = (true, vec![(Switch::Awake, true)])).view().card.hints.is_empty());
        // Unlocked with a stick, so the graphics mode is right and Fast Boot did no harm on this board.
        assert_eq!(hints([false, true, false, true, true], "UNLOCKED"), is(&[ModernStandby]));
        assert!(hints([false; 5], "UNKNOWN").is_empty());
    }

    #[test]
    fn a_damaged_file_gets_copied_again_with_one_click() {
        let broken = |on_stick: bool, more: fn(&mut Pc)| {
            app(true, |p| {
                installed(p);
                (p.boot, p.boot_number, p.damaged) = ("FAILED", "E02", Some(on_stick));
                more(p);
            })
        };
        let mut a = broken(false, |p| p.laptop = true);
        let card = a.view().card;
        assert_eq!(card.head, "Eine Datei ist beschädigt");
        // Neither another restart nor the BIOS would help.
        assert!(card.hints.is_empty() && card.lines.len() == 1 && card.inline.is_some() && !has(&a, &Cmd::Restart) && !has(&a, &Cmd::Setup));
        assert_eq!(card.pair.iter().map(|(b, _)| b.cmd.clone()).collect::<Vec<_>>(), [Cmd::Prepare, Cmd::Report]);
        assert_eq!(a.press(Cmd::Prepare), Action::Run(Job::Setup { drive: None, release: None, how: How::OnceMore }));
        a.receive(setup_done(None, Lock::None));
        assert!(matches!(a.page, Page::SetupDone { .. }) && has(&a, &Cmd::Restart));
        // On a stick the stick gets new files, not the PC.
        let mut stick = broken(true, |_| ());
        assert_eq!(stick.view().card.pair[0].0.cmd, Cmd::Stick);
        assert_eq!(stick.press(Cmd::Stick), Action::Run(Job::Sticks));
        // A version that has worked here stays within reach.
        assert!(has(&broken(false, |p| p.worked = Some(Worked { version: "v2.6.0".into(), date: (2026, 12, 21) })), &Cmd::OlderPc("v2.6.0", false)));
        // Copied, and only the restart is missing.
        assert!(!has(&broken(false, |p| p.prepared = true), &Cmd::Report));
    }

    #[test]
    fn after_the_fast_boot_race_the_bios_comes_first() {
        let race = app(true, |p| {
            installed(p);
            p.board = crate::plan::Board::new("ASRock", "B760M PG Lightning/D4");
            p.fast_boot = true;
            (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
        });
        let rv = race.view();
        assert_eq!(rv.card.pair[0].0.cmd, Cmd::Bios(Topic::FastBoot));
        assert_eq!(rv.card.pair[1].0.cmd, Cmd::Report);
        assert!(rv.card.under.is_empty() && rv.card.hints.is_empty() && rv.card.foot.unwrap().left.is_none());

        // An older version did not work, so this one is offered too. The page already says what to do in the BIOS.
        let mut older = app(true, |p| {
            failed(p);
            (p.status, p.version) = ("in_place_ok".into(), "v3.0.1".into());
            (p.fast_boot, p.laptop, p.bitlocker) = (true, true, true);
            (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
        });
        let card = older.view().card;
        assert_eq!(card.hints, [text(T::LockPaused, Lang::De)]);
        let foot = card.foot.unwrap();
        assert_eq!(foot.right.unwrap().text, "Zurück zur 2.6");
        let update = foot.left.unwrap();
        assert_eq!(update.text, format!("Auf {} aktualisieren", crate::plan::short(gpu_unlock::model::FIRMWARE_TAG)));
        assert!(matches!(older.press(update.cmd), Action::Run(Job::Setup { .. })));
    }

    #[test]
    fn undo_lists_everything_before_it_starts() {
        let mut a = app(true, installed);
        assert_eq!(a.press(Cmd::UndoNow), Action::None);
        assert_eq!(a.press(Cmd::Undo), Action::Run(Job::UndoPlan));
        let plan = UndoPlan { action: "delete".into(), size_mb: 512, grow: "D".into(), ..UndoPlan::default() };
        a.receive(Event::UndoPlan(plan.clone()));
        let v = a.view();
        assert!(v.card.lines.iter().any(|(_, l)| l.contains("512 MB")) && v.card.lines.iter().any(|(_, l)| l.contains("Laufwerk D:")));
        assert_eq!(v.card.buttons[0].cmd, Cmd::Back);
        assert_eq!(a.press(Cmd::UndoNow), Action::Run(Job::Undo(plan)));
    }

    #[test]
    fn words_for_the_second_start_come_back_as_the_same_command() {
        for word in ["again", "prepare", "newest", "report", "older-pc-v2.6.0", "older-report-v2.6.0", "older-stick-v2.4.1", "setup", "stick", "undo", "log", "update", "dashboard", "bios", "unlock-off", "gsp-on"] {
            assert_eq!(Cmd::from_word(word).unwrap().word().as_deref(), Some(word));
        }
        assert!(Cmd::from_word("older-pc-v2.5.0").is_none());
        assert!(Cmd::from_word("format").is_none() && Cmd::UndoNow.word().is_none());
        let mut a = app(false, |_| ());
        a.press(Cmd::PickDrive("C".into()));
        assert_eq!(a.arguments(Some("setup")), ["--lang", "de", "--do", "setup", "--drive", "C"]);
    }

    #[test]
    fn repair_and_resume_always_recheck_the_current_state() {
        let mut a=app(true,|_|{});
        assert!(matches!(a.press(Cmd::Setup),Action::Run(Job::Setup{..})));
        a.receive(Event::Progress(T::DoCopy,Some(0.75)));
        a.receive(Event::Failed{message:"copy".into(),number:"E14",hint:None});
        assert!(has(&a,&Cmd::Retry));
        assert!(matches!(a.press(Cmd::Retry),Action::Run(Job::Setup{..})));
        a.receive(Event::Failed{message:"file".into(),number:"E15",hint:None});
        assert!(has(&a,&Cmd::Update));
        assert!(matches!(a.press(Cmd::Update),Action::Run(Job::Load{then:None,..})));
        assert_eq!(a.receive(Event::Loaded("local-package".into())),Action::None);
        a.receive(Event::Failed{message:"undo".into(),number:"E22",hint:None});
        assert_eq!(a.press(Cmd::Undo),Action::Run(Job::UndoPlan));
    }

    #[test]
    fn power_plan_refresh_keeps_the_speed_result_and_respects_pending_changes() {
        let mut a = app(true,|p| {installed(p);p.laptop=true;});
        let update = |active,background| Event::Guard {active,partial:!active,aspm:Some(if active {0} else {2}),background};
        a.receive(update(true,false));
        a.receive(Event::Speed(speed(15.5,"STOCK")));
        assert!(a.can_read_guard());
        a.receive(update(false,true));
        assert!(a.view().card.lines.iter().any(|(_,t)| t==text(T::PlanChanged,Lang::De)));
        assert_eq!(a.speed.as_ref().unwrap().unlocked(),Some(false));
        a.press(Cmd::Toggle(Switch::Awake,true));
        a.receive(update(true,true));
        assert!(a.waiting && a.pc.as_ref().unwrap().guard_partial);
        a.receive(update(true,false));
        assert!(!a.waiting && !a.pc.as_ref().unwrap().guard_partial);
        assert!(a.pc.as_ref().unwrap().switches.contains(&(Switch::Awake,true)));
    }

    #[test]
    fn stock_measurement_does_not_hide_driver_order_hint_and_ambiguous_probe_is_not_a_bios_instruction() {
        let mut a=app(true,|p| {installed(p);p.driver_without_log=true;p.boot="UNKNOWN";p.boot_number="E12";});
        a.receive(Event::Speed(speed(35.5,"STOCK")));
        assert!(a.view().card.lines.iter().any(|(_,t)| t.contains("Ultra Fast")));
        let a=app(true,|p| {installed(p);p.uncertain_csm=true;p.boot="CSM_STOPPED";});
        let v=a.view();
        assert_eq!(v.card.head,text(T::ProbeStopped,Lang::De));
        assert_eq!(v.card.pair.iter().map(|(b,_)| b.cmd.clone()).collect::<Vec<_>>(),[Cmd::Stick,Cmd::Report]);
        assert!(v.tools.iter().any(|b| b.cmd==Cmd::SaveLog) && !v.card.lines.iter().any(|(_,t)| t.contains('#')));
        assert!(!has(&a,&Cmd::Bios(Topic::Csm)));
    }

    #[test]
    fn after_the_stop_of_an_older_menu_the_card_can_be_set_up_at_once() {
        // `pc::this_start` turns that stop into an unknown start with a log (#121).
        let new = |p: &mut Pc| (p.installed, p.status, p.has_log, p.boot, p.boot_number) = (false, "not_installed".into(), true, "UNKNOWN", "E12");
        let a = app(true, new);
        assert!(has(&a, &Cmd::Setup) && !has(&a, &Cmd::Bios(Topic::Csm)));
        assert_ne!(a.view().card.head, text(T::ProbeStopped, Lang::De));
        // The partition of that try is still there and is used again.
        let a = app(true, |p| { new(p); p.has_partition = true; });
        assert!(has(&a, &Cmd::Setup));
        // An older setup that still unlocks gets the normal update.
        let a = app(true, |p| { new(p); installed(p); p.status = "in_place_ok".into(); });
        assert!(has(&a, &Cmd::Setup));
    }

    #[test]
    fn blackwell_and_missing_boot_log_have_targeted_advice() {
        let black = app(true,|p| {p.cards[0].supported=false; p.blackwell_only=true;});
        let v = black.view();
        assert!(!v.card.all_buttons().any(|b| b.cmd==Cmd::Report));
        assert!(v.card.lines.iter().any(|(_,t)| t.contains("Blackwell")));
        for driver in [true,false] {
            let a = app(true,|p| {installed(p);p.boot="UNKNOWN";p.boot_number="E12";p.driver_without_log=driver;p.fast_boot=false;});
            assert_eq!(a.view().card.lines.iter().any(|(_,t)| t.contains("Ultra Fast")),driver);
            assert_eq!(a.view().card.head,text(T::BootUnknown,Lang::De));
        }
    }

    #[test]
    fn a_missing_key_is_the_only_advice_on_its_page() {
        let of = |boot: &'static str, key_missing: bool| {
            let a = app(true, |p| {
                installed(p);
                (p.status, p.boot, p.boot_number) = ("up_to_date".into(), boot, "E12");
                (p.has_log, p.driver_without_log, p.key_missing) = (false, true, key_missing);
            });
            let lines: Vec<String> = a.view().card.lines.iter().map(|(_, l)| l.clone()).collect();
            (lines.iter().any(|l| l == text(T::KeyMissing, Lang::De)), lines.iter().any(|l| l == text(T::DriverBoot, Lang::De)))
        };
        for boot in ["UNKNOWN", "MENU_NOT_STARTED"] {
            assert_eq!(of(boot, true), (true, false), "{boot}");
            assert_eq!(of(boot, false), (false, true), "{boot}");
        }
    }

    #[test]
    fn laptop_e11_and_defender_225_show_plain_advice() {
        let mut laptop = app(true, |p| {
            installed(p);
            (p.boot, p.boot_number, p.laptop) = ("UNLOCKED", "", true);
        });
        laptop.receive(Event::Speed(speed(31.0, "STOCK")));
        let lv = laptop.view();
        assert!(lv.card.lines.iter().any(|(_, l)| l == text(T::LaptopResetTip, Lang::De)));
        assert_eq!(lv.card.inline.as_ref().map(|b| b.text.as_str()), Some("Fehler E11: Was heißt das?"));
        assert!(lv.switches.iter().any(|s| s.title == text(T::SwAwake, Lang::De)));

        // A desktop keeps the standard restart advice.
        let mut desktop = app(true, installed);
        desktop.receive(Event::Speed(speed(31.0, "STOCK")));
        assert!(desktop.view().card.lines.iter().any(|(_, l)| l == text(T::WhyRestart, Lang::De)));

        // Windows Defender false positive (os error 225) in setup errors and speed test.
        let mut failed = app(true, installed);
        failed.receive(Event::Failed { message: "Cannot open bin\\gpu-unlock.exe (os error 225)".into(), number: "E14", hint: None });
        assert!(failed.view().card.lines.iter().any(|(_, l)| l == text(T::DefenderBlocked, Lang::De)));

        let mut normal_e14 = app(true, installed);
        normal_e14.receive(Event::Failed { message: "disk full (112)".into(), number: "E14", hint: None });
        assert!(normal_e14.view().card.lines.iter().any(|(_, l)| l == text(T::NotDone, Lang::De)));

        let mut spd_err = app(true, installed);
        spd_err.receive(Event::Speed(SpeedReport { ok: false, gpus: Vec::new(), error: Some("spawn failed (os error 225)".into()) }));
        assert!(spd_err.view().card.lines.iter().any(|(_, l)| l == text(T::DefenderBlocked, Lang::De)));

        // It can also block a file of the download. The two ways on stay.
        let mut download = app(true, installed);
        download.receive(Event::Failed { message: "x.efi: (os error 225)".into(), number: "E21", hint: Some(T::LoadFailed) });
        assert_eq!(download.view().card.lines[0].1, text(T::DefenderBlocked, Lang::De));
        assert!(has(&download, &Cmd::Retry));
        assert_eq!(download.view().card.pair[0].1, "");
        // Another number that only starts the same.
        let mut other = app(true, installed);
        other.receive(Event::Failed { message: "no connection (os error 2250)".into(), number: "E14", hint: None });
        assert_eq!(other.view().card.lines[0].1, text(T::NotDone, Lang::De));
    }

    /// The window starts again as administrator, with the PC as it is and what the first one hands over.
    fn as_admin(first: &App, word: &str) -> App {
        let args = first.arguments(Some(word));
        let at = args.iter().position(|a| a == "--speed").expect("--speed");
        let mut second = App::new(Lang::De, true, first.files.clone());
        (second.pc, second.page) = (first.pc.clone(), Page::Start);
        second.speed = serde_json::from_str(&args[at + 1]).ok();
        second
    }

    #[test]
    fn a_measured_speed_survives_the_second_start_as_administrator() {
        // A laptop fell back to stock speed, and the switch from the tip needs administrator rights (#105).
        let mut a = app(false, |p| {
            installed(p);
            p.laptop = true;
        });
        assert!(!a.arguments(None).contains(&"--speed".to_string()));
        a.receive(Event::Speed(speed(31.0, "STOCK")));
        let Action::Elevate(word) = a.press(Cmd::Toggle(Switch::Awake, true)) else { panic!("no question") };
        let mut b = as_admin(&a, &word);
        let states = b.pc.as_ref().unwrap().switches.iter().map(|&(s, on)| (s, on || s == Switch::Awake)).collect();
        b.receive(Event::Toggled(Switch::Awake, states));
        let card = b.view().card;
        assert_eq!(card.head, text(T::NotUnlocked, Lang::De));
        assert!(card.lines.iter().any(|(_, l)| l == text(T::LaptopAwakeOn, Lang::De)));
        assert!(has(&b, &Cmd::Restart));

        // The report about an RTX 20 card must not say "unlocked" only because the log can be read now (#99).
        let mut a = app(false, |p| p.out_of_sight = true);
        a.receive(Event::Speed(speed(31.0, "STOCK")));
        let Action::Elevate(word) = a.press(Cmd::Report) else { panic!("no question") };
        let mut b = as_admin(&a, &word);
        let Action::Run(Job::Report { measured, speed, .. }) = b.press(Cmd::Report) else { panic!("no report") };
        assert_eq!((measured, speed.as_deref()), (Some(false), Some("31.0 TFLOPS, 98%, stock")));
    }

    #[test]
    fn the_window_and_the_report_have_the_same_number() {
        for (boot, number, measured, expected) in [
            ("UNLOCKED", "", Some(false), "E11"),
            ("UNKNOWN", "E12", Some(false), "E11"),
            ("UNKNOWN", "E12", None, "E12"),
            ("UNLOCKED_BEFORE_SLEEP", "E13", Some(false), "E13"),
            ("SKIPPED_ONCE", "E05", Some(false), "E05"),
        ] {
            let mut a = app(true, |p| {
                installed(p);
                (p.boot, p.boot_number) = (boot, number);
            });
            if measured.is_some() {
                a.receive(Event::Speed(speed(31.0, "STOCK")));
            }
            assert_eq!(a.pc.as_ref().unwrap().number(measured), expected);
            assert!(a.view().card.inline.unwrap().text.contains(expected), "{boot} {measured:?}");
        }
    }
}
