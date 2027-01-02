//! What the window offers first, decided from the state of this PC. No system calls here.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card {
    pub name: String,
    pub supported: bool,
    /// An RTX 20 card without the setting EnableGpuFirmware=1.
    pub needs_gsp: bool,
    /// Not supported, and it never can be, because there is nothing to unlock.
    pub no_tensor: bool,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
pub struct Drive {
    pub letter: String,
    pub label: String,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    Unlock,
    Hibernate,
    Awake,
    Sleep,
    Gsp,
}

impl Switch {
    pub const ALL: [Switch; 5] = [Switch::Unlock, Switch::Hibernate, Switch::Awake, Switch::Sleep, Switch::Gsp];

    pub fn name(self) -> &'static str {
        match self {
            Switch::Unlock => "unlock",
            Switch::Hibernate => "hibernate",
            Switch::Awake => "awake",
            Switch::Sleep => "sleep",
            Switch::Gsp => "gsp",
        }
    }
}

/// What has to be changed in the BIOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    SecureBoot,
    Csm,
    FastBoot,
}

/// How the board is reached before Windows starts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Board {
    /// The maker for the user, for example MSI. Empty if it is not one of the known ones.
    pub maker: &'static str,
    pub slug: &'static str,
    pub boot_key: &'static str,
    /// MSI has moved some settings with the newer chipsets.
    newer_msi: bool,
    /// Field-confirmed board where Fast Boot / Ultra Fast Boot breaks startup timing (#78).
    pub fast_boot_risk: bool,
}

impl Board {
    pub fn new(maker: &str, product: &str) -> Board {
        let newer = ["A620", "B650", "B840", "B850", "X670", "X870", "H610", "B660", "Z690", "B760", "Z790", "H810", "B860", "Z890"];
        let product = product.to_ascii_uppercase();
        let board = Board::from_maker(maker);
        let fast_boot_risk = board.slug == "asrock" && product.contains("B760M");
        Board { newer_msi: board.slug == "msi" && newer.iter().any(|chipset| product.contains(chipset)), fast_boot_risk, ..board }
    }

    fn from_maker(maker: &str) -> Board {
        let m = maker.to_ascii_uppercase();
        let found = [
            ("ASUS", "ASUS", "asus", "F8"),
            ("MICRO-STAR", "MSI", "msi", "F11"),
            ("MSI", "MSI", "msi", "F11"),
            ("ASROCK", "ASRock", "asrock", "F11"),
            ("GIGABYTE", "Gigabyte", "gigabyte", "F12"),
            ("LENOVO", "Lenovo", "lenovo", "F12"),
            ("HEWLETT", "HP", "hp", "F9"),
            ("HP", "HP", "hp", "F9"),
            ("DELL", "Dell", "dell", "F12"),
        ];
        // The two short names must be whole words.
        let words: Vec<&str> = m.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').collect();
        found
            .iter()
            .find(|(name, ..)| if name.len() <= 3 { words.contains(name) } else { m.contains(name) })
            .map(|&(_, maker, slug, boot_key)| Board { maker, slug, boot_key, newer_msi: false, fast_boot_risk: false })
            .unwrap_or_default()
    }

