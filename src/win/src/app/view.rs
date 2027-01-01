//! What the window shows for the state in app.rs: texts and buttons, but no places and no colors.
use crate::app::{App, Cmd, Lock, Page, Stick, StickAction, UndoPlan};
use crate::plan::{is_newer, short, Offer, Pc, Plan, Step, Switch, ToUefi, Topic, Worked};
use crate::texts::{fill, text, Lang, T};
use gpu_unlock::model::VERSION_TAG;
use gpu_unlock::older::{Older, VERSIONS};

const PAGE: &str = "https://brightraider.github.io/universal-gpu-unlock/";
const RELEASES: &str = "https://github.com/BrightRaider/universal-gpu-unlock/releases/latest";
const PYTHON: &str = "https://www.python.org/downloads/";
pub const PROJECTS: [(&str, T, &str); 3] = [
    ("BrightRaider", T::ProjectDisplay, "https://github.com/BrightRaider/BrightRaider"),
    ("CoreCurve", T::ProjectRyzen, "https://github.com/BrightRaider/CoreCurve"),
    ("GitHub", T::ProjectAll, "https://github.com/BrightRaider"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Plain,
    Good,
    Warn,
    /// The unlock did not work.
    Failed,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The one green button.
    Main,
    /// The other way, next to the green button.
    Second,
    Blue,
    /// An update, next to the blue button.
    Green,
    Plain,
    Danger,
    /// Text without a background.
    Link,
    SmallLink,
    /// A link in the middle of a text. True if the text is small.
    Inline(bool),
    /// Takes something away, so it stands apart.
    Remove,
    /// A full-width line in a list.
    Row,
    /// The same for a USB stick, with a frame.
    StickRow,
    Switch(bool),
    Language(bool),
    /// A name and what it is.
    Project,
    /// Only a blue frame, for the strip at the bottom.
    Framed,
    /// In the note above the card.
    Notice,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub cmd: Cmd,
    pub text: String,
    /// What a project is.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Normal,
    Bold,
    Good,
}

/// One numbered step.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub parts: Vec<(Style, String)>,
    /// The way through the menus of the BIOS.
    pub chips: Vec<String>,
    /// The last one is what to choose and not a menu.
    pub ends: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub head: String,
    pub text: String,
    pub good: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VersionRow {
    pub name: String,
    pub what: String,
    pub buttons: Vec<Button>,
}

/// One small line: a text or a link at the left and a link at the right.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Foot {
    pub text: String,
    pub left: Option<Button>,
    pub right: Option<Button>,
}

/// The parts in the order from top to bottom.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardView {
    pub kicker: String,
    pub head: String,
    pub tone: Tone,
    /// Next to the headline, from the right to the left.
    pub beside: Vec<Button>,
    pub lines: Vec<(Line, String)>,
    /// Right after the last normal line.
    pub inline: Option<Button>,
    /// The address as a QR code for the phone, and what stands below it.
    pub qr: Option<(String, String)>,
    /// Some(None) is a bar without a known end.
    pub progress: Option<Option<f32>>,
    pub bars: Vec<Bar>,
    pub measured: Option<Foot>,
    /// Quiet one-line note placed below the speed bars (or below the unlocked card body without bars).
    pub under_bars: Option<String>,
    pub rows: Vec<Button>,
    pub versions: Vec<VersionRow>,
    pub points: Vec<Point>,
    pub tiles: Vec<Tile>,
    /// Two large buttons of the same size, each with a line below.
    pub pair: Vec<(Button, String)>,
    pub buttons: Vec<Button>,
    /// To the right of the main button.
    pub note: String,
    pub foot: Option<Foot>,
    /// Small text below a line.
    pub under: Vec<String>,
    /// Tips that most people do not need, quieter than everything else.
    pub hints: Vec<String>,
    pub switch: Option<SwitchView>,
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

/// A yellow line above the card that asks for something.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// The line below the name of the program, with a link in the middle.
    pub by: String,
    pub by_link: Option<Button>,
    pub by_end: String,
    pub help: Button,
    pub languages: Vec<Button>,
    pub card: CardView,
    pub switches: Vec<SwitchView>,
    pub below: Vec<Button>,
    pub tools: Vec<Button>,
    pub remove: Option<Button>,
    pub strip: Option<Strip>,
    pub more: String,
    pub projects: Vec<Button>,
}

impl CardView {
    pub fn all_buttons(&self) -> impl Iterator<Item = &Button> {
        self.rows
            .iter()
            .chain(self.versions.iter().flat_map(|v| &v.buttons))
            .chain(self.pair.iter().map(|(b, _)| b))
            .chain(&self.buttons)
            .chain(&self.beside)
            .chain(&self.inline)
            .chain(self.measured.iter().chain(&self.foot).flat_map(|f| f.left.iter().chain(&f.right)))
            .chain(self.switch.iter().map(|s| &s.button))
    }
}

impl View {
    /// All buttons in the order of the Tab key. The first one has the focus.
    pub fn buttons(&self) -> impl Iterator<Item = &Button> {
        self.card
            .all_buttons()
            .chain(self.switches.iter().map(|s| &s.button))
            .chain(&self.below)
            .chain(&self.tools)
            .chain(&self.remove)
            .chain(self.strip.iter().map(|s| &s.button))
            .chain(&self.projects)
            .chain(&self.by_link)
            .chain([&self.help])
            .chain(&self.languages)
    }
}

/// A virus scanner stopped Windows from opening a file (#89). The number is the same in every language of Windows.
fn is_blocked(error: &str) -> bool {
    error.contains("(os error 225)")
}

