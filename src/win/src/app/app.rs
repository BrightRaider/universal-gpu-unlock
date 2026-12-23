//! The state of the window and what it shows. No system calls here, so the tests can click through it.
use crate::plan::{is_newer, make_plan, Offer, Pc, Plan, Step, Switch};
use crate::texts::{fill, text, Lang, T};
use gpu_unlock::gpu_speed::SpeedReport;
use gpu_unlock::model::VERSION_TAG;
use std::path::PathBuf;

pub const PAGE: &str = "https://brightraider.github.io/universal-gpu-unlock/";
pub const RELEASES: &str = "https://github.com/BrightRaider/universal-gpu-unlock/releases/latest";
const ISSUES: &str = "https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose";
const PYTHON: &str = "https://www.python.org/downloads/";
const PROJECTS: [(&str, T, &str); 3] = [
    ("BrightRaider", T::ProjectDisplay, "https://github.com/BrightRaider/BrightRaider"),
    ("CoreCurve", T::ProjectRyzen, "https://github.com/BrightRaider/CoreCurve"),
    ("GitHub", T::ProjectAll, "https://github.com/BrightRaider"),
];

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    SecureBoot,
    FastBoot,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Setup,
    Measure,
    Dashboard,
    Stick,
    PickStick(usize),
    WriteStick,
    JoinStick,
    JoinStickNow,
    SaveLog,
    ShowLog,
    Bios(Topic),
    BiosNow,
    Undo,
    UndoNow,
    Toggle(Switch, bool),
    Restart,
    RestartToStick,
    Drives,
    PickDrive(String),
    Load,
    Update,
    Language(Lang),
    Link(String),
    Back,
}

impl Cmd {
    /// The word after `--do` when the program starts itself again as administrator.
    pub fn word(&self) -> Option<String> {
        Some(match self {
            Cmd::Setup => "setup".into(),
            Cmd::Stick => "stick".into(),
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
        let fixed = [Cmd::Setup, Cmd::Stick, Cmd::Undo, Cmd::SaveLog, Cmd::Update, Cmd::Dashboard, Cmd::BiosNow];
        let toggles = Switch::ALL.iter().flat_map(|&s| [Cmd::Toggle(s, true), Cmd::Toggle(s, false)]);
        fixed.into_iter().chain(toggles).find(|c| c.word().as_deref() == Some(word))
    }

    /// These change something on the PC. SaveLog only needs it if the log is on a protected partition.
    fn needs_admin(&self) -> bool {
        matches!(self, Cmd::Setup | Cmd::Stick | Cmd::Undo | Cmd::BiosNow | Cmd::Toggle(..))
    }

    fn needs_files(&self) -> bool {
        matches!(self, Cmd::Stick | Cmd::Dashboard)
    }
}

/// Work that runs in the background.
#[derive(Debug, Clone, PartialEq)]
pub enum Job {
    LookAtPc,
    LookForRelease,
    Setup { drive: Option<String>, release: Option<Release> },
    Measure,
    Dashboard,
    Sticks,
    WriteStick(Stick),
    JoinStick(Stick),
    SaveLog,
    UndoPlan,
    Undo(UndoPlan),
    Toggle(Switch, bool),
    /// Get the files. If the release is newer, its program takes over and goes on with the word `then`.
    Load { release: Option<Release>, then: Option<String> },
    BiosNow,
}

impl Job {
    /// The window must not be closed in the middle of these.
    pub fn is_critical(&self) -> bool {
        matches!(self, Job::Setup { .. } | Job::WriteStick(_) | Job::JoinStick(_) | Job::Undo(_) | Job::Toggle(..))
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
    ShowFile(PathBuf),
    Restart { to_stick: bool },
    Close,
}

/// Messages from the background.
#[derive(Debug, Clone)]
pub enum Event {
    Pc(Box<Pc>),
    Release(Option<Release>),
    Progress(T, Option<f32>),
    SetupDone { installed: bool, by_itself: bool, gsp_failed: bool },
    /// The plan is a different one with administrator rights, so the start page shows it.
    LookAgain(Box<Pc>),
    DrivesChanged(Box<Pc>),
    Speed(SpeedReport),
    Sticks(Vec<Stick>),
    StickDone,
    StickJoined,
    LogDone { path: PathBuf, clipboard: String },
    LogNone,
    NeedsAdmin(Cmd),
    UndoPlan(UndoPlan),
    UndoDone,
    Toggled(Switch, Vec<(Switch, bool)>),
    Loaded(PathBuf),
    /// The setup has downloaded the files and goes on.
    Files(PathBuf),
    /// Another window has taken over.
    Leave,
    DashboardOpen,
    PythonMissing,
    BiosFailed,
    RestartFailed,
    Failed { message: String, number: &'static str, hint: Option<T> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Start,
    Working(T, Option<T>, Option<f32>),
    SetupDone { installed: bool, by_itself: bool, gsp_failed: bool },
    Drives,
    Sticks(Vec<Stick>),
    Stick(Stick),
    JoinStick(Stick),
    StickDone,
    StickJoined,
    Bios(Topic),
    Log(PathBuf),
    LogNone,
    Undo(UndoPlan),
    UndoDone,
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
    /// The only stick was opened without a list.
    one_stick: bool,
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
            one_stick: false,
        }
    }

    fn working(&mut self, head: T, why: Option<T>, job: Job) -> Action {
        self.page = Page::Working(head, why, None);
        Action::Run(job)
    }

    fn plan(&self) -> Option<Plan> {
        self.pc.as_ref().map(make_plan)
    }

    fn is_busy(&self) -> bool {
        self.waiting || matches!(self.page, Page::Working(..))
    }

    /// Only a release that is newer than this program.
    fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| is_newer(VERSION_TAG, &r.tag))
    }