    pub fn keys(&self) -> &'static str {
        if self.boot_key.is_empty() { "F8 / F11 / F12" } else { self.boot_key }
    }

    /// The key for the full menus and the way to the setting, the last part is what to choose there.
    /// Only the names that the makers document are board-specific.
    pub fn way(&self, topic: Topic) -> (&'static str, &'static [&'static str]) {
        const WINDOWS: &str = "Windows OS Configuration";
        match (self.slug, topic) {
            ("asus", Topic::SecureBoot) => ("F7", &["Boot", "Secure Boot", "OS Type", "Other OS"]),
            ("asus", Topic::Csm) => ("F7", &["Boot", "CSM", "Launch CSM", "Disabled"]),
            ("msi", Topic::SecureBoot) if self.newer_msi => ("F7", &["Settings", "Security", "Secure Boot", "Disabled"]),
            ("msi", Topic::SecureBoot) => ("F7", &["Settings", "Advanced", WINDOWS, "Secure Boot", "Disabled"]),
            ("msi", Topic::Csm) if self.newer_msi => ("F7", &["Settings", "Advanced", "BIOS UEFI/CSM Mode", "UEFI"]),
            ("msi", Topic::Csm) => ("F7", &["Settings", "Advanced", WINDOWS, "BIOS UEFI/CSM Mode", "UEFI"]),
            ("asrock", Topic::SecureBoot) => ("F6", &["Security", "Secure Boot", "Disabled"]),
            ("asrock", Topic::Csm) => ("F6", &["Boot", "CSM", "Disabled"]),
            ("gigabyte", Topic::SecureBoot) => ("F2", &["Boot", "Secure Boot", "Disabled"]),
            ("gigabyte", Topic::Csm) => ("F2", &["Boot", "CSM Support", "Disabled"]),
            (_, Topic::SecureBoot) => ("", &["Secure Boot", "Disabled"]),
            (_, Topic::Csm) => ("", &["CSM", "Disabled"]),
            (_, Topic::FastBoot) => ("", &["Fast Boot / Ultra Fast Boot", "Disabled"]),
        }
    }

    /// Where a key for Secure Boot can be added.
    pub fn key_menu(&self) -> &'static [&'static str] {
        match self.slug {
            "asus" => &["Boot", "Secure Boot", "Key Management", "DB Management"],
            "asrock" => &["Security", "Secure Boot", "Key Management", "Authorized Signatures (db)"],
            _ => &["Secure Boot", "Key Management", "Authorized Signatures (db)"],
        }
    }
}

/// The user went back to an older version on purpose.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Choice {
    /// For example v2.6.0.
    pub version: String,
    /// The version that was set up before. It may have worked, see `Pc::instead_ran`.
    pub instead_of: String,
    pub reported: bool,
}

/// A log proves that an older version has unlocked this card in this PC.
#[derive(Debug, Clone, PartialEq)]
pub struct Worked {
    pub version: String,
    /// Year, month and day of the last time.
    pub date: (u16, u16, u16),
}

/// What mbr2gpt of Windows says about the change from the old BIOS mode to UEFI. It only checks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToUefi {
    /// Only an administrator can check it.
    #[default]
    NeedsAdmin,
    Possible,
    /// The layout of the drive does not fit, for example more than 3 partitions.
    Impossible,
    /// BitLocker has to pause first.
    Encrypted,
    /// The check itself did not work.
    Unknown,
}