/// `**` in a text makes the part in between bold.
fn point(text: &str) -> Point {
    let parts = text.split("**").enumerate().filter(|(_, part)| !part.is_empty());
    let parts = parts.map(|(i, part)| (if i % 2 == 1 { Style::Bold } else { Style::Normal }, part.to_string())).collect();
    Point { parts, chips: Vec::new(), ends: false }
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
        CardView { head: self.t(head), tone, lines, ..CardView::default() }
    }

    /// The help on the project page, for the board of this PC.
    fn page_url(&self, number: &str) -> String {
        let board = self.pc.as_ref().map(|p| p.board.slug).unwrap_or_default();
        let board = if board.is_empty() { String::new() } else { format!("&board={board}") };
        let anchor = if number.is_empty() { String::new() } else { format!("#{number}") };
        format!("{PAGE}?lang={}{board}{anchor}", self.lang.code())
    }

    fn what_is(&self, number: &str) -> Option<Button> {
        let link = || Button::new(Cmd::Link(self.page_url(number)), self.f(T::WhatIs, &[number]), Look::Inline(false));
        (!number.is_empty()).then(link)
    }

    fn restart(&self, card: &mut CardView, cmd: Cmd) {
        card.buttons = vec![self.button(cmd, T::RestartNow, Look::Main)];
        card.note = self.t(T::SaveFirst);
    }

    pub fn view(&self) -> View {
        let mut card = self.card();
        let start = self.page == Page::Start;
        // The page of the report shows these two itself.
        let note = self.note.filter(|n| !matches!(n, T::CopyFailed | T::ReportClosed));
        let kind = if start || note == Some(T::NotOpened) { Line::Warn } else { Line::Dim };
        card.lines.extend(note.map(|n| (kind, self.t(n))));
        let plan = self.plan().filter(|_| start);
        let languages = Lang::ALL
            .iter()
            .map(|&l| Button::new(Cmd::Language(l), l.label(), Look::Language(l == self.lang)))
            .collect();
        // Only while there is no problem to read about.
        let normal = plan.as_ref().is_some_and(|p| matches!(p.offer, Offer::Ready | Offer::Older | Offer::Replace | Offer::Prepared | Offer::Done));
        let calm = normal && matches!(card.tone, Tone::Plain | Tone::Good) && card.lines.iter().all(|(kind, _)| *kind != Line::Warn);
        let strip = calm.then(|| Strip {
            head: self.t(T::StripHead),
            what: self.t(T::StripWhat),
            button: self.button(Cmd::Link(PROJECTS[0].2.into()), T::StripButton, Look::Framed),
        });
        let projects = PROJECTS[usize::from(calm)..]
            .iter()
            .map(|&(name, what, url)| {
                let mut b = Button::new(Cmd::Link(url.into()), name, Look::Project);
                b.small = self.t(what);
                b.name = format!("{name}: {}", b.small);
                b
            })
            .collect();
        let (by, by_link) = self.by(plan.as_ref(), &card);
        View {
            by,
            by_link,
            by_end: self.t(T::By),
            help: self.button(Cmd::Link(self.page_url("")), T::Help, Look::Language(false)),
            languages,
            switches: plan.as_ref().map(|p| self.switches(p)).unwrap_or_default(),
            below: self.below(),
            tools: plan.as_ref().map(|p| self.tools(p, &card)).unwrap_or_default(),
            remove: self.pc.as_ref().filter(|p| start && (p.installed || p.has_partition || self.from_somewhere(p)) && !card.all_buttons().any(|b| b.cmd == Cmd::Undo)).map(|_| self.button(Cmd::Undo, T::Remove, Look::Remove)),
            strip,
            more: self.t(T::MoreFromMe),
            projects,
            card,
        }
    }

    /// Which version this is, and the way to a newer one if the card below does not show it.
    fn by(&self, plan: Option<&Plan>, card: &CardView) -> (String, Option<Button>) {
        let link = |cmd: Cmd, text: String| Some(Button::new(cmd, text, Look::Inline(true)));
        let on_start = plan.zip(self.pc.as_ref());
        let chosen = on_start.and_then(|(_, pc)| pc.older.as_ref()).map(|o| &o.version);
        let old = on_start.filter(|(plan, pc)| self.is_quiet_update(pc, plan) && is_newer(&pc.version, gpu_unlock::model::FIRMWARE_TAG)).map(|(_, pc)| &pc.version);
        let by = match chosen.or(old) {
            Some(version) => self.f(T::ByOlder, &[version.trim_start_matches('v')]),
            None if self.release.is_some() && self.newer().is_none() => self.f(T::ByCurrent, &[VERSION_TAG]),
            None => VERSION_TAG.into(),
        };
        let in_card = card.beside.iter().any(|b| b.cmd == Cmd::Update);
        let way = match self.newer() {
            Some(r) if plan.is_some() && !in_card => link(Cmd::Update, self.f(T::GetNew, &[&r.tag])),
            None if chosen.is_some() => link(Cmd::Newest, self.t(T::ToNewest)),
            // In the same place as the way back to the newest one. After a failed unlock the card offers it.
            None if old.is_none() && plan.is_some_and(|p| p.offer != Offer::Failed) => link(Cmd::Older, self.t(T::OlderVersion)),
            _ => None,
        };
        (by, way)
    }

    /// After the way back to an older version, if the newer one did not run here and that is not reported yet.
    fn report_button(&self, pc: &Pc) -> Option<Button> {
        let measured = self.speed.as_ref().and_then(|s| s.unlocked());
        let older = pc.replaced(measured).filter(|o| !o.reported && self.newer().is_none())?;
        Some(Button::new(Cmd::Report, self.f(T::ReportVersion, &[short(&older.instead_of)]), Look::Notice))
    }

    /// The card is unlocked, so an update is not urgent and only a button beside the other one.
    fn update_button(&self, pc: &Pc, plan: &Plan) -> Option<Button> {
        let to = |cmd: Cmd, key: T, tag: &str| Some(Button::new(cmd, self.f(key, &[short(tag)]), Look::Green));
        let quiet = self.is_quiet_update(pc, plan);
        match self.newer() {
            Some(r) if quiet || (plan.offer == Offer::Done && self.is_unlocked(pc)) => {
                to(Cmd::Update, if pc.older.is_some() { T::TryNew } else { T::UpdateTo }, &r.tag)
            }
            None if quiet && is_newer(&pc.version, gpu_unlock::model::FIRMWARE_TAG) => to(Cmd::Setup, T::UpdateTo, gpu_unlock::model::FIRMWARE_TAG),
            None if quiet => to(Cmd::Setup, T::Refresh, gpu_unlock::model::FIRMWARE_TAG),
            _ => None,
        }
    }

    fn is_unlocked(&self, pc: &Pc) -> bool {
        self.speed.as_ref().and_then(|s| s.unlocked()).unwrap_or(pc.unlocked())
    }

    /// Windows puts the card of some laptops to sleep, and then the unlock is gone (#111, #115, #149). Staying awake
    /// costs battery and not every laptop needs it (#144), so it is only offered. Whoever is unlocked sees no change.
    fn may_fall_asleep(&self, pc: &Pc) -> bool {
        pc.laptop && !self.is_unlocked(pc) && pc.switches.contains(&(Switch::Awake, false))
    }

    /// The test says that the card is unlocked, but without administrator rights nobody knows from where.
    fn from_somewhere(&self, pc: &Pc) -> bool {
        pc.out_of_sight && self.is_unlocked(pc)
    }

    /// The card is unlocked with an older version, and the update takes no space from a drive.
    fn is_quiet_update(&self, pc: &Pc, plan: &Plan) -> bool {
        matches!(plan.offer, Offer::Older | Offer::Replace) && self.is_unlocked(pc) && !plan.steps.contains(&Step::Partition)
    }

    fn switch(&self, switch: Switch, on: bool) -> SwitchView {
        let (title, why) = match switch {
            Switch::Unlock => (T::SwUnlock, T::SwUnlockWhy),
            Switch::Hibernate => (T::SwHibernate, T::SwHibernateWhy),
            Switch::Awake => (T::SwAwake, T::SwAwakeWhy),
            Switch::Sleep => (T::SwSleep, T::SwSleepWhy),
            Switch::Gsp => (T::SwGsp, T::SwGspWhy),
        };
        let mut button = Button::new(Cmd::Toggle(switch, !on), "", Look::Switch(on));
        button.name = format!("{}: {}. {}", self.t(title), self.t(if on { T::On } else { T::Off }), self.t(why));
        SwitchView { title: self.t(title), why: self.t(why), button }
    }

    fn switches(&self, plan: &Plan) -> Vec<SwitchView> {
        let Some(pc) = &self.pc else { return Vec::new() };
        // After a failed unlock only the one that can be the reason.
        let shown = |s: Switch| plan.offer != Offer::Failed || s == Switch::Gsp;
        pc.more_switches().filter(|(s, _)| shown(*s)).map(|(s, on)| self.switch(s, on)).collect()
    }

    fn tools(&self, plan: &Plan, card: &CardView) -> Vec<Button> {
        let Some(pc) = &self.pc else { return Vec::new() };
        let in_card = |cmd: &Cmd| card.all_buttons().any(|b| b.cmd == *cmd);
        let in_use = pc.installed || pc.has_partition || pc.unlocked();
        let failed = plan.offer == Offer::Failed;
        let all = [
            (Cmd::Stick, T::PrepareStick, true),
            (Cmd::Measure, T::Measure, !self.restart_first(pc, plan) && pc.cards.iter().any(|c| c.supported)),
            (Cmd::Dashboard, T::Dashboard, !failed && in_use),
            (Cmd::SaveLog, T::SaveLog, true),
        ];
        all.into_iter().filter(|(cmd, _, shown)| *shown && !in_card(cmd)).map(|(cmd, key, _)| self.button(cmd, key, Look::Plain)).collect()
    }

    /// Something else comes first, and until then the test could only show the speed from before.
    fn restart_first(&self, pc: &Pc, plan: &Plan) -> bool {
        use Offer::*;
        matches!(plan.offer, Failed | Prepared | Waiting | Csm | SecureBoot | FastBoot | Encrypted | TwoPartitions)
            || plan.offer == Done && pc.boot == "SKIPPED_ONCE" && self.speed.is_none()
    }

    /// The way back stands below the card, except where the card itself asks a question.
    fn below(&self) -> Vec<Button> {
        let mut below = vec![self.button(Cmd::Back, T::Back, Look::Plain)];
        let needs_key = self.pc.as_ref().is_some_and(|p| p.key_missing);
        match &self.page {
            Page::Start | Page::Working(..) | Page::Undo(_) | Page::JoinStick(_) => below.clear(),
            Page::Stick(stick) if stick.can_write() && stick.action != StickAction::Copy => below.clear(),
            Page::Bios { topic: Topic::SecureBoot, prepared: true, .. } => below.push(self.button(Cmd::Key, T::KeepSecureBoot, Look::SmallLink)),
            Page::StickDone if needs_key => below.push(self.button(Cmd::Key, T::KeepSecureBoot, Look::SmallLink)),
            _ => (),
        }
        below
    }

    fn card(&self) -> CardView {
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
            Page::SwitchedOn => {
                let mut card = self.page_card(T::PausedOff, Tone::Good, vec![(Line::Normal, self.t(T::FromNextStart))]);
                self.restart(&mut card, Cmd::Restart);
                card
            }
            Page::SetupDone { by_itself, gsp_failed, bitlocker } => {
                let mut card = self.restart_card(*by_itself);
                if *gsp_failed {
                    card.lines.push((Line::Warn, self.t(T::GspFailed)));
                }
                self.lock(&mut card, *bitlocker);
                card
            }
            Page::Report { bitlocker, .. } if self.note == Some(T::CopyFailed) => {
                // The page is not open either, see CopyAndOpen. So there is only one thing to do now.
                let mut card = self.page_card(T::NotCopied, Tone::Warn, vec![(Line::Warn, self.t(T::CopyFailed))]);
                card.buttons = vec![self.button(Cmd::ReportPage, T::ReportAgain, Look::Main)];
                self.lock(&mut card, *bitlocker);
                card
            }
            Page::Report { report, is_result, older, bitlocker } => {
                let closed = self.note == Some(T::ReportClosed);
                let filled_in = report.filled_in && !closed;
                let support = self.pc.as_ref().is_some_and(|p| !p.cards.is_empty() && p.cards.iter().all(|c| !c.supported));
                let (head, line) = match (filled_in, *is_result) {
                    _ if closed => (T::ReportClosed, T::ReportCopied),
                    (true, _) if support => (T::AlmostDone, T::RequestFilled),
                    (true, _) => (T::AlmostDone, T::ReportFilled),
                    (_, true) => (T::ResultDone, T::ReportOpen),
                    _ => (T::ReportDone, T::ReportOpen),
                };
                let mut card = self.page_card(head, Tone::Warn, vec![(Line::Normal, self.t(line))]);
                if closed {
                    let page = format!("{}{}", crate::report::PROJECT.trim_start_matches("https://"), if *is_result { "/discussions/new/choose" } else { "/issues/new" });
                    card.points.push(point(&self.f(T::ReportByHand, &[&page])));
                }
                if closed || !report.body.is_empty() {
                    card.points.push(point(&self.t(if filled_in { T::ReportLog } else { T::ReportPaste })));
                }
                card.points.push(point(&self.f(T::ReportSend, &[if *is_result { "Start discussion" } else { "Create" }])));
                if let Some(tag) = older {
                    card.points.push(point(&self.f(T::ReportRestart, &[short(tag)])));
                    self.restart(&mut card, Cmd::Restart);
                }
                let again = self.button(Cmd::ReportPage, T::ReportAgain, Look::SmallLink);
                card.foot = Some(Foot { text: self.t(T::ReportAccount), left: None, right: Some(again) });
                // Strangers have posted harmful commands below several reports.
                card.under.push(self.t(T::ReportSafe));
                self.lock(&mut card, *bitlocker);
                card
            }
            Page::OlderDone(tag, bitlocker) => {
                let mut card = self.page_card(T::SetupDone, Tone::Plain, vec![(Line::Normal, self.f(T::OlderDone, &[short(tag)]))]);
                self.restart(&mut card, Cmd::Restart);
                self.lock(&mut card, *bitlocker);
                card
            }
            Page::Older => self.older_card(),
            Page::Drives => {
                let mut card = self.page_card(T::ChooseDrive, Tone::Plain, vec![(Line::Normal, self.t(T::ChooseDriveWhy))]);
                card.rows = self.pc.iter().flat_map(|p| &p.drives).map(|d| {
                    let values = [&d.letter, &d.label, &format!("{:.0}", d.free_gb), &format!("{:.0}", d.total_gb)];
                    Button::new(Cmd::PickDrive(d.letter.clone()), self.f(T::DriveItem, &values.map(|v| v.as_str())), Look::Row)
                }).collect();
                card
            }
            Page::Sticks(list) if list.is_empty() => self.page_card(T::PlugIn, Tone::Plain, vec![(Line::Normal, self.t(T::PlugInWhy))]),
            Page::Sticks(list) => self.sticks_card(list),
            Page::Stick(stick) => self.stick_card(stick),
            Page::JoinStick(stick) => {
                let mut card = self.page_card(T::StickFormat, Tone::Bad, vec![(Line::Normal, self.t(T::StickJoinWhy))]);
                let both = format!("{} + {}", stick.letter, stick.sibling.as_deref().unwrap_or("USB_DATA"));
                card.kicker = format!("{both} · {:.1} GB", stick.disk_bytes as f64 / (1_u64<<30) as f64);
                let erase = self.f(T::StickErase, &[&both]);
                card.buttons = vec![self.button(Cmd::Back, T::Cancel, Look::Plain), Button::new(Cmd::JoinStickNow, erase, Look::Danger)];
                card
            }
            Page::StickDone => self.stick_done_card(),
            Page::StickJoined => self.page_card(T::StickJoined, Tone::Good, Vec::new()),
            Page::Bios { topic, bitlocker, .. } => {
                let number = match topic {
                    Topic::SecureBoot => "E19",
                    Topic::Csm => "E01",
                    Topic::FastBoot => "E10",
                };
                let mut card = self.bios_card(T::OneStep, number, *bitlocker);
                card.points = vec![self.way(*topic), self.save_and_go_on()];
                card
            }
            Page::Key { bitlocker, on_stick } => {
                let mut card = self.bios_card(T::KeyTitle, "E19", *bitlocker);
                let mut menu = point(&self.t(T::KeyMenu));
                menu.chips = self.pc.iter().flat_map(|p| p.board.key_menu()).map(|c| c.to_string()).collect();
                let file = if *on_stick { T::KeyFileStick } else { T::KeyFile };
                let end = if *on_stick { point(&self.t(T::KeyStickEnd)) } else { self.save_and_go_on() };
                card.points = vec![point(&self.t(T::KeyMode)), menu, point(&self.t(file)), end];
                card
            }
            Page::PauseFailed => {
                let mut card = self.page_card(T::OneStep, Tone::Warn, vec![(Line::Normal, self.t(T::BitLocker))]);
                card.buttons = vec![self.button(Cmd::BiosNow, T::ToBios, Look::Main)];
                card.note = self.t(T::SaveFirst);
                card
            }
            Page::Log { path, count, latest } => {
                let summary = if *count > 0 {
                    self.f(T::LogFound, &[&count.to_string(), latest])
                } else {
                    self.t(T::LogEmpty)
                };
                let lines = vec![(Line::Normal, path.display().to_string()), (Line::Normal, summary), (Line::Dim, self.t(T::LogNext))];
                let mut card = self.page_card(T::LogDone, Tone::Good, lines);
                card.buttons = vec![self.button(Cmd::ShowLog, T::ShowFile, Look::Blue), self.button(Cmd::Report, T::Report, Look::Plain)];
                card
            }
            Page::LogNone => {
                let mut card = self.page_card(T::Failed, Tone::Warn, vec![(Line::Normal, self.t(T::LogNone))]);
                // The report says more about a start without the menu than any log.
                if self.pc.as_ref().is_some_and(|p| p.installed || p.missed > 0) {
                    card.buttons = vec![self.button(Cmd::Report, T::Report, Look::Blue)];
                }
                card
            }
            Page::Undo(plan) => self.undo_card(plan),
            Page::UndoDone(bitlocker) => {
                let lines = vec![(Line::Normal, self.t(T::UndoDoneWhy)), (Line::Dim, self.t(T::UndoKey))];
                let mut card = self.page_card(T::UndoDone, Tone::Good, lines);
                self.restart(&mut card, Cmd::Restart);
                self.lock(&mut card, *bitlocker);
                card
            }
            Page::NeedFiles(_) => {
                let mut card = self.page_card(T::NeedFiles, Tone::Plain, vec![(Line::Normal, self.t(T::NeedFilesWhy))]);
                card.head = self.f(T::NeedFiles, &[self.release.as_ref().map_or(VERSION_TAG, |r| &r.tag)]);
                card.buttons = vec![self.button(Cmd::Load, T::Download, Look::Main)];
                card
            }
            Page::PythonMissing => {
                let lines = [T::PythonMissing1, T::PythonMissing2].map(|k| (Line::Normal, self.t(k))).into();
                let mut card = self.page_card(T::PythonMissing, Tone::Warn, lines);
                card.buttons = vec![self.button(Cmd::Link(PYTHON.into()), T::PythonGet, Look::Blue)];
                card
            }
            Page::Failed { message, number, hint } => {
                // The message of the other program parts is technical and in English, so a plain sentence comes first.
                let no_files = *hint == Some(T::LoadFailed);
                let technical = matches!(*number, "E14" | "E15" | "E22") || *hint == Some(T::LookAtDrive);
                let blocked = is_blocked(message);
                let plain = if message.contains("USB_CONFLICT") {
                    Some(T::StickConflict)
                } else if blocked {
                    Some(T::DefenderBlocked)
                } else if no_files {
                    Some(T::NoDownload)
                } else {
                    technical.then_some(T::NotDone)
                };
                let mut lines: Vec<_> = plain.iter().map(|&p| (Line::Normal, self.t(p))).collect();
                lines.push((if plain.is_some() { Line::Dim } else { Line::Normal }, message.clone()));
                lines.extend(hint.iter().filter(|_| !no_files).map(|&h| (Line::Dim, self.t(h))));
                let mut card = self.page_card(T::Failed, Tone::Bad, lines);
                card.inline = self.what_is(number);
                if no_files {
                    card.pair = vec![
                        // The internet connection is fine if a virus scanner has stopped it.
                        (self.button(Cmd::Retry, T::TryAgain, Look::Main), if blocked { String::new() } else { self.t(T::RetryWhy) }),
                        (self.button(Cmd::Link(RELEASES.into()), T::OpenDownload, Look::Second), self.t(T::LoadFailed)),
                    ];
                } else if *hint == Some(T::DriveUntouched) {
                    // Nothing is broken, so a report would not help.
                    card.pair = vec![(self.button(Cmd::Stick, T::TakeStick, Look::Main), self.t(T::StickInstead))];
                    if self.pc.as_ref().is_some_and(|p| p.drives.len() > 1) {
                        card.pair.push((self.button(Cmd::Drives, T::OtherDrive, Look::Second), self.t(T::OtherDriveWhy)));
                    }
                } else if !number.is_empty() {
                    if *number == "E14" && matches!(self.tried,Some((_,Cmd::Setup|Cmd::Prepare|Cmd::Again|Cmd::Newest))) {
                        card.buttons.push(self.button(Cmd::Retry,T::TryAgain,Look::Main));
                    }
                    if *number == "E15" { card.buttons.push(self.button(Cmd::Update,T::Repair,Look::Main)); }
                    if *number == "E22" { card.buttons.push(self.button(Cmd::Undo,T::ReviewUndo,Look::Main)); }
                    card.buttons.push(self.button(Cmd::Report, T::Report, Look::Blue));
                }
                card
            }
        }
    }

    /// Says what BitLocker does at the next start.
    /// The setup is done. Also the start page until the PC has restarted.
    fn restart_card(&self, by_itself: bool) -> CardView {
        let mut card = self.page_card(T::SetupDone, Tone::Plain, Vec::new());
        let second = if by_itself { T::Tile2Why } else { T::Tile2Key };
        card.tiles = [(T::Tile1, T::Tile1Why), (T::Tile2, second), (T::Tile3, T::Tile3Why)]
            .map(|(head, text)| Tile { head: self.t(head), text: self.t(text), good: head == T::Tile3 })
            .into();
        match self.pc.as_ref().filter(|p| self.may_fall_asleep(p)) {
            Some(_) if !self.awake_tried => {
                card.lines.push((Line::Normal, self.t(T::SaveAndCharger)));
                card.pair = vec![
                    (self.button(Cmd::AwakeRestart, T::AwakeRestart, Look::Main), self.t(T::AwakeFirstWhy)),
                    (self.button(Cmd::Restart, T::RestartNow, Look::Second), self.t(T::AwakeLaterWhy)),
                ];
            }
            tried => {
                if tried.is_some_and(|p| p.guard_partial) {
                    card.lines.push((Line::Warn, self.t(T::PartialGuard)));
                }
                self.restart(&mut card, Cmd::Restart);
            }
        }
        card.under.push(self.t(T::NoBlackScreen));
        card
    }

    fn lock(&self, card: &mut CardView, bitlocker: Lock) {
        match bitlocker {
            Lock::None => (),
            Lock::Paused => card.under.push(self.t(T::LockPaused)),
            Lock::Unknown => card.lines.push((Line::Warn, self.t(T::EncryptionUnknown))),
            Lock::Failed => card.lines.push((Line::Warn, self.t(T::BitLocker))),
        }
    }

    fn older_card(&self) -> CardView {
        let line = self.f(T::OlderWhy, &[short(gpu_unlock::model::FIRMWARE_TAG)]);
        let mut card = self.page_card(T::OlderTitle, Tone::Plain, vec![(Line::Normal, line)]);
        // An older version only takes the place of an unlock that is set up already.
        let on_pc = |v: &Older| v.on_pc && self.pc.as_ref().is_some_and(|p| p.installed && p.version != v.tag);
        card.versions = VERSIONS
            .iter()
            .map(|v| {
                let pc = on_pc(v).then(|| self.button(Cmd::OlderPc(v.tag, false), T::OnThisPc, Look::Plain));
                let stick = self.button(Cmd::OlderStick(Some(v.tag)), T::OnStick, Look::Plain);
                let name = self.f(T::VersionName, &[v.tag.trim_start_matches('v')]);
                let buttons = pc.into_iter().chain([stick]).map(|b| Button { name: format!("{name}: {}", b.text), ..b }).collect();
                VersionRow { name, what: self.t(T::IsIncluded), buttons }
            })
            .collect();
        card.under.push(self.t(T::OlderNote));
        card
    }

    fn title(&self, stick: &Stick) -> String {
        let gb = format!("{:.0}", stick.size_gb);
        self.f(T::StickName, &[&stick.letter, &stick.label, &gb]).replace("  ", " ")
    }

    fn sticks_card(&self, list: &[Stick]) -> CardView {
        let mut card = self.page_card(T::WhichStick, Tone::Plain, vec![(Line::Normal, self.t(T::StickKeeps))]);
        card.rows = list.iter().enumerate().map(|(i, s)| Button::new(Cmd::PickStick(i), self.title(s), Look::StickRow)).collect();
        let number = self.stick_version.unwrap_or(gpu_unlock::model::FIRMWARE_TAG).trim_start_matches('v');
        let newest = self.stick_version.is_none() && self.newer().is_none();
        let text = self.f(if newest { T::StickNewest } else { T::StickVersion }, &[number]);
        let right = self.stick_version.map(|_| self.button(Cmd::Stick, T::TakeNewest, Look::SmallLink));
        card.foot = Some(Foot { text, left: None, right });
        card
    }

    fn stick_card(&self, stick: &Stick) -> CardView {
        let mut card = if stick.is_own {
            self.page_card(T::Failed, Tone::Warn, vec![(Line::Normal, self.t(T::StickSame))])
        } else if stick.action == StickAction::Copy {
            let (head, copy) = if stick.prepared { (T::StickUpdate, T::CopyNew) } else { (T::StickNew, T::Copy) };
            let mut card = self.page_card(head, Tone::Plain, vec![(Line::Normal, self.t(T::StickStays))]);
            card.buttons.push(self.button(Cmd::WriteStick, copy, Look::Main));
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
            card.buttons = vec![self.button(Cmd::Back, T::Cancel, Look::Plain), Button::new(Cmd::WriteStick, erase, Look::Danger)];
            card
        };
        card.kicker = self.title(stick);
        card
    }

    fn stick_done_card(&self) -> CardView {
        let pc = self.pc.clone().unwrap_or_default();
        let mut card = self.page_card(T::StickDone, Tone::Good, Vec::new());
        card.points = vec![point(&self.t(T::StickDone3)), point(&self.t(T::StickDone2))];
        if pc.key_missing {
            // The restart comes from the BIOS then, without the blue menu.
            card.points[0] = point(&self.f(T::StickDone1, &[pc.board.keys()]));
            // Before that, this PC would not start from the stick.
            card.lines.push((Line::Normal, self.t(T::StickNeedsBios)));
            card.points.splice(0..0, [self.way(Topic::SecureBoot), point(&self.t(T::SaveBios))]);
            card.buttons = vec![self.button(Cmd::BiosNow, T::ToBios, Look::Main)];
            card.note = self.t(T::SaveFirst);
        } else {
            self.restart(&mut card, Cmd::RestartToStick);
            card.under.push(self.f(T::StickNoMenu, &[pc.board.keys()]));
        }
        if pc.bitlocker {
            card.lines.push((Line::Warn, self.t(T::BitLocker)));
        }
        if pc.switches.contains(&(Switch::Gsp, false)) {
            card.lines.push((Line::Warn, self.t(T::StickGsp)));
        }
        card
    }

    /// The frame of every page about the BIOS.
    fn bios_card(&self, head: T, number: &str, bitlocker: Lock) -> CardView {
        let maker = self.pc.as_ref().map(|p| p.board.maker).unwrap_or_default();
        let line = if maker.is_empty() { self.t(T::BiosOpens) } else { self.f(T::BiosOpensBoard, &[maker]) };
        let mut card = self.page_card(head, Tone::Plain, vec![(Line::Dim, line)]);
        card.qr = Some((self.page_url(number), self.t(T::OnPhone)));
        card.buttons = vec![self.button(Cmd::BiosNow, T::ToBios, Look::Main)];
        card.note = self.t(T::SaveFirst);
        self.lock(&mut card, bitlocker);
        card
    }

    fn way(&self, topic: Topic) -> Point {
        let board = self.pc.as_ref().map(|p| p.board.clone()).unwrap_or_default();
        let (key, chips) = board.way(topic);
        let text = if key.is_empty() { self.t(T::BiosFind) } else { self.f(T::BiosWay, &[key]) };
        Point { chips: chips.iter().map(|c| c.to_string()).collect(), ends: true, ..point(&text) }
    }

    fn save_and_go_on(&self) -> Point {
        let mut save = point(&self.t(T::SaveBios));
        let space = if self.lang == Lang::Zh { "" } else { " " };
        save.parts.push((Style::Good, format!("{space}{}", self.t(T::RestByItself))));
        save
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

    // --- The start page ---

    fn start_card(&self) -> CardView {
        let Some(pc) = &self.pc else {
            return self.page_card(T::Checking, Tone::Plain, Vec::new());
        };
        let plan = crate::plan::make_plan(pc);
        let unlocked = self.is_unlocked(pc);
        let mut card = match plan.offer {
            Offer::Failed => self.failed_card(pc, &plan),
            Offer::Done if !unlocked => self.locked_card(pc),
            _ => self.offer_card(pc, &plan, unlocked),
        };
        if let Some((n,m)) = pc.partial.filter(|_| pc.boot == "PARTIAL") {
            card.tone = Tone::Warn;
            card.head = format!("{} / {} GPUs",n,m);
            card.lines.retain(|(_,t)| *t!=self.t(T::StockSpeed) && *t!=self.t(T::WhyRestart));
            card.lines.insert(0,(Line::Warn,self.t(T::PartialBoot)));
        }
        let measured = self.speed.as_ref().and_then(|s| s.unlocked());
        if plan.offer == Offer::Done && pc.number(measured) == "E12" && measured.is_none() {
            card.head = self.t(T::BootUnknown);
            card.tone = Tone::Warn;
            card.lines.retain(|(_,t)| *t!=self.t(T::WhyRestart));
            card.lines.push((Line::Normal,self.t(T::CheckSpeed)));
        }
        // The page about the missing key already names the reason. A second advice would only confuse.
        let about_key = plan.offer == Offer::SecureBoot || plan.offer == Offer::Waiting && pc.key_missing;
        if pc.driver_without_log && measured != Some(true) && matches!(pc.boot, "UNKNOWN" | "MENU_NOT_STARTED" | "FAST_BOOT") && plan.offer != Offer::FastBoot && !about_key {
            card.lines.push((Line::Warn,self.t(T::DriverBoot)));
        }
        if !pc.changes.is_empty() {
            card.lines.push((Line::Dim, format!("{} · {}",self.t(T::Changes),pc.changes)));
        }
        if pc.console_gap && !self.is_quiet_update(pc, &plan) { card.lines.push((Line::Warn,self.t(T::ConsoleGap))); }
        if pc.guard_partial && pc.switches.contains(&(Switch::Awake,false)) {
            let hint = if pc.guard_aspm.is_some_and(|v| v != 0) { T::PlanChanged } else { T::PartialGuard };
            card.lines.push((Line::Warn,self.t(hint)));
            card.buttons.push(self.button(Cmd::Toggle(Switch::Awake,true),T::ReapplyAwake,Look::SmallLink));
            card.buttons.push(self.button(Cmd::Toggle(Switch::Awake,false),T::UndoAwake,Look::SmallLink));
        }
        card.kicker = pc.cards.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
        if plan.steps.contains(&Step::Install) && !self.is_quiet_update(pc, &plan) && !self.from_somewhere(pc) {
            self.before_the_setup(&mut card, pc, &plan);
        }
        self.add_speed(&mut card, pc);
        if card.tone == Tone::Good {
            card.under_bars = Some(self.t(T::SpeedScopeTip));
        }
        // Beside the head as soon as there is something to measure, so that the row below stays short.
        let measurable = (plan.offer == Offer::Ready || unlocked || pc.installed || pc.has_partition || pc.out_of_sight) && pc.cards.iter().any(|c| c.supported);
        if measurable && !self.restart_first(pc, &plan) && !card.all_buttons().any(|b| b.cmd == Cmd::Measure) {
            card.beside.push(self.button(Cmd::Measure, T::Measure, Look::Blue));
        }
        card.beside.extend(self.update_button(pc, &plan));
        card.beside.extend(self.report_button(pc));
        let can_pause = matches!(plan.offer, Offer::Done | Offer::Older | Offer::Replace) && pc.switches.contains(&(Switch::Unlock, true));
        card.switch = can_pause.then(|| self.switch(Switch::Unlock, true));
        card
    }

    fn offer_card(&self, pc: &Pc, plan: &Plan, unlocked: bool) -> CardView {
        let page = |head: T, tone: Tone, line: T| self.page_card(head, tone, vec![(Line::Normal, self.t(line))]);
        let with = |mut card: CardView, cmd: Cmd, key: T, note: T| {
            card.buttons = vec![self.button(cmd, key, Look::Main)];
            card.note = self.t(note);
            card
        };
        let stick = |mut card: CardView, key: T| {
            card.buttons = vec![self.button(Cmd::Stick, key, Look::Main)];
            card
        };
        let show_me = |mut card: CardView, topic: Topic, number: &str| {
            // The setup prepares everything first and then shows the way through the BIOS.
            card.buttons = vec![self.button(if plan.steps.is_empty() { Cmd::Bios(topic) } else { Cmd::Setup }, T::LastStep, Look::Main)];
            card.inline = self.what_is(number);
            card
        };
        match plan.offer {
            Offer::Ready if self.from_somewhere(pc) => self.page_card(T::Unlocked, Tone::Good, Vec::new()),
            Offer::Ready => {
                let measured = self.speed.as_ref().is_some_and(|s| s.unlocked().is_some());
                let (mut card, key) = if unlocked {
                    (page(T::Unlocked, Tone::Good, T::ByStick), T::SetUpAlways)
                } else if pc.out_of_sight && !measured {
                    (page(T::CanUnlock, Tone::Plain, T::AlreadySetUp), T::SetUp)
                } else {
                    (self.page_card(T::Ready, Tone::Plain, Vec::new()), T::SetUp)
                };
                card.pair = vec![
                    (self.button(Cmd::Setup, key, Look::Main), self.t(T::SetUpWhy)),
                    (self.button(Cmd::Stick, T::PrepareStick, Look::Second), self.t(T::PrepareStickWhy)),
                ];
                card
            }
            Offer::Older | Offer::Replace if self.is_quiet_update(pc, plan) => {
                // The older version still unlocks the card, so nothing else says that the update is missing (E17).
                let line = match pc.missed {
                    0 => self.t(T::UpdateOptional),
                    1.. if pc.console_gap => self.t(T::UpdateFroze),
                    1 => self.t(T::UpdateMissed),
                    _ => self.f(T::UpdateStuck, &[pc.board.keys()]),
                };
                self.page_card(T::Unlocked, Tone::Good, vec![(Line::Normal, line)])
            }
            Offer::Older | Offer::Replace => {
                let (head, tone) = if unlocked { (T::Unlocked, Tone::Good) } else { (T::IsOlder, Tone::Plain) };
                let line = self.f(T::ToThis, &[short(gpu_unlock::model::FIRMWARE_TAG)]);
                with(self.page_card(head, tone, vec![(Line::Normal, line)]), Cmd::Setup, T::Refresh, T::ThenRestart)
            }
            Offer::SwitchedOff => with(page(T::IsOff, Tone::Warn, T::IsOffWhy), Cmd::Setup, T::SwitchOn, T::ThenRestart),
            Offer::Paused => {
                let mut card = with(page(T::IsPaused, Tone::Warn, T::IsPausedWhy), Cmd::Setup, T::SwitchOn, T::FromNextStart);
                if unlocked {
                    card.lines.push((Line::Normal, self.t(T::StillOn)));
                }
                card
            }
            Offer::Waiting if pc.key_missing => show_me(page(T::OneStep, Tone::Plain, T::KeyMissing), Topic::SecureBoot, "E19"),
            Offer::Waiting => {
                let mut card = if pc.missed < 2 {
                    with(page(T::RestartAgain, Tone::Plain, T::MenuMissing), Cmd::Again, T::RestartNow, T::SaveFirst)
                } else {
                    // The same click again would only lead back to this page (#51).
                    let mut card = self.page_card(T::MenuStuck, Tone::Warn, vec![(Line::Normal, self.f(T::MenuStuckWhy, &[&pc.missed.to_string()]))]);
                    card.pair = vec![
                        (self.button(Cmd::Stick, T::TakeStick, Look::Main), self.t(T::StickInstead)),
                        (self.button(Cmd::Report, T::Report, Look::Second), self.t(T::ReportWhy)),
                    ];
                    card.foot = Some(Foot { left: Some(self.button(Cmd::Again, T::TryAgain, Look::SmallLink)), ..Foot::default() });
                    card
                };
                card.inline = self.what_is("E17");
                card.under.push(self.f(T::OpenMenu, &[pc.board.keys()]));
                card
            }
            Offer::Csm if pc.uncertain_csm => {
                let mut card = page(T::ProbeStopped, Tone::Warn, T::ProbeUnclear);
                card.pair = vec![
                    (self.button(Cmd::Stick, T::TakeStick, Look::Main), self.t(T::StickInstead)),
                    (self.button(Cmd::Report, T::Report, Look::Second), self.t(T::ReportWhy)),
                ];
                card
            }
            Offer::Csm => show_me(page(T::OneStep, Tone::Plain, T::CsmIsOn), Topic::Csm, "E01"),
            Offer::SecureBoot => show_me(page(T::OneStep, Tone::Plain, T::KeyMissing), Topic::SecureBoot, "E19"),
            Offer::FastBoot => {
                let reason = if pc.driver_without_log { T::DriverBoot } else { T::FastBoot };
                show_me(page(T::OneStep, Tone::Plain, reason), Topic::FastBoot, "E10")
            }
            Offer::Prepared => {
                let mut card = self.restart_card(true);
                // The setup has paused it. If it is on again, Windows will ask for its key.
                self.lock(&mut card, if pc.lock_unknown { Lock::Unknown } else if pc.bitlocker { Lock::Failed } else { Lock::None });
                card.foot = Some(Foot { left: Some(self.button(Cmd::Prepare, T::PrepareAgain, Look::SmallLink)), ..Foot::default() });
                card
            }
            Offer::OldBios => {
                let mut card = page(T::OneThing, Tone::Warn, T::OldBios);
                let extra = match pc.to_uefi {
                    ToUefi::NeedsAdmin => T::UefiConvertAdmin,
                    ToUefi::Possible => T::UefiConvertOk,
                    ToUefi::Impossible => T::UefiConvertNo,
                    ToUefi::Encrypted => T::UefiConvertLocked,
                    ToUefi::Unknown => T::UefiConvertUnknown,
                };
                card.lines.push((Line::Normal, self.t(extra)));
                card.buttons = vec![self.button(Cmd::Link(self.page_url("E18")), T::OpenGuide, Look::Main)];
                card
            }
            Offer::Encrypted => {
                let mut card = page(T::OneThing, Tone::Warn, T::BitLockerPartition);
                card.pair = vec![
                    (self.button(Cmd::Undo, T::Remove, Look::Main), self.t(T::RemoveWhy)),
                    (self.button(Cmd::Stick, T::TakeStick, Look::Second), self.t(T::StickInstead)),
                ];
                card.inline = self.what_is("E20");
                card
            }
            // Removing the unlock deletes none of them, so it is no way out here.
            Offer::TwoPartitions => {
                let mut card = stick(page(T::OneThing, Tone::Warn, T::TwoPartitions), T::TakeStick);
                card.inline = self.what_is("E20");
                card
            }
            Offer::NoSpace => {
                let mut card = stick(page(T::OneThing, Tone::Warn, T::NoSpace), T::TakeStick);
                card.inline = self.what_is("E20");
                card
            }
            Offer::NoCard => stick(page(T::NoCard, Tone::Warn, T::OtherPc), T::PrepareStick),
            // There is nothing to unlock on it, so a request would only raise hopes.
            Offer::WrongCard if pc.blackwell_only => {
                let mut card=stick(page(T::WrongCard,Tone::Warn,T::Blackwell),T::PrepareStick);
                card.lines.push((Line::Normal,self.t(T::OtherPc)));
                card
            },
            Offer::WrongCard if pc.cards.iter().all(|c| c.no_tensor) => {
                let mut card = stick(page(T::WrongCard, Tone::Warn, T::NoTensor), T::PrepareStick);
                card.lines.push((Line::Normal, self.t(T::OtherPc)));
                card
            }
            Offer::WrongCard => {
                let mut card = page(T::WrongCard, Tone::Warn, T::OtherPc);
                card.pair = vec![
                    (self.button(Cmd::Report, T::RequestSupport, Look::Main), self.t(T::RequestSupportWhy)),
                    (self.button(Cmd::Stick, T::PrepareStick, Look::Second), self.t(T::PrepareStickWhy)),
                ];
                card
            }
            // With its own page, or nothing to do.
            Offer::Failed | Offer::Done => self.page_card(T::Unlocked, Tone::Good, Vec::new()),
        }
    }

    /// The unlock ran and did not work.
    fn failed_card(&self, pc: &Pc, plan: &Plan) -> CardView {
        let line = if pc.boot == "AUTO_DISABLED" { T::WhyThree } else { T::RunsNormally };
        let mut card = self.page_card(T::DidNotWork, Tone::Failed, vec![(Line::Normal, self.t(line))]);
        if pc.no_display_at_boot {
            card.lines.push((Line::Normal, self.t(T::NoDisplayTip)));
        } else if pc.boot == "FAST_BOOT_RACE" {
            card.lines.push((Line::Normal, self.t(T::FastBootRaceTip)));
        } else if pc.boot_number == "E02" {
            card.lines.push((Line::Normal, self.t(T::ColdBootTip)));
        }
        card.inline = self.what_is(pc.boot_number);
        let (again, again_text, again_why) = if plan.steps.contains(&Step::Install) {
            (Cmd::Setup, T::TryAgain, T::TryAgainWhy)
        } else {
            (if pc.installed { Cmd::Restart } else { Cmd::RestartToStick }, T::RestartNow, T::SaveFirst)
        };
        let way_back = pc.way_back().and_then(|w| Some((w, Older::find(&w.version)?)));
        if let Some(on_stick) = pc.damaged {
            // A restart would stop at the same file again.
            let inline = card.inline.take();
            card = CardView { inline, ..self.page_card(T::FileDamaged, Tone::Failed, vec![(Line::Normal, self.t(T::FileDamagedWhy))]) };
            let (cmd, why) = if on_stick { (Cmd::Stick, T::CopyAgainStick) } else { (Cmd::Prepare, T::CopyAgainWhy) };
            card.pair = vec![
                (self.button(cmd, T::CopyAgain, Look::Main), self.t(why)),
                (self.button(Cmd::Report, T::Report, Look::Second), self.t(T::ReportWhy)),
            ];
            let right = match way_back {
                Some((_, older)) => Button::new(Cmd::OlderPc(older.tag, false), self.f(T::BackTo, &[short(older.tag)]), Look::SmallLink),
                None => self.button(Cmd::Older, T::TryOlder, Look::SmallLink),
            };
            card.foot = Some(Foot { right: Some(right), ..Foot::default() });
        } else if pc.boot == "FAST_BOOT_RACE" {
            card.pair = vec![
                (self.button(Cmd::Bios(Topic::FastBoot), T::FastBootOff, Look::Main), self.t(T::FastBootOffWhy)),
                (self.button(Cmd::Report, T::Report, Look::Second), self.t(T::ReportWhy)),
            ];
            let right = match way_back {
                Some((_, older)) => Button::new(Cmd::OlderPc(older.tag, false), self.f(T::BackTo, &[short(older.tag)]), Look::SmallLink),
                None => self.button(Cmd::Older, T::TryOlder, Look::SmallLink),
            };
            // It was an older version that did not work.
            let update = plan.steps.contains(&Step::Install) && is_newer(&pc.version, gpu_unlock::model::FIRMWARE_TAG);
            let left = update.then(|| Button::new(Cmd::Setup, self.f(T::UpdateTo, &[short(gpu_unlock::model::FIRMWARE_TAG)]), Look::SmallLink));
            card.foot = Some(Foot { left, right: Some(right), ..Foot::default() });
        } else if let Some((worked, older)) = way_back {
            let old = short(older.tag);
            let now = if pc.version.is_empty() { gpu_unlock::model::FIRMWARE_TAG } else { &pc.version };
            card.pair = vec![
                (Button::new(Cmd::OlderPc(older.tag, true), self.f(T::BackAndReport, &[old]), Look::Main), self.f(T::WorkedOn, &[old, &self.day(worked)])),
                (self.button(Cmd::Report, T::Report, Look::Second), self.f(T::StayAndReport, &[short(now)])),
            ];
            card.foot = Some(Foot {
                text: String::new(),
                left: Some(self.button(again, again_text, Look::SmallLink)),
                right: Some(Button::new(Cmd::OlderPc(older.tag, false), self.f(T::BackOnly, &[old]), Look::SmallLink)),
            });
        } else {
            card.pair = vec![
                (self.button(Cmd::Report, T::Report, Look::Main), self.t(T::ReportWhy)),
                (self.button(again, again_text, Look::Second), self.t(again_why)),
            ];
            card.foot = Some(Foot {
                right: Some(self.button(Cmd::Older, T::TryOlder, Look::SmallLink)),
                ..Foot::default()
            });
        }
        card
    }

    /// The unlock is set up, but the card is not unlocked at this start.
    fn locked_card(&self, pc: &Pc) -> CardView {
        let measured = self.speed.as_ref().and_then(|s| s.unlocked());
        let mut card = self.page_card(T::NotUnlocked, Tone::Bad, Vec::new());
        if measured == Some(false) {
            card.lines.push((Line::Normal, self.t(T::StockSpeed)));
        }
        match pc.boot {
            "SKIPPED_ONCE" => {
                card.lines.push((Line::Normal, self.t(T::WhySkipped)));
                self.restart(&mut card, Cmd::Restart);
            }
            // Mostly it is still unlocked, and the test shows it without a restart.
            "UNLOCKED_BEFORE_SLEEP" if measured.is_none() => {
                card = self.page_card(T::WasAsleep, Tone::Warn, vec![(Line::Normal, self.t(T::WhySlept))]);
                card.pair = vec![
                    (self.button(Cmd::Measure, T::Measure, Look::Main), self.t(T::MeasureWhy)),
                    (self.button(Cmd::Restart, T::RestartNow, Look::Second), self.t(T::RestartWhy)),
                ];
            }
            _ => {
                let fell_back = pc.laptop && measured == Some(false) && pc.boot == "UNLOCKED";
                let awake = pc.switches.iter().find(|(s, _)| *s == Switch::Awake).filter(|_| fell_back).map(|&(_, on)| on);
                let why = match awake {
                    Some(false) => T::LaptopResetTip,
                    Some(true) => T::LaptopAwakeOn,
                    None => T::WhyRestart,
                };
                card.lines.push((Line::Normal, self.t(why)));
                if awake == Some(false) && !self.awake_tried {
                    // A report only helps after the green button, so it is a small link until then (#149).
                    card.buttons = vec![self.button(Cmd::AwakeRestart, T::AwakeRestart, Look::Main), self.button(Cmd::Report, T::Report, Look::Link)];
                    card.note = self.t(T::SaveFirst);
                } else {
                    card.pair = vec![
                        (self.button(Cmd::Restart, T::RestartNow, Look::Main), self.t(T::SaveFirst)),
                        (self.button(Cmd::Report, T::Report, Look::Second), self.t(T::ReportWhy)),
                    ];
                }
            }
        }
        card.inline = self.what_is(pc.number(measured));
        if let Some(link) = card.inline.as_mut().filter(|_| card.tone == Tone::Warn) {
            // Sleep mode is not an error.
            link.text = self.t(T::WhatDoesItMean);
        }
        card
    }

    /// What the setup downloads and takes, before the click.
    fn before_the_setup(&self, card: &mut CardView, pc: &Pc, plan: &Plan) {
        let all = card.pair.iter().map(|(b, _)| b).chain(&card.buttons).chain(card.foot.iter().flat_map(|f| &f.left));
        let Some(name) = all.into_iter().find(|b| matches!(b.cmd, Cmd::Setup | Cmd::Again)).map(|b| b.text.clone()) else { return };
        let download = self.files.is_none().then(|| match &self.release {
            Some(r) => format!("{:.0} MB", r.size as f64 / 1048576.0),
            None => self.t(T::TheFiles),
        });
        let drive = self.chosen_drive().filter(|_| plan.steps.contains(&Step::Partition));
        let text = match (&drive, &download) {
            (Some(d), Some(size)) => self.f(T::TakesSpaceLoad, &[d, &name, size]),
            (Some(d), None) => self.f(T::TakesSpace, &[d, &name]),
            (None, Some(size)) => self.f(T::KeepsDrivesLoad, &[&name, size]),
            (None, None) => self.t(T::KeepsDrives),
        };
        let is_setup = matches!(plan.offer, Offer::Ready | Offer::Older | Offer::Replace);
        if is_setup || drive.is_some() || download.is_some() {
            if card.foot.is_none() {
                let other = (drive.is_some() && pc.drives.len() > 1).then(|| self.button(Cmd::Drives, T::OtherDrive, Look::SmallLink));
                card.foot = Some(Foot { text, left: None, right: other });
            } else {
                card.under.insert(0, text);
            }
        }
        // Show at most 2 quiet pre-restart hints, highest priority first (BitLocker -> ASRock B760M -> Fast Boot -> Laptop -> Modern Standby).
        let is_fast_boot_race = pc.boot == "FAST_BOOT_RACE";
        let unlocked = self.is_unlocked(pc);
        let board_fast_boot = pc.board.fast_boot_risk && !unlocked && !is_fast_boot_race;
        // Another graphics mode can lead to a black screen (#115), so the BIOS only comes up after a start that did not work.
        let stopped = matches!(pc.boot, "FAILED" | "CSM_STOPPED" | "AUTO_DISABLED" | "NOT_UNLOCKED");
        let notes = [
            (pc.lock_unknown, T::EncryptionUnknown),
            (pc.bitlocker, T::LockPaused),
            (pc.vanguard && !pc.installed, T::VanguardNote),
            (board_fast_boot, T::BoardB760mTip),
            (pc.fast_boot && !board_fast_boot && !is_fast_boot_race, T::FastBootNote),
            (pc.laptop && !unlocked && stopped && pc.damaged.is_none(), T::LaptopMuxTip),
            (self.may_fall_asleep(pc) && !stopped && !is_fast_boot_race, T::LaptopChargerTip),
            (pc.modern_standby, T::ModernStandby),
        ];
        card.hints = notes.iter().filter(|(on, _)| *on).take(2).map(|&(_, key)| self.t(key)).collect();
    }

    fn day(&self, worked: &Worked) -> String {
        let (_, month, day) = worked.date;
        const EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        match self.lang {
            Lang::De => format!("{day}.{month}."),
            Lang::En => format!("{} {day}", EN[(usize::from(month) + 11) % 12]),
            Lang::Zh => format!("{month}月{day}日"),
        }
    }

    fn add_speed(&self, card: &mut CardView, pc: &Pc) {
        let Some(report) = &self.speed else { return };
        if let Some(error) = &report.error {
            if is_blocked(error) {
                card.lines.push((Line::Warn, self.t(T::DefenderBlocked)));
                card.lines.push((Line::Dim, error.clone()));
            } else {
                card.lines.push((Line::Warn, error.clone()));
            }
        }
        let several = report.gpus.len() > 1;
        for gpu in &report.gpus {
            let Some(value) = gpu.matmul_tflops else {
                card.lines.push((Line::Normal, format!("PCI {} · {} · {}",gpu.pci_bus,gpu.verdict,gpu_unlock::verify::speed_text(gpu,self.lang.code()))));
                continue;
            };
            let unlocked = gpu.verdict == "UNLOCKED";
            let previous = pc.baselines.get(&crate::history::key(gpu)).copied().or(pc.before.filter(|_| !several));
            if let Some(before) = previous.filter(|_| unlocked && !gpu.busy) {
                card.bars.push(Bar { label: if several {format!("{} · PCI {}",self.t(T::Before),gpu.pci_bus)} else {self.t(T::Before)}, value: before, good: false });
            }
            let label = if several { format!("{} · PCI {} · {}",gpu.name.replace("NVIDIA GeForce ", ""),gpu.pci_bus,gpu.verdict) } else { self.t(T::Now) };
            card.bars.push(Bar { label, value, good: unlocked });
        }
        if report.gpus.iter().any(|g| g.busy) {
            card.lines.push((Line::Warn, self.t(T::Busy)));
        } else if report.ok && report.unlocked().is_none() {
            card.lines.push((Line::Warn, self.t(T::Unsure)));
        } else if report.unlocked() == Some(true) {
            card.measured = Some(Foot { text: self.t(T::JustMeasured), left: None, right: Some(self.button(Cmd::Share, T::Share, Look::SmallLink)) });
        }
    }
}