    fn chosen_drive(&self) -> Option<String> {
        let drives = &self.pc.as_ref()?.drives;
        let chosen = drives.iter().find(|d| Some(&d.letter) == self.drive.as_ref());
        chosen.or(drives.first()).map(|d| d.letter.clone())
    }

    /// The setup may only shrink a drive that the user has seen on the start page.
    fn drive_was_shown(&self) -> bool {
        let needed = self.plan().is_some_and(|p| p.steps.contains(&Step::Partition));
        !needed || self.drive.is_some() && self.chosen_drive() == self.drive
    }

    /// What a second start of this program has to know: the language and the chosen drive.
    pub fn arguments(&self, word: Option<&str>) -> Vec<String> {
        let mut args = vec!["--lang".to_string(), self.lang.code().into()];
        args.extend(word.iter().flat_map(|w| ["--do".to_string(), w.to_string()]));
        args.extend(self.chosen_drive().iter().flat_map(|d| ["--drive".to_string(), d.clone()]));
        args
    }

    fn page_url(&self, number: &str) -> String {
        let board = self.pc.as_ref().map(|p| p.board.slug).unwrap_or_default();
        let board = if board.is_empty() { String::new() } else { format!("&board={board}") };
        let anchor = if number.is_empty() { String::new() } else { format!("#{number}") };
        format!("{PAGE}?lang={}{board}{anchor}", self.lang.code())
    }