impl ToUefi {
    /// Return codes from learn.microsoft.com/windows/deployment/mbr-to-gpt.
    pub fn from_code(code: Option<i32>) -> ToUefi {
        match code {
            Some(0) => ToUefi::Possible,
            Some(6) => ToUefi::Encrypted,
            Some(7) => ToUefi::Impossible,
            _ => ToUefi::Unknown,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pc {
    pub cards: Vec<Card>,
    pub uefi: bool,
    /// Only looked at if Windows runs in the old BIOS mode.
    pub to_uefi: ToUefi,
    pub key_missing: bool,
    /// Of the unlock that is set up on this PC, see SticklessUpgradeStatus.
    pub status: String,
    pub installed: bool,
    pub paused: bool,
    /// The setup was done since this start of Windows, so the next start installs it.
    pub prepared: bool,
    /// Code of logs::BootResult for this start.
    pub partial: Option<(u32,u32)>,
    pub boot: &'static str,
    pub driver_without_log: bool,
    pub uncertain_csm: bool,
    pub guard_aspm: Option<u32>,
    pub blackwell_only: bool,
    pub console_gap: bool,
    /// The anti-cheat program of Valorant.
    pub vanguard: bool,
    pub guard_partial: bool,
    pub diagnostics: String,
    pub boot_number: &'static str,
    /// The start with the log came from a USB stick. Only looked at if CSM has stopped it.
    pub from_stick: bool,
    /// How often the PC has started without the unlock menu, although everything is prepared.
    pub missed: u32,
    /// More than one extra partition, so nobody knows which one the BIOS should use.
    pub two_partitions: bool,
    /// Windows has encrypted the extra partition, so the BIOS cannot read it (#51, #53).
    pub encrypted: bool,
    /// True when the latest failed boot log stopped because UEFI reported zero active GOP handles (#63).
    pub no_display_at_boot: bool,
    /// The start stopped at a damaged file (#147). True if it is on a USB stick, false for this PC.
    pub damaged: Option<bool>,
    /// A log of this start exists.
    pub has_log: bool,
    /// Only RTX 20 cards: the unlock may be on the boot partition of Windows, and without administrator
    /// rights nobody can see it, its version or its logs.
    pub out_of_sight: bool,
    pub fast_boot: bool,
    pub bitlocker: bool,
    pub lock_unknown: bool,
    pub modern_standby: bool,
    pub laptop: bool,
    pub has_partition: bool,
    /// Only RTX 20 cards: the boot partition of Windows has enough room, so no drive has to give up space.
    pub no_partition_needed: bool,
    pub drives: Vec<Drive>,
    /// The version of the unlock on this PC, for example v2.6.0.
    pub version: String,
    pub older: Option<Choice>,
    pub worked: Option<Worked>,
    /// The version that the chosen older one replaced has unlocked the card here, so there is nothing to report.
    pub instead_ran: bool,
    pub switches: Vec<(Switch, bool)>,
    pub board: Board,
    /// A measured value of the locked card from an earlier test, in TFLOPS.
    pub before: Option<f64>,
    pub baselines: crate::history::Baselines,
    pub changes: String,
}

impl Pc {
    pub fn unlocked(&self) -> bool {
        self.boot == "UNLOCKED"
    }

    /// The error number for the window and for the report. `measured`: what the speed test says about the card.
    /// At stock speed the log is wrong or missing, so neither "unlocked" nor "no log" is the answer.
    pub fn number(&self, measured: Option<bool>) -> &'static str {
        if measured == Some(false) && matches!(self.boot, "UNLOCKED" | "UNKNOWN") { "E11" } else { self.boot_number }
    }

    /// The unlock ran at this start and did not work, or it has switched itself off after three such starts.
    pub fn failed(&self) -> bool {
        matches!(self.boot, "FAILED" | "AUTO_DISABLED" | "FAST_BOOT_RACE")
    }

    /// The newer version that the user went back from, if the older one has unlocked the card now and the newer
    /// one never has here. Otherwise the older version itself is what did not work.
    /// `measured`: what the speed test says about the card. It knows better than the log.
    pub fn replaced(&self, measured: Option<bool>) -> Option<&Choice> {
        let older_works = measured.unwrap_or(matches!(self.boot, "UNLOCKED" | "UNLOCKED_BEFORE_SLEEP"));
        self.older.as_ref().filter(|_| older_works && !self.instead_ran)
    }

    /// The files fit somewhere without taking space from a drive.
    fn has_room(&self) -> bool {
        self.has_partition || self.no_partition_needed
    }

    /// The older version that can come back with one click, because it has worked here.
    pub fn way_back(&self) -> Option<&Worked> {
        self.worked.as_ref().filter(|w| self.installed && w.version != self.version)
    }

    /// The switches below the first card. The one for the unlock itself stands in the first card.
    pub fn more_switches(&self) -> impl Iterator<Item = (Switch, bool)> + '_ {
        let in_use = self.installed || self.unlocked();
        self.switches.iter().copied().filter(move |&(switch, on)| match switch {
            Switch::Unlock => false,
            // The setup switches it on by itself, and the removal switches it off again.
            Switch::Gsp => !(on && self.installed),
            // Many people have Hibernate in the Start menu anyway. That says nothing about the unlock.
            Switch::Hibernate => in_use,
            // Idle Guard is mainly for laptops (costs battery); keep it visible if already on so anyone can disable it.
            Switch::Awake => on || self.guard_partial || (self.laptop && in_use),
            _ => on || in_use,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Gsp,
    Unpause,
    Partition,
    Remove,
    Install,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// Set up without a stick.
    Ready,
    Older,
    SwitchedOff,
    Replace,
    Paused,
    Done,
    /// The unlock ran and did not work.
    Failed,
    /// Everything is prepared, only the restart is missing.
    Prepared,
    /// Everything is prepared, but the PC started without the unlock menu.
    Waiting,
    /// The unlock menu has stopped, because CSM is on in the BIOS.
    Csm,
    SecureBoot,
    FastBoot,
    /// The user has to delete the extra partitions, because the program never picks one of them.
    TwoPartitions,
    /// BitLocker is on the extra partition.
    Encrypted,
    OldBios,
    NoSpace,
    NoCard,
    WrongCard,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub offer: Offer,
    pub steps: Vec<Step>,
}

impl Plan {
    fn only(offer: Offer) -> Plan {
        Plan { offer, steps: Vec::new() }
    }
}

pub fn make_plan(pc: &Pc) -> Plan {
    if !pc.cards.iter().any(|c| c.supported) {
        return Plan::only(if pc.cards.is_empty() { Offer::NoCard } else { Offer::WrongCard });
    }
    if !pc.uefi {
        return Plan::only(Offer::OldBios);
    }
    // A log of this start proves that the unlock came from somewhere else.
    if pc.two_partitions && !pc.has_log {
        return Plan::only(Offer::TwoPartitions);
    }
    if pc.encrypted && !pc.has_log {
        return Plan::only(Offer::Encrypted);
    }
    // Nothing has to be copied again. What is still to do in the BIOS comes first.
    if pc.prepared && !pc.paused {
        return Plan::only(match pc.boot {
            "CSM_STOPPED" => Offer::Csm,
            _ if pc.key_missing => Offer::SecureBoot,
            _ => Offer::Prepared,
        });
    }
    let current = pc.status == "up_to_date" || pc.older.is_some();
    let has_room = pc.has_room();
    // For a second try nothing is set up again if it came from the stick, if it is the chosen older
    // version, or if a drive would have to give up space for it.
    if pc.failed() && (!pc.installed || current && !has_room || matches!(pc.boot, "FAILED" | "FAST_BOOT_RACE") && pc.older.is_some()) {
        return Plan::only(Offer::Failed);
    }
    // Nobody asked for a setup on this PC. Only the setting in the BIOS is missing.
    if pc.boot == "CSM_STOPPED" && pc.from_stick && !pc.installed {
        return Plan::only(Offer::Csm);
    }
    let started_later = ["FAILED", "AUTO_DISABLED", "FAST_BOOT_RACE", "MENU_NOT_STARTED", "CSM_STOPPED"].contains(&pc.boot);
    if current && !started_later {
        return if pc.paused {
            Plan { offer: Offer::Paused, steps: vec![Step::Unpause] }
        } else if !pc.has_log && pc.key_missing {
            // The setup also puts the key for Secure Boot on this PC.
            let again = has_room && pc.older.is_none();
            Plan { offer: Offer::SecureBoot, steps: if again { vec![Step::Install] } else { Vec::new() } }
        } else if !pc.has_log && pc.fast_boot {
            Plan::only(Offer::FastBoot)
        } else {
            Plan::only(Offer::Done)
        };
    }
    if !has_room && pc.drives.is_empty() {
        return Plan::only(if pc.failed() { Offer::Failed } else { Offer::NoSpace });
    }
    let offer = match (pc.boot, pc.status.as_str()) {
        ("MENU_NOT_STARTED", _) => Offer::Waiting,
        ("CSM_STOPPED", _) => Offer::Csm,
        _ if pc.failed() => Offer::Failed,
        (_, "reinstall_via_remove_recommended") => Offer::Replace,
        (_, "installed_not_in_driver_order") => Offer::SwitchedOff,
        (_, "in_place_ok") => Offer::Older,
        _ => Offer::Ready,
    };
    let steps = [
        (Step::Gsp, pc.cards.iter().any(|c| c.supported && c.needs_gsp)),
        (Step::Unpause, pc.paused),
        (Step::Partition, !has_room),
        // If the menu froze during an update, the next try goes without the older driver (#117).
        (Step::Remove, pc.older.is_none()
            && (pc.status == "reinstall_via_remove_recommended" || pc.installed && pc.console_gap && pc.missed > 0)),
        (Step::Install, true),
    ];
    Plan { offer, steps: steps.into_iter().filter(|(_, needed)| *needed).map(|(step, _)| step).collect() }
}

/// Everything is copied once more, although only the restart seems to be missing. It never takes
/// space from a drive, because what is prepared already has its place.
pub fn plan_once_more(pc: &Pc) -> Plan {
    let mut plan = make_plan(&Pc { prepared: false, no_partition_needed: pc.no_partition_needed || pc.prepared, ..pc.clone() });
    let possible = !matches!(plan.offer, Offer::NoCard | Offer::WrongCard | Offer::OldBios | Offer::TwoPartitions | Offer::Encrypted | Offer::NoSpace);
    if possible && (pc.prepared || pc.damaged == Some(false)) && !plan.steps.contains(&Step::Install) {
        plan.steps.push(Step::Install);
    }
    plan
}

/// How people say it: 3.0 for v3.0.0, but 2.4.1 for v2.4.1.
pub fn short(tag: &str) -> &str {
    let plain = tag.strip_prefix('v').unwrap_or(tag);
    plain.strip_suffix(".0").filter(|rest| rest.contains('.')).unwrap_or(plain)
}

/// True if `latest` (for example v3.1.0) is newer than `current`.
pub fn is_newer(current: &str, latest: &str) -> bool {
    // This program can be a test version itself. read_release() never takes one from GitHub.
    version_order(latest).zip(version_order(current)).is_some_and(|(l, c)| l > c)
}

/// For comparing. A test version such as v3.0.3-test.1 comes before v3.0.3.
pub fn version_order(tag: &str) -> Option<([u32; 3], bool)> {
    let plain = tag.split('-').next()?;
    Some((parse_version(plain)?, plain == tag))
}

/// Only plain release versions such as v3.0.0.
pub fn parse_version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v')?.split('.').map(|p| {
        let plain = !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| p.parse().ok()).flatten()
    });
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
pub fn sample_pc() -> Pc {
    Pc {
        cards: vec![Card { name: "NVIDIA GeForce RTX 4090".into(), supported: true, ..Card::default() }],
        uefi: true,
        status: "not_installed".into(),
        boot: "UNKNOWN",
        boot_number: "E12",
        drives: vec![
            Drive { letter: "D".into(), label: "Daten".into(), free_gb: 812.4, total_gb: 1863.0 },
            Drive { letter: "C".into(), label: "Windows".into(), free_gb: 95.1, total_gb: 930.5 },
        ],
        board: Board::new("Micro-Star International Co., Ltd.", "MEG X570 ACE (MS-7C35)"),
        ..Pc::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(change: impl Fn(&mut Pc)) -> Plan {
        let mut pc = sample_pc();
        change(&mut pc);
        make_plan(&pc)
    }

    #[test]
    fn a_new_pc_gets_a_partition_and_the_unlock() {
        assert_eq!(with(|_| ()), Plan { offer: Offer::Ready, steps: vec![Step::Partition, Step::Install] });
        assert_eq!(with(|p| p.has_partition = true).steps, vec![Step::Install]);
        assert_eq!(with(|p| p.cards[0].needs_gsp = true).steps, vec![Step::Gsp, Step::Partition, Step::Install]);
    }

    #[test]
    fn an_installed_unlock_is_updated_replaced_or_switched_on() {
        let installed = |status: &'static str, paused: bool| {
            with(move |p| {
                p.status = status.into();
                p.has_partition = true;
                p.paused = paused;
            })
        };
        assert_eq!(installed("in_place_ok", false), Plan { offer: Offer::Older, steps: vec![Step::Install] });
        assert_eq!(installed("in_place_ok", true).steps, vec![Step::Unpause, Step::Install]);
        // The older driver may have made the menu freeze (#117).
        let frozen = |missed: u32| with(|p| (p.installed, p.has_partition, p.console_gap, p.missed, p.status) = (true, true, true, missed, "in_place_ok".into())).steps;
        assert_eq!((frozen(1), frozen(0)), (vec![Step::Remove, Step::Install], vec![Step::Install]));
        assert_eq!(installed("installed_not_in_driver_order", false).offer, Offer::SwitchedOff);
        assert_eq!(
            installed("reinstall_via_remove_recommended", false),
            Plan { offer: Offer::Replace, steps: vec![Step::Remove, Step::Install] }
        );
        assert_eq!(installed("up_to_date", true), Plan { offer: Offer::Paused, steps: vec![Step::Unpause] });
        assert_eq!(installed("up_to_date", false), Plan::only(Offer::Done));
    }

    #[test]
    fn all_switches_are_there_as_soon_as_the_unlock_is() {
        use Switch::*;
        let shown = |change: fn(&mut Pc)| {
            let mut pc = Pc { installed: true, switches: Switch::ALL[..4].iter().map(|&s| (s, s == Unlock)).collect(), ..sample_pc() };
            change(&mut pc);
            pc.more_switches().map(|(s, _)| s).collect::<Vec<_>>()
        };
        assert_eq!(shown(|_| ()), [Hibernate, Sleep]);
        assert_eq!(shown(|p| p.laptop = true), [Hibernate, Awake, Sleep]);
        assert_eq!(shown(|p| p.switches.push((Gsp, true))), [Hibernate, Sleep]);
        assert_eq!(shown(|p| p.switches.push((Gsp, false))), [Hibernate, Sleep, Gsp]);
        // Unlocked by the stick.
        assert_eq!(shown(|p| (p.installed, p.boot) = (false, "UNLOCKED")), [Hibernate, Sleep]);
        assert_eq!(shown(|p| (p.installed, p.boot, p.laptop) = (false, "UNLOCKED", true)), [Hibernate, Awake, Sleep]);
        // Before that only what is on, so that it can be switched off again, and what an RTX 20 card needs.
        assert_eq!(shown(|p| p.installed = false), []);
        assert_eq!(shown(|p| (p.installed, p.switches[2].1) = (false, true)), [Awake]);
        assert_eq!(shown(|p| (p.installed, p.switches[3].1) = (false, true)), [Sleep]);
        assert_eq!(shown(|p| (p.installed, p.switches[1].1) = (false, true)), []);
        assert_eq!(shown(|p| {
            p.installed = false;
            p.switches.push((Gsp, false));
        }), [Gsp]);
    }

    #[test]
    fn a_failed_start_is_not_called_a_missing_setup() {
        let failed = |boot: &'static str, change: fn(&mut Pc)| {
            with(move |p| {
                (p.boot, p.status, p.has_partition, p.has_log) = (boot, "up_to_date".into(), true, true);
                p.installed = true;
                change(p);
            })
        };
        assert_eq!(failed("FAILED", |_| ()), Plan { offer: Offer::Failed, steps: vec![Step::Install] });
        assert_eq!(failed("AUTO_DISABLED", |p| p.paused = true).steps, [Step::Unpause, Step::Install]);
        // It is on the boot partition of Windows, so a second try is only a restart.
        assert_eq!(failed("FAILED", |p| p.has_partition = false), Plan::only(Offer::Failed));
        assert_eq!(failed("CSM_STOPPED", |p| p.status = "not_installed".into()), Plan { offer: Offer::Csm, steps: vec![Step::Install] });
        assert_eq!(failed("MENU_NOT_STARTED", |p| p.key_missing = true), Plan { offer: Offer::Waiting, steps: vec![Step::Install] });
        // It did not work from the stick, so it does not go on the PC now.
        assert_eq!(with(|p| p.boot = "FAILED"), Plan::only(Offer::Failed));
        assert_eq!(with(|p| (p.boot, p.from_stick) = ("CSM_STOPPED", true)), Plan::only(Offer::Csm));
    }

