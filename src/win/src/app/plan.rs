//! What the window offers first, decided from the state of this PC. No system calls here.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card {
    pub name: String,
    pub supported: bool,
    /// An RTX 20 card without the setting EnableGpuFirmware=1.
    pub needs_gsp: bool,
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

/// How the board is reached before Windows starts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Board {
    pub slug: &'static str,
    pub boot_key: &'static str,
}

impl Board {
    pub fn from_maker(maker: &str) -> Board {
        let m = maker.to_ascii_uppercase();
        let found = [
            ("ASUS", "asus", "F8"),
            ("MICRO-STAR", "msi", "F11"),
            ("MSI", "msi", "F11"),
            ("ASROCK", "asrock", "F11"),
            ("GIGABYTE", "gigabyte", "F12"),
            ("LENOVO", "lenovo", "F12"),
            ("HEWLETT", "hp", "F9"),
            ("HP", "hp", "F9"),
            ("DELL", "dell", "F12"),
        ];
        // The two short names must be whole words.
        let words: Vec<&str> = m.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').collect();
        found
            .iter()
            .find(|(name, ..)| if name.len() <= 3 { words.contains(name) } else { m.contains(name) })
            .map(|&(_, slug, boot_key)| Board { slug, boot_key })
            .unwrap_or_default()
    }