    pub fn press(&mut self, cmd: Cmd) -> Action {
        // Nothing may be started twice.
        if self.is_busy() && !matches!(cmd, Cmd::Language(_) | Cmd::Link(_)) {
            return Action::None;
        }
        self.note = None;
        if cmd.needs_admin() && !self.admin {
            self.page = Page::Working(T::AskWindows, None, None);
            return Action::Elevate(cmd.word().unwrap_or_default());
        }
        if cmd.needs_files() && self.files.is_none() {
            self.page = Page::NeedFiles(cmd);
            return Action::None;
        }
        match cmd {
            Cmd::Setup => {
                let drive = self.plan().filter(|p| p.steps.contains(&Step::Partition)).and_then(|_| self.chosen_drive());
                let release = self.release.clone();
                self.working(T::Working, None, Job::Setup { drive, release })
            }
            Cmd::Measure => self.working(T::Measuring, Some(T::MeasuringWhy), Job::Measure),
            Cmd::Dashboard => {
                self.waiting = true;
                Action::Run(Job::Dashboard)
            }
            Cmd::Stick => {
                self.page = Page::Sticks(Vec::new());
                Action::Run(Job::Sticks)
            }
            Cmd::PickStick(i) => {
                if let Page::Sticks(list) = &self.page {
                    if let Some(stick) = list.get(i).cloned() {
                        self.page = Page::Stick(stick);
                    }
                }
                Action::None
            }
            Cmd::WriteStick => match self.page.clone() {
                Page::Stick(stick) if stick.can_write() => {
                    let head = if stick.action == StickAction::Copy { T::DoStick } else { T::DoFormat };
                    self.working(head, None, Job::WriteStick(stick))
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
                Page::Log(path) => Action::ShowFile(path.clone()),
                _ => Action::None,
            },
            Cmd::Bios(topic) => {
                self.page = Page::Bios(topic);
                Action::None
            }
            Cmd::BiosNow => self.working(T::BiosTitle, None, Job::BiosNow),
            Cmd::Undo => self.working(T::Checking, None, Job::UndoPlan),
            Cmd::UndoNow => match self.page.clone() {
                Page::Undo(plan) => self.working(T::DoUndo, None, Job::Undo(plan)),
                _ => Action::None,
            },
            Cmd::Toggle(switch, on) => {
                let known = self.pc.as_ref().is_some_and(|p| p.switches.iter().any(|(s, _)| *s == switch));
                self.waiting = known;
                if known { Action::Run(Job::Toggle(switch, on)) } else { Action::None }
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
                let release = self.newer().cloned();
                self.working(T::Working, None, Job::Load { release, then: None })
            }
            Cmd::Language(lang) => {
                self.lang = lang;
                Action::None
            }
            Cmd::Link(url) => Action::Open(url),
            Cmd::Back => match &self.page {
                Page::Stick(_) if !self.one_stick => self.press(Cmd::Stick),
                Page::JoinStick(stick) => {
                    self.page = Page::Stick(stick.clone());
                    Action::None
                }
                Page::Start => Action::None,
                // The state of the PC may be a different one now.
                Page::SetupDone { .. } | Page::UndoDone | Page::Failed { .. } => {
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

    pub fn receive(&mut self, event: Event) -> Action {
        // These two come from searches that run next to everything else.
        if !matches!(event, Event::Release(_) | Event::Sticks(_)) {
            self.waiting = false;
        }
        match event {
            Event::Pc(pc) => {
                self.pc = Some(*pc);
                self.page = Page::Start;
                if self.pending == Some(Cmd::Setup) && !self.drive_was_shown() {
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
            Event::Progress(head, percent) => self.page = Page::Working(head, None, percent),
            Event::SetupDone { installed, by_itself, gsp_failed } => {
                self.page = Page::SetupDone { installed, by_itself, gsp_failed }
            }
            Event::Speed(report) => {
                self.speed = Some(report);
                self.page = Page::Start;
            }
            Event::Sticks(list) => {
                // The user may have gone on already.
                if matches!(self.page, Page::Sticks(_)) {
                    self.one_stick = list.len() == 1;
                    self.page = match list.as_slice() {
                        [only] => Page::Stick(only.clone()),
                        _ => Page::Sticks(list),
                    };
                }
            }
            Event::StickDone => self.page = Page::StickDone,
            Event::StickJoined => self.page = Page::StickJoined,
            Event::LogDone { path, .. } => self.page = Page::Log(path),
            Event::LogNone => self.page = Page::LogNone,
            Event::NeedsAdmin(cmd) => return Action::Elevate(cmd.word().unwrap_or_default()),
            Event::UndoPlan(plan) => self.page = Page::Undo(plan),
            Event::UndoDone => self.page = Page::UndoDone,
            Event::Toggled(switch, states) => {
                if let Some(pc) = &mut self.pc {
                    pc.paused = states.iter().any(|(s, on)| *s == Switch::Unlock && !on);
                    pc.switches = states;
                }
                self.note = match switch {
                    Switch::Unlock | Switch::Gsp => Some(T::NextStart),
                    Switch::Sleep => Some(T::NextSignIn),
                    _ => None,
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
            Event::PythonMissing => self.page = Page::PythonMissing,
            Event::BiosFailed | Event::RestartFailed => {
                let key = if matches!(event, Event::BiosFailed) { T::BiosFailed } else { T::RestartFailed };
                self.page = Page::Failed { message: self.t(key), number: "", hint: None }
            }
            Event::Failed { message, number, hint } => {
                self.pending = None;
                self.page = Page::Failed { message, number, hint }
            }
        }
        Action::None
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

    fn title(&self, lang: Lang) -> String {
        let gb = format!("{:.0}", self.size_gb);
        fill(T::StickName, lang, &[&self.letter, &self.label, &gb]).replace("  ", " ")
    }
}

// --- What the window shows ---------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Good,
    Warn,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The one green button.
    Main,
    Blue,
    Plain,
    Danger,
    /// Text without a background.
    Link,
    /// A full-width line in a list.
    Row,
    /// Half the width, with a second line that says what it is for. True if it takes something away.
    Tile(bool),
    Switch(bool),
    Language(bool),
    /// A name and what it is, in two lines or, if true, in one.
    Project(bool),
    /// Only a blue frame, for the strip at the bottom.
    Framed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub cmd: Cmd,
    pub text: String,
    /// The second line of a tile or a project, or the state of a switch.
    pub small: String,
    /// What a screen reader says.
    pub name: String,
    pub look: Look,
}

impl Button {
    pub fn new(cmd: Cmd, text: impl Into<String>, look: Look) -> Button {
        let text = text.into();
        Button { cmd, name: text.clone(), text, small: String::new(), look }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub label: String,
    pub value: f64,
    pub good: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Normal,
    Dim,
    Warn,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardView {
    pub kicker: String,
    pub head: String,
    pub tone: Tone,
    /// Next to the headline.
    pub beside: Option<Button>,
    pub lines: Vec<(Line, String)>,
    pub bars: Vec<Bar>,
    /// Some(None) is a bar without a known end.
    pub progress: Option<Option<f32>>,
    /// The address as a QR code for the phone.
    pub qr: Option<String>,
    pub rows: Vec<Button>,
    pub buttons: Vec<Button>,
    /// To the right of the main button.
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwitchView {
    pub title: String,
    pub why: String,
    pub button: Button,
}

/// The quiet strip about BrightRaider at the bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    pub head: String,
    pub what: String,
    pub button: Button,
}

#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub by: String,
    pub help: Button,
    pub languages: Vec<Button>,
    pub card: CardView,
    pub switches: Vec<SwitchView>,
    pub tools: Vec<Button>,
    pub footer: String,
    pub footer_button: Option<Button>,
    pub strip: Option<Strip>,
    pub more: String,
    pub projects: Vec<Button>,
}

impl View {
    /// All buttons in the order of the Tab key.
    pub fn buttons(&self) -> impl Iterator<Item = &Button> {
        let c = &self.card;
        c.rows
            .iter()
            .chain(&c.buttons)
            .chain(&c.beside)
            .chain(self.switches.iter().map(|s| &s.button))
            .chain(&self.tools)
            .chain(&self.footer_button)
            .chain(self.strip.iter().map(|s| &s.button))
            .chain(&self.projects)
            .chain([&self.help])
            .chain(&self.languages)
    }
}

impl App {
    fn t(&self, key: T) -> String {
        text(key, self.lang).to_string()
    }

    fn f(&self, key: T, values: &[&str]) -> String {
        fill(key, self.lang, values)
    }

    fn button(&self, cmd: Cmd, key: T, look: Look) -> Button {
        Button::new(cmd, self.t(key), look)
    }

    fn page_card(&self, head: T, tone: Tone, lines: Vec<(Line, String)>) -> CardView {
        CardView {
            kicker: String::new(),
            head: self.t(head),
            tone,
            beside: None,
            lines,
            bars: Vec::new(),
            progress: None,
            qr: None,
            rows: Vec::new(),
            buttons: Vec::new(),
            note: String::new(),
        }
    }

    pub fn view(&self) -> View {
        let card = self.card();
        let start = self.page == Page::Start;
        let languages = Lang::ALL
            .iter()
            .map(|&l| Button::new(Cmd::Language(l), l.label(), Look::Language(l == self.lang)))
            .collect();
        // Only when the card is unlocked and there is nothing left to do or to read.
        let calm = start && card.tone == Tone::Good && card.buttons.is_empty() && card.lines.iter().all(|(kind, _)| *kind != Line::Warn);
        let strip = calm.then(|| Strip {
            head: self.t(T::StripHead),
            what: self.t(T::StripWhat),
            button: self.button(Cmd::Link(PROJECTS[0].2.into()), T::StripButton, Look::Framed),
        });
        let projects = PROJECTS[usize::from(calm)..]
            .iter()
            .map(|&(name, what, url)| {
                let mut b = Button::new(Cmd::Link(url.into()), name, Look::Project(calm));
                b.small = self.t(what);
                b.name = format!("{name}: {}", b.small);
                b
            })
            .collect();
        View {
            by: self.t(T::By),
            help: self.button(Cmd::Link(self.page_url("")), T::Help, Look::Language(false)),
            languages,
            switches: if start { self.switches() } else { Vec::new() },
            tools: if start { self.tools() } else { Vec::new() },
            footer: if start { self.footer() } else { String::new() },
            footer_button: self.newer().filter(|_| start).map(|r| {
                Button::new(Cmd::Update, self.f(T::GetNew, &[&r.tag]), Look::Link)
            }),
            strip,
            more: self.t(T::MoreFromMe),
            projects,
            card,
        }
    }

    fn footer(&self) -> String {
        if self.newer().is_some() {
            return self.f(T::ThisVersion, &[VERSION_TAG]);
        }
        if self.pc.as_ref().is_some_and(|p| !p.installed) {
            return self.t(T::NothingYet);
        }
        self.f(if self.release.is_some() { T::IsCurrent } else { T::ThisVersion }, &[VERSION_TAG])
    }

    fn switches(&self) -> Vec<SwitchView> {
        let Some(pc) = &self.pc else { return Vec::new() };
        pc.useful_switches()
            .map(|(switch, on)| {
                let (title, why) = match switch {
                    Switch::Unlock => (T::SwUnlock, T::SwUnlockWhy),
                    Switch::Hibernate => (T::SwHibernate, T::SwHibernateWhy),
                    Switch::Awake => (T::SwAwake, T::SwAwakeWhy),
                    Switch::Sleep => (T::SwSleep, T::SwSleepWhy),
                    Switch::Gsp => (T::SwGsp, T::SwGspWhy),
                };
                let mut button = Button::new(Cmd::Toggle(switch, !on), "", Look::Switch(on));
                button.small = self.t(if on { T::On } else { T::Off });
                button.name = format!("{}: {}", self.t(title), button.small);
                SwitchView { title: self.t(title), why: self.t(why), button }
            })
            .collect()
    }

    fn tools(&self) -> Vec<Button> {
        let Some(pc) = &self.pc else { return Vec::new() };
        let has_unlock = pc.installed || pc.has_partition;
        // In these cases the main button already does it.
        let stick_is_main = matches!(make_plan(pc).offer, Offer::NoSpace | Offer::NoCard | Offer::WrongCard);
        let all = [
            (!stick_is_main, Cmd::Stick, T::PrepareStick, T::PrepareStickWhy),
            (has_unlock || pc.unlocked(), Cmd::Dashboard, T::Dashboard, T::DashboardWhy),
            (true, Cmd::SaveLog, T::SaveLog, T::SaveLogWhy),
            (has_unlock, Cmd::Undo, T::Remove, T::RemoveWhy),
        ];
        all.into_iter()
            .filter(|(shown, ..)| *shown)
            .map(|(_, cmd, title, why)| {
                let look = Look::Tile(cmd == Cmd::Undo);
                let mut b = self.button(cmd, title, look);
                b.small = self.t(why);
                b.name = format!("{}: {}", b.text, b.small);
                b
            })
            .collect()
    }

    fn card(&self) -> CardView {
        let back = |key| self.button(Cmd::Back, key, Look::Plain);
        match &self.page {
            Page::Start => self.start_card(),
            Page::Working(head, why, percent) => {
                let lines = why.iter().map(|&w| (Line::Normal, self.t(w))).collect();
                let tag = self.release.as_ref().map_or(VERSION_TAG, |r| &r.tag);
                let mut card = self.page_card(*head, Tone::Plain, lines);
                card.head = self.f(*head, &[tag]);
                card.progress = Some(*percent);
                card
            }
            Page::SetupDone { installed: false, .. } => {
                let mut card = self.page_card(T::PausedOff, Tone::Good, vec![(Line::Normal, self.t(T::FromNextStart))]);
                card.buttons = vec![self.button(Cmd::Restart, T::RestartNow, Look::Main), back(T::Back)];
                card.note = self.t(T::SaveFirst);
                card
            }
            Page::SetupDone { by_itself, gsp_failed, .. } => {
                let keys = self.pc.as_ref().map_or("F8 / F11 / F12", |p| p.board.keys());
                let second = if *by_itself { T::SetupDone2 } else { T::SetupDone2Key };
                let mut lines: Vec<_> = [T::SetupDone1, second, T::SetupDone3].map(|k| (Line::Normal, self.t(k))).into();
                lines.push((Line::Dim, self.f(T::SetupNoMenu, &[keys])));
                if *gsp_failed {
                    lines.push((Line::Warn, self.t(T::GspFailed)));
                }
                let mut card = self.page_card(T::SetupDone, Tone::Good, lines);
                card.buttons = vec![self.button(Cmd::Restart, T::RestartNow, Look::Main), back(T::Back)];
                card.note = self.t(T::SaveFirst);
                card
            }
            Page::Drives => {
                let mut card = self.page_card(T::ChooseDrive, Tone::Plain, vec![(Line::Normal, self.t(T::ChooseDriveWhy))]);
                card.rows = self.pc.iter().flat_map(|p| &p.drives).map(|d| {
                    let values = [&d.letter, &d.label, &format!("{:.0}", d.free_gb), &format!("{:.0}", d.total_gb)];
                    Button::new(Cmd::PickDrive(d.letter.clone()), self.f(T::DriveItem, &values.map(|v| v.as_str())), Look::Row)
                }).collect();
                card.buttons = vec![back(T::Back)];
                card
            }
            Page::Sticks(list) if list.is_empty() => {
                let mut card = self.page_card(T::PlugIn, Tone::Plain, vec![(Line::Normal, self.t(T::PlugInWhy))]);
                card.buttons = vec![back(T::Back)];
                card
            }
            Page::Sticks(list) => {
                let mut card = self.page_card(T::WhichStick, Tone::Plain, Vec::new());
                card.rows = list.iter().enumerate()
                    .map(|(i, s)| Button::new(Cmd::PickStick(i), s.title(self.lang), Look::Row)).collect();
                card.buttons = vec![back(T::Back)];
                card
            }
            Page::Stick(stick) => self.stick_card(stick),
            Page::JoinStick(stick) => {
                let mut card = self.page_card(T::StickFormat, Tone::Bad, vec![(Line::Normal, self.t(T::StickJoinWhy))]);
                card.kicker = stick.title(self.lang);
                let erase = self.f(T::StickErase, &[&stick.letter]);
                card.buttons = vec![back(T::Cancel), Button::new(Cmd::JoinStickNow, erase, Look::Danger)];
                card
            }
            Page::StickDone => {
                let pc = self.pc.clone().unwrap_or_default();
                let mut lines = Vec::new();
                if pc.key_missing {
                    lines.push((Line::Warn, self.t(T::KeyGuide)));
                    lines.push((Line::Normal, self.f(T::KeyGuide1, &[pc.board.key_menu()])));
                    lines.push((Line::Normal, self.t(T::KeyGuide2)));
                }
                lines.push((Line::Normal, self.f(T::StickDone1, &[pc.board.keys()])));
                lines.push((Line::Normal, self.t(T::StickDone2)));
                if !pc.key_missing {
                    lines.push((Line::Dim, self.t(T::StickDone3)));
                }
                if pc.switches.contains(&(Switch::Gsp, false)) {
                    lines.push((Line::Warn, self.t(T::StickGsp)));
                }
                let mut card = self.page_card(T::StickDone, Tone::Good, lines);
                // Before the BIOS knows the key, the stick would not start.
                let (cmd, key) = if pc.key_missing { (Cmd::BiosNow, T::BiosTitle) } else { (Cmd::RestartToStick, T::RestartNow) };
                card.buttons = vec![self.button(cmd, key, Look::Main), back(T::Back)];
                card.note = self.t(T::SaveFirst);
                card
            }
            Page::StickJoined => {
                let mut card = self.page_card(T::StickJoined, Tone::Good, Vec::new());
                card.buttons = vec![back(T::Back)];
                card
            }
            Page::Bios(topic) => self.bios_card(*topic),
            Page::Log(path) => {
                let lines = vec![(Line::Normal, path.display().to_string()), (Line::Dim, self.t(T::LogNext))];
                let mut card = self.page_card(T::LogDone, Tone::Good, lines);
                card.buttons = vec![
                    self.button(Cmd::ShowLog, T::ShowFile, Look::Blue),
                    self.button(Cmd::Link(ISSUES.into()), T::AskOnGitHub, Look::Plain),
                    back(T::Back),
                ];
                card
            }
            Page::LogNone => {
                let mut card = self.page_card(T::Failed, Tone::Warn, vec![(Line::Normal, self.t(T::LogNone))]);
                card.buttons = vec![back(T::Back)];
                card
            }
            Page::Undo(plan) => self.undo_card(plan),
            Page::UndoDone => {
                let lines = vec![(Line::Normal, self.t(T::UndoDoneWhy)), (Line::Dim, self.t(T::UndoKey))];
                let mut card = self.page_card(T::UndoDone, Tone::Good, lines);
                card.buttons = vec![self.button(Cmd::Restart, T::RestartNow, Look::Main), back(T::Back)];
                card.note = self.t(T::SaveFirst);
                card
            }
            Page::NeedFiles(_) => {
                let mut card = self.page_card(T::NeedFiles, Tone::Plain, vec![(Line::Normal, self.t(T::NeedFilesWhy))]);
                card.head = self.f(T::NeedFiles, &[self.release.as_ref().map_or(VERSION_TAG, |r| &r.tag)]);
                card.buttons = vec![self.button(Cmd::Load, T::Download, Look::Main), back(T::Back)];
                card
            }
            Page::PythonMissing => {
                let lines = [T::PythonMissing1, T::PythonMissing2].map(|k| (Line::Normal, self.t(k))).into();
                let mut card = self.page_card(T::PythonMissing, Tone::Warn, lines);
                card.buttons = vec![self.button(Cmd::Link(PYTHON.into()), T::PythonGet, Look::Blue), back(T::Back)];
                card
            }
            Page::Failed { message, number, hint } => {
                let mut lines = vec![(Line::Normal, message.clone())];
                lines.extend(hint.iter().map(|&h| (Line::Dim, self.t(h))));
                let mut card = self.page_card(T::Failed, Tone::Bad, lines);
                if *hint == Some(T::LoadFailed) {
                    card.buttons.push(self.button(Cmd::Link(RELEASES.into()), T::OpenDownload, Look::Blue));
                }
                if !number.is_empty() {
                    let help = self.f(T::HelpFor, &[number]);
                    card.buttons.push(Button::new(Cmd::Link(self.page_url(number)), help, Look::Plain));
                }
                card.buttons.push(back(T::Back));
                card
            }
        }
    }

    fn bios_card(&self, topic: Topic) -> CardView {
        let (head, first, number) = match topic {
            Topic::SecureBoot => (T::BiosKey, T::BiosKey1, "E19"),
            Topic::FastBoot => (T::BiosFast, T::BiosFast1, "E10"),
        };
        let mut lines = vec![
            (Line::Normal, self.t(first)),
            (Line::Normal, self.t(T::BiosSave)),
            (Line::Dim, self.t(T::BiosPhone)),
        ];
        if topic == Topic::SecureBoot {
            lines.push((Line::Dim, self.t(T::BiosKeep)));
        }
        let mut card = self.page_card(head, Tone::Plain, lines);
        card.qr = Some(self.page_url(number));
        card.buttons = vec![
            self.button(Cmd::BiosNow, T::BiosTitle, Look::Main),
            self.button(Cmd::Back, T::Back, Look::Plain),
        ];
        card.note = self.t(T::SaveFirst);
        card
    }

    fn stick_card(&self, stick: &Stick) -> CardView {
        let back = self.button(Cmd::Back, T::Back, Look::Plain);
        let cancel = self.button(Cmd::Back, T::Cancel, Look::Plain);
        let mut card = if stick.is_own {
            self.page_card(T::Failed, Tone::Warn, vec![(Line::Normal, self.t(T::StickSame))])
        } else if stick.action == StickAction::Copy {
            let (head, copy) = if stick.prepared { (T::StickUpdate, T::CopyNew) } else { (T::StickNew, T::Copy) };
            let mut card = self.page_card(head, Tone::Plain, vec![(Line::Normal, self.t(T::StickKeeps))]);
            card.buttons.push(self.button(Cmd::WriteStick, copy, Look::Main));
            card.buttons.push(back.clone());
            if stick.is_split {
                card.buttons.push(self.button(Cmd::JoinStick, T::StickJoin, Look::Link));
            }
            card
        } else if let Some(names) = &stick.partitions {
            self.page_card(T::Failed, Tone::Warn, vec![(Line::Normal, self.f(T::StickMany, &[names]))])
        } else {
            let why = if stick.action == StickAction::Split {
                self.f(T::StickSplitWhy, &[&format!("{:.0}", (stick.size_gb - 1.0).max(1.0))])
            } else {
                self.t(T::StickFormatWhy)
            };
            let mut card = self.page_card(T::StickFormat, Tone::Bad, vec![(Line::Normal, why)]);
            if stick.looks_external {
                card.lines.push((Line::Warn, self.t(T::StickLooksBig)));
            }
            let erase = self.f(T::StickErase, &[&stick.letter]);
            card.buttons = vec![cancel, Button::new(Cmd::WriteStick, erase, Look::Danger)];
            card
        };
        card.kicker = stick.title(self.lang);
        if card.buttons.is_empty() {
            card.buttons.push(back);
        }
        card
    }

    fn undo_card(&self, plan: &UndoPlan) -> CardView {
        let mut lines = vec![(Line::Normal, self.t(T::UndoUnlock)), (Line::Normal, self.t(T::UndoWindows))];
        match (plan.action.as_str(), plan.reason.as_str()) {
            ("delete", _) => {
                lines.push((Line::Normal, self.f(T::UndoPart, &[&plan.size_mb.to_string()])));
                lines.push((Line::Normal, if plan.grow.is_empty() {
                    self.t(T::UndoFree)
                } else {
                    self.f(T::UndoGrow, &[&plan.grow])
                }));
            }
            ("keep", "many") => lines.push((Line::Warn, self.t(T::UndoMany))),
            ("keep", "foreign") => lines.push((Line::Warn, self.t(T::UndoForeign))),
            ("keep", _) => lines.push((Line::Warn, self.t(T::UndoStrange))),
            _ => (),
        }
        lines.push((Line::Dim, self.t(T::UndoFiles)));
        let mut card = self.page_card(T::UndoTitle, Tone::Plain, lines);
        card.buttons = vec![
            self.button(Cmd::Back, T::Cancel, Look::Plain),
            self.button(Cmd::UndoNow, T::Remove, Look::Danger),
        ];
        card
    }

    fn start_card(&self) -> CardView {
        let Some(pc) = &self.pc else {
            return self.page_card(T::Checking, Tone::Plain, Vec::new());
        };
        let plan = make_plan(pc);
        let measured = self.speed.as_ref().and_then(|s| s.unlocked());
        let unlocked = measured.unwrap_or(pc.unlocked());
        let (head, tone) = match plan.offer {
            Offer::Ready | Offer::Older | Offer::Replace if unlocked => (T::Unlocked, Tone::Good),
            Offer::Ready => (T::Ready, Tone::Plain),
            Offer::Older => (T::IsOlder, Tone::Plain),
            Offer::Replace => (T::IsOld, Tone::Plain),
            Offer::SwitchedOff => (T::IsOff, Tone::Warn),
            Offer::Paused => (T::IsPaused, Tone::Warn),
            Offer::Done if unlocked => (T::Unlocked, Tone::Good),
            Offer::Done => (T::NotUnlocked, Tone::Bad),
            Offer::NoCard => (T::NoCard, Tone::Warn),
            Offer::WrongCard => (T::WrongCard, Tone::Warn),
            Offer::SecureBoot | Offer::FastBoot | Offer::OldBios | Offer::NoSpace => (T::OneThing, Tone::Warn),
        };
        let mut card = self.page_card(head, tone, Vec::new());
        card.kicker = pc.cards.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");

        let normal = |key: T| (Line::Normal, self.t(key));
        // These are headlines too, so the full stop is not in the text.
        let sentence = |key: T| (Line::Normal, self.t(key) + if self.lang == Lang::Zh { "。" } else { "." });
        let mut number = "";
        let main = match plan.offer {
            Offer::Ready => {
                let (why, button) = if unlocked { (T::ByStick, T::SetUpAlways) } else { (T::CardWorks, T::SetUp) };
                card.lines.push(normal(why));
                Some((Cmd::Setup, button))
            }
            Offer::Older => {
                if unlocked {
                    card.lines.push(sentence(T::IsOlder));
                }
                card.lines.push((Line::Normal, self.f(T::ToThis, &[VERSION_TAG])));
                Some((Cmd::Setup, T::Refresh))
            }
            Offer::Replace => {
                if unlocked {
                    card.lines.push(sentence(T::IsOld));
                }
                card.lines.push(normal(T::IsOldWhy));
                Some((Cmd::Setup, T::Replace))
            }
            Offer::SwitchedOff => {
                card.lines.push(normal(if pc.boot == "AUTO_DISABLED" { T::WhyThree } else { T::IsOffWhy }));
                number = if pc.boot == "AUTO_DISABLED" { "E08" } else { "" };
                Some((Cmd::Setup, T::SwitchOn))
            }
            Offer::Paused => {
                card.lines.push(normal(T::IsPausedWhy));
                if unlocked {
                    card.lines.push(normal(T::StillOn));
                }
                Some((Cmd::Setup, T::SwitchOn))
            }
            Offer::Done if unlocked => None,
            Offer::Done => {
                let keys = pc.board.keys();
                if measured == Some(false) {
                    card.lines.push(normal(T::StockSpeed));
                }
                match pc.boot {
                    "MENU_NOT_STARTED" => card.lines.push((Line::Normal, self.f(T::WhyMenu, &[keys]))),
                    "SKIPPED_ONCE" => card.lines.push(normal(T::WhySkipped)),
                    "UNLOCKED_BEFORE_SLEEP" if measured.is_none() => {
                        card.head = self.t(T::OneThing);
                        card.tone = Tone::Warn;
                        card.lines.push(normal(T::WhySlept));
                    }
                    _ => card.lines.push(normal(T::WhyRestart)),
                }
                number = pc.boot_number;
                Some((Cmd::Restart, T::RestartNow))
            }
            Offer::SecureBoot => {
                card.lines.push(normal(T::KeyMissing));
                number = "E19";
                Some((Cmd::Bios(Topic::SecureBoot), T::ShowMe))
            }
            Offer::FastBoot => {
                card.lines.push(normal(T::FastBoot));
                number = "E10";
                Some((Cmd::Bios(Topic::FastBoot), T::ShowMe))
            }
            Offer::OldBios => {
                card.lines.push(normal(T::OldBios));
                Some((Cmd::Link(self.page_url("E18")), T::ShowMe))
            }
            Offer::NoSpace => {
                card.lines.push(normal(T::NoSpace));
                number = "E20";
                Some((Cmd::Stick, T::TakeStick))
            }
            Offer::NoCard | Offer::WrongCard => {
                card.lines.push(normal(T::OtherPc));
                Some((Cmd::Stick, T::PrepareStick))
            }
        };

        // A setup that was confirmed but did not start is the more important news.
        if plan.steps.contains(&Step::Install) && pc.boot == "MENU_NOT_STARTED" {
            card.lines.insert(0, (Line::Warn, self.f(T::WhyMenu, &[pc.board.keys()])));
            number = "E17";
        }
        if plan.steps.contains(&Step::Partition) {
            if let Some(drive) = self.chosen_drive() {
                card.lines.push((Line::Dim, self.f(T::DriveGives, &[&drive])));
            }
        }
        if plan.steps.contains(&Step::Install) {
            let notes = [(pc.bitlocker, T::BitLocker), (pc.modern_standby, T::ModernStandby), (pc.fast_boot, T::FastBootNote)];
            card.lines.extend(notes.iter().filter(|(on, _)| *on).map(|&(_, key)| (Line::Warn, self.t(key))));
        }
        self.add_speed(&mut card, pc);
        card.lines.extend(self.note.map(|n| (Line::Warn, self.t(n))));

        if let Some((cmd, key)) = main {
            card.note = match cmd {
                Cmd::Setup if plan.steps.contains(&Step::Install) => self.setup_note(),
                Cmd::Restart => self.t(T::SaveFirst),
                _ => String::new(),
            };
            card.buttons.push(self.button(cmd, key, Look::Main));
        }
        if !number.is_empty() {
            let help = self.f(T::HelpFor, &[number]);
            card.buttons.push(Button::new(Cmd::Link(self.page_url(number)), help, Look::Plain));
        }
        if plan.steps.contains(&Step::Partition) && pc.drives.len() > 1 {
            card.buttons.push(self.button(Cmd::Drives, T::OtherDrive, Look::Link));
        }
        if pc.cards.iter().any(|c| c.supported) {
            card.beside = Some(self.button(Cmd::Measure, T::Measure, Look::Blue));
        }
        card
    }

    fn setup_note(&self) -> String {
        if self.files.is_some() {
            return self.t(T::NoteSetup);
        }
        match &self.release {
            Some(r) => self.f(T::NoteLoad, &[&r.tag, &format!("{:.0}", r.size as f64 / 1048576.0)]),
            None => self.t(T::NoteLoadPlain),
        }
    }

    fn add_speed(&self, card: &mut CardView, pc: &Pc) {
        let Some(report) = &self.speed else { return };
        if let Some(error) = &report.error {
            card.lines.push((Line::Warn, error.clone()));
        }
        let several = report.gpus.len() > 1;
        for gpu in &report.gpus {
            let value = gpu.matmul_tflops.unwrap_or(gpu.tensor_tflops);
            let unlocked = gpu.verdict == "UNLOCKED";
            if let Some(before) = pc.before.filter(|_| !several && unlocked) {
                card.bars.push(Bar { label: self.t(T::Before), value: before, good: false });
            }
            let label = if several { gpu.name.replace("NVIDIA GeForce ", "") } else { self.t(T::Now) };
            card.bars.push(Bar { label, value, good: unlocked });
        }
        if report.gpus.iter().any(|g| g.busy) {
            card.lines.push((Line::Warn, self.t(T::Busy)));
        } else if report.ok && report.unlocked().is_none() {
            card.lines.push((Line::Warn, self.t(T::Unsure)));
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::plan::sample_pc;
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
            is_split: false,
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
        pc.has_log = true;
        pc.boot = "UNLOCKED";
        pc.boot_number = "";
        pc.before = Some(149.0);
        pc.switches = vec![(Switch::Unlock, true), (Switch::Hibernate, false), (Switch::Awake, false), (Switch::Sleep, false)];
    }

    fn has(app: &App, cmd: &Cmd) -> bool {
        app.view().buttons().any(|b| b.cmd == *cmd)
    }

    fn release(tag: &str) -> Release {
        Release { tag: tag.into(), url: String::new(), size: 92_000_000, sha256: String::new() }
    }

    #[test]
    fn setup_asks_windows_first_and_keeps_the_drive_that_was_shown() {
        let mut a = app(false, |_| ());
        assert!(a.view().card.lines.iter().any(|(_, l)| l.contains("Laufwerk D:")));
        assert_eq!(a.press(Cmd::Drives), Action::None);
        assert_eq!(a.press(Cmd::PickDrive("C".into())), Action::None);
        assert!(a.view().card.lines.iter().any(|(_, l)| l.contains("Laufwerk C:")));
        assert_eq!(a.press(Cmd::Setup), Action::Elevate("setup".into()));
        // While Windows asks, nothing else can be started.
        assert_eq!(a.press(Cmd::Stick), Action::None);
        a.stopped();
        assert!(a.view().card.lines.iter().any(|(_, l)| l.starts_with("Abgebrochen")));

        let mut admin = App::new(Lang::De, true, None);
        admin.drive = Some("C".into());
        admin.pending = Cmd::from_word("setup");
        let action = admin.receive(Event::Pc(Box::new(sample_pc())));
        assert_eq!(action, Action::Run(Job::Setup { drive: Some("C".into()), release: None }));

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
        assert!(v.card.buttons.is_empty() && v.card.beside.is_some());
        assert_eq!(v.switches.len(), 1);
        // Every tile says what it is for.
        assert!(v.tools.len() == 4 && v.tools.iter().all(|b| !b.small.is_empty()));
        assert!(has(&a, &Cmd::Undo) && has(&a, &Cmd::Dashboard));
        assert_eq!(a.press(Cmd::Measure), Action::Run(Job::Measure));
        a.receive(Event::Speed(speed(245.0, "UNLOCKED")));
        let bars: Vec<_> = a.view().card.bars.iter().map(|b| (b.value, b.good)).collect();
        assert_eq!(bars, [(149.0, false), (245.0, true)]);
        // A slow result beats the log.
        a.receive(Event::Speed(speed(150.0, "STOCK")));
        let v = a.view();
        assert_eq!((v.card.tone, v.card.bars.len()), (Tone::Bad, 1));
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
        assert_eq!(a.press(Cmd::Setup), Action::Run(Job::Setup { drive: None, release: None }));
        a.receive(Event::SetupDone { installed: false, by_itself: false, gsp_failed: false });
        assert!(has(&a, &Cmd::Restart));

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
        assert!(c.view().card.lines.iter().any(|(_, text)| *text == c.t(T::StickGsp)));
        // A switch that this PC does not have cannot be used through the command line.
        assert_eq!(b.press(Cmd::Toggle(Switch::Gsp, true)), Action::None);
    }

    #[test]
    fn without_files_the_program_downloads_only_after_a_click() {
        let mut a = app(true, |_| ());
        a.files = None;
        a.receive(Event::Release(Some(release("v9.0.0"))));
        assert!(a.view().card.note.contains("v9.0.0") && a.view().card.note.contains("88 MB"));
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
        for change in [|p: &mut Pc| p.drives.clear(), |p: &mut Pc| p.cards.clear(), |p: &mut Pc| p.cards[0].supported = false, |_: &mut Pc| (), installed] {
            let v = app(false, change).view();
            assert_eq!(v.buttons().filter(|b| b.cmd == Cmd::Stick).count(), 1);
        }
    }

    #[test]
    fn the_strip_only_shows_when_there_is_nothing_to_do() {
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
        for change in [|_: &mut Pc| (), |p: &mut Pc| p.boot = "UNLOCKED", |p: &mut Pc| p.key_missing = true, |p: &mut Pc| p.cards.clear(), paused] {
            let v = app(false, change).view();
            assert_eq!((v.strip.is_none(), links(&v)), (true, 1));
        }
        let mut a = app(true, installed);
        a.page = Page::UndoDone;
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
        assert_eq!(a.press(Cmd::WriteStick), Action::Run(Job::WriteStick(stick(StickAction::Split))));

        // With only one stick, "Back" leads to the start page and not to the same stick again.
        a.page = Page::Sticks(Vec::new());
        a.receive(Event::Sticks(vec![stick(StickAction::Copy)]));
        assert_eq!((a.press(Cmd::Back), a.page.clone()), (Action::None, Page::Start));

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
        for word in ["setup", "stick", "undo", "log", "update", "dashboard", "bios", "unlock-off", "gsp-on"] {
            assert_eq!(Cmd::from_word(word).unwrap().word().as_deref(), Some(word));
        }
        assert!(Cmd::from_word("format").is_none() && Cmd::UndoNow.word().is_none());
        let mut a = app(false, |_| ());
        a.press(Cmd::PickDrive("C".into()));
        assert_eq!(a.arguments(Some("setup")), ["--lang", "de", "--do", "setup", "--drive", "C"]);
    }
}