    #[test]
    fn an_encrypted_partition_comes_before_every_restart() {
        let encrypted = |change: fn(&mut Pc)| {
            with(move |p| {
                (p.has_partition, p.encrypted) = (true, true);
                change(p);
            })
        };
        // Also right after the setup, because the next start would not find the menu.
        for change in [(|_| ()) as fn(&mut Pc), |p| p.prepared = true, |p| p.boot = "MENU_NOT_STARTED", |p| p.key_missing = true, |p| p.status = "up_to_date".into()] {
            assert_eq!(encrypted(change), Plan::only(Offer::Encrypted));
        }
        // The unlock runs, so it comes from somewhere else.
        assert_eq!(encrypted(|p| (p.boot, p.has_log, p.status) = ("UNLOCKED", true, "up_to_date".into())), Plan::only(Offer::Done));
        // There is a second one. "Remove the unlock" deletes none of the two, so the program must not lead there.
        for change in [(|p| p.two_partitions = true) as fn(&mut Pc), |p| (p.two_partitions, p.encrypted) = (true, false)] {
            assert_eq!(encrypted(change), Plan::only(Offer::TwoPartitions));
        }
        assert_eq!(encrypted(|p| (p.two_partitions, p.boot, p.has_log, p.status) = (true, "UNLOCKED", true, "up_to_date".into())), Plan::only(Offer::Done));
    }