    pub fn keys(&self) -> &'static str {
        if self.boot_key.is_empty() { "F8 / F11 / F12" } else { self.boot_key }
    }

    /// Only the names that the makers document are board-specific.
    pub fn key_menu(&self) -> &'static str {
        match self.slug {
            "asus" => "Boot > Secure Boot > Key Management > DB Management",
            "asrock" => "Security > Secure Boot > Key Management > Authorized Signatures (db)",
            _ => "Secure Boot > Key Management > Authorized Signatures (db)",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pc {
    pub cards: Vec<Card>,
    pub uefi: bool,
    pub key_missing: bool,
    /// Of the unlock that is set up on this PC, see SticklessUpgradeStatus.
    pub status: String,
    pub installed: bool,
    pub paused: bool,
    /// Code of logs::BootResult for this start.
    pub boot: &'static str,
    pub boot_number: &'static str,
    /// A log of this start exists.
    pub has_log: bool,
    pub fast_boot: bool,
    pub bitlocker: bool,
    pub modern_standby: bool,
    pub laptop: bool,
    pub has_partition: bool,
    pub drives: Vec<Drive>,
    pub switches: Vec<(Switch, bool)>,
    pub board: Board,
    /// A measured value of the locked card from an earlier test, in TFLOPS.
    pub before: Option<f64>,
}

impl Pc {
    pub fn unlocked(&self) -> bool {
        self.boot == "UNLOCKED"
    }

    /// Here the card is locked again after sleep: RTX 20, Modern Standby, or a start from the stick.
    fn sleep_locks(&self) -> bool {
        self.modern_standby || !self.installed || self.switches.iter().any(|(s, _)| *s == Switch::Gsp)
    }

    /// Only the switches that are of use on this PC, and those that are already on.
    pub fn useful_switches(&self) -> impl Iterator<Item = (Switch, bool)> + '_ {
        let in_use = self.installed || self.unlocked();
        self.switches.iter().copied().filter(move |&(switch, on)| match switch {
            Switch::Unlock => self.installed,
            // The setup switches it on by itself, and the removal switches it off again.
            Switch::Gsp => !(on && self.installed),
            Switch::Awake => on || in_use && self.laptop,
            Switch::Hibernate | Switch::Sleep => on || in_use && self.sleep_locks(),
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
    SecureBoot,
    FastBoot,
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
    if pc.status == "up_to_date" {
        return if pc.paused {
            Plan { offer: Offer::Paused, steps: vec![Step::Unpause] }
        } else if !pc.has_log && pc.fast_boot {
            Plan::only(Offer::FastBoot)
        } else {
            Plan::only(Offer::Done)
        };
    }
    if pc.key_missing {
        return Plan::only(Offer::SecureBoot);
    }
    if !pc.has_partition && pc.drives.is_empty() {
        return Plan::only(Offer::NoSpace);
    }
    let offer = match pc.status.as_str() {
        "reinstall_via_remove_recommended" => Offer::Replace,
        "installed_not_in_driver_order" => Offer::SwitchedOff,
        "in_place_ok" => Offer::Older,
        _ => Offer::Ready,
    };
    let steps = [
        (Step::Gsp, pc.cards.iter().any(|c| c.supported && c.needs_gsp)),
        (Step::Unpause, pc.paused),
        (Step::Partition, !pc.has_partition),
        (Step::Remove, offer == Offer::Replace),
        (Step::Install, true),
    ];
    Plan { offer, steps: steps.into_iter().filter(|(_, needed)| *needed).map(|(step, _)| step).collect() }
}

/// True if `latest` (for example v3.1.0) is newer than `current`.
pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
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
        cards: vec![Card { name: "NVIDIA GeForce RTX 4090".into(), supported: true, needs_gsp: false }],
        uefi: true,
        status: "not_installed".into(),
        boot: "UNKNOWN",
        boot_number: "E12",
        drives: vec![
            Drive { letter: "D".into(), label: "Daten".into(), free_gb: 812.4, total_gb: 1863.0 },
            Drive { letter: "C".into(), label: "Windows".into(), free_gb: 95.1, total_gb: 930.5 },
        ],
        board: Board::from_maker("Micro-Star International Co., Ltd."),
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
        assert_eq!(installed("installed_not_in_driver_order", false).offer, Offer::SwitchedOff);
        assert_eq!(
            installed("reinstall_via_remove_recommended", false),
            Plan { offer: Offer::Replace, steps: vec![Step::Remove, Step::Install] }
        );
        assert_eq!(installed("up_to_date", true), Plan { offer: Offer::Paused, steps: vec![Step::Unpause] });
        assert_eq!(installed("up_to_date", false), Plan::only(Offer::Done));
    }

    #[test]
    fn a_switch_is_only_shown_where_it_helps() {
        use Switch::*;
        let shown = |change: fn(&mut Pc)| {
            let mut pc = Pc { installed: true, switches: Switch::ALL[..4].iter().map(|&s| (s, s == Unlock)).collect(), ..sample_pc() };
            change(&mut pc);
            pc.useful_switches().map(|(s, _)| s).collect::<Vec<_>>()
        };
        assert_eq!(shown(|_| ()), [Unlock]);
        assert_eq!(shown(|p| p.laptop = true), [Unlock, Awake]);
        assert_eq!(shown(|p| p.modern_standby = true), [Unlock, Hibernate, Sleep]);
        assert_eq!(shown(|p| p.switches.push((Gsp, true))), [Unlock, Hibernate, Sleep]);
        assert_eq!(shown(|p| p.switches.push((Gsp, false))), [Unlock, Hibernate, Sleep, Gsp]);
        // What is on can always be switched off again.
        assert_eq!(shown(|p| p.switches[3].1 = true), [Unlock, Sleep]);
        assert_eq!(shown(|p| p.installed = false), []);
        // Unlocked by the stick.
        assert_eq!(shown(|p| (p.installed, p.boot) = (false, "UNLOCKED")), [Hibernate, Sleep]);
    }

    #[test]
    fn problems_come_before_the_setup() {
        assert_eq!(with(|p| p.cards.clear()).offer, Offer::NoCard);
        assert_eq!(with(|p| p.cards[0].supported = false).offer, Offer::WrongCard);
        assert_eq!(with(|p| p.uefi = false).offer, Offer::OldBios);
        assert_eq!(with(|p| p.key_missing = true).offer, Offer::SecureBoot);
        assert_eq!(with(|p| p.drives.clear()).offer, Offer::NoSpace);
        let skipped = |has_log: bool| {
            with(move |p| {
                p.status = "up_to_date".into();
                p.fast_boot = true;
                p.has_log = has_log;
                // A finished setup needs neither the key nor free space.
                p.key_missing = true;
                p.drives.clear();
            })
            .offer
        };
        assert_eq!((skipped(false), skipped(true)), (Offer::FastBoot, Offer::Done));
    }

    #[test]
    fn boards_and_versions_are_recognized() {
        assert_eq!(Board::from_maker("ASUSTeK COMPUTER INC.").boot_key, "F8");
        assert_eq!(Board::from_maker("Gigabyte Technology Co., Ltd.").slug, "gigabyte");
        assert_eq!(Board::from_maker("HP").boot_key, "F9");
        assert_eq!(Board::from_maker("Shphere Tech").keys(), "F8 / F11 / F12");
        assert!(is_newer("v2.6.0", "v3.0.0") && is_newer("v3.0.9", "v3.0.10"));
        assert!(!is_newer("v3.0.0", "v3.0.0") && !is_newer("v3.0.0", "v2.6.0"));
        for bad in ["3.0.0", "v3.0", "v3.0.0-rc1", "v3.0.0.1", "v3..0", "v../..", ""] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }
}