    #[test]
    fn preparing_again_always_copies_but_never_takes_space() {
        let again = |change: fn(&mut Pc)| {
            let mut pc = sample_pc();
            pc.prepared = true;
            change(&mut pc);
            assert_eq!(make_plan(&pc).steps, [], "only the restart is missing");
            plan_once_more(&pc).steps
        };
        assert_eq!(again(|p| p.has_partition = true), [Step::Install]);
        // RTX 20: the boot partition of Windows is almost full after the first setup.
        assert_eq!(again(|p| p.no_partition_needed = false), [Step::Install]);
        assert_eq!(again(|p| (p.has_partition, p.status) = (true, "up_to_date".into())), [Step::Install]);
        assert_eq!(again(|p| (p.has_partition, p.cards[0].needs_gsp) = (true, true)), [Step::Gsp, Step::Install]);
        assert_eq!(again(|p| (p.has_partition, p.encrypted) = (true, true)), []);
        // Nothing is prepared: the normal plan.
        assert_eq!(plan_once_more(&sample_pc()), make_plan(&sample_pc()));
    }

    #[test]
    fn mbr2gpt_says_more_than_yes_or_no() {
        let found = [Some(0), Some(6), Some(7), Some(5), Some(100), None].map(ToUefi::from_code);
        assert_eq!(found, [ToUefi::Possible, ToUefi::Encrypted, ToUefi::Impossible, ToUefi::Unknown, ToUefi::Unknown, ToUefi::Unknown]);
        // It must never change anything.
        let source = include_str!("pc.rs");
        assert!(source.contains("[\"/validate\", \"/allowFullOS\"]") && !source.contains("\"/convert\""));
    }

    #[test]
    fn an_older_version_that_was_chosen_stays() {
        let chosen = |boot: &'static str| {
            with(move |p| {
                (p.boot, p.status, p.has_partition, p.has_log) = (boot, "in_place_ok".into(), true, true);
                p.installed = true;
                p.older = Some(Choice { version: "v2.6.0".into(), instead_of: "v3.0.0".into(), reported: true });
            })
        };
        assert_eq!(chosen("UNLOCKED"), Plan::only(Offer::Done));
        assert_eq!(chosen("FAILED"), Plan::only(Offer::Failed));
        assert_eq!((short("v3.0.0"), short("v2.4.1"), short("v10.0.0")), ("3.0", "2.4.1", "10.0"));
    }

    #[test]
    fn problems_come_before_the_setup() {
        assert_eq!(with(|p| p.cards.clear()).offer, Offer::NoCard);
        assert_eq!(with(|p| p.cards[0].supported = false).offer, Offer::WrongCard);
        assert_eq!(with(|p| p.uefi = false).offer, Offer::OldBios);
        // The setup prepares everything first and then goes to the BIOS.
        assert_eq!(with(|p| p.key_missing = true).offer, Offer::Ready);
        assert_eq!(with(|p| p.drives.clear()).offer, Offer::NoSpace);
        let turing = with(|p| {
            p.drives.clear();
            p.no_partition_needed = true;
        });
        assert_eq!(turing, Plan { offer: Offer::Ready, steps: vec![Step::Install] });
        let skipped = |has_log: bool, key_missing: bool| {
            with(move |p| {
                p.status = "up_to_date".into();
                p.fast_boot = true;
                p.has_log = has_log;
                p.key_missing = key_missing;
                // A finished setup needs no free space.
                p.drives.clear();
            })
            .offer
        };
        assert_eq!((skipped(false, false), skipped(true, false)), (Offer::FastBoot, Offer::Done));
        // Secure Boot was switched on later.
        assert_eq!((skipped(false, true), skipped(true, true)), (Offer::SecureBoot, Offer::Done));
        let with_room = with(|p| (p.status, p.key_missing, p.has_partition) = ("up_to_date".into(), true, true));
        assert_eq!(with_room, Plan { offer: Offer::SecureBoot, steps: vec![Step::Install] });
    }

    #[test]
    fn boards_and_versions_are_recognized() {
        assert_eq!(Board::from_maker("ASUSTeK COMPUTER INC.").boot_key, "F8");
        assert_eq!(Board::from_maker("Gigabyte Technology Co., Ltd.").slug, "gigabyte");
        assert_eq!(Board::from_maker("HP").boot_key, "F9");
        assert_eq!(Board::from_maker("Shphere Tech").keys(), "F8 / F11 / F12");
        let msi = |product| Board::new("Micro-Star International Co., Ltd.", product).way(Topic::SecureBoot).1;
        assert!(msi("MEG X570 ACE (MS-7C35)").contains(&"Windows OS Configuration"));
        assert_eq!(msi("MAG B650 TOMAHAWK WIFI (MS-7D75)"), ["Settings", "Security", "Secure Boot", "Disabled"]);
        assert!(is_newer("v2.6.0", "v3.0.0") && is_newer("v3.0.9", "v3.0.10"));
        assert!(!is_newer("v3.0.0", "v3.0.0") && !is_newer("v3.0.0", "v2.6.0"));
        assert!(is_newer("v3.0.3-test.1", "v3.0.3") && is_newer("v3.0.2", "v3.0.3-test.1") && !is_newer("v3.0.3-test.1", "v3.0.2"));
        for bad in ["3.0.0", "v3.0", "v3.0.0-rc1", "v3.0.0.1", "v3..0", "v../..", ""] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }

    #[test]
    fn fast_boot_race_counts_as_a_failed_start() {
        let mut p = sample_pc();
        p.status = "up_to_date".into();
        p.installed = true;
        p.has_partition = true;
        p.boot = "FAST_BOOT_RACE";
        p.boot_number = "E10";
        p.has_log = true;
        p.older = Some(Choice { version: "v2.6.0".into(), instead_of: "v3.0.2".into(), reported: false });
        assert!(p.failed());
        assert_eq!(make_plan(&p).offer, Offer::Failed);
        assert!(Board::new("ASRock", "B760M PG Lightning/D4").fast_boot_risk);
        assert!(!Board::new("ASRock", "B550M Pro4").fast_boot_risk);
        assert!(!Board::new("ASUSTeK COMPUTER INC.", "TUF GAMING B760M-PLUS").fast_boot_risk);
    }
}
