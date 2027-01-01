//! Every text of the window in English, German and Chinese.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    De,
    Zh,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::De, Lang::En, Lang::Zh];

    pub fn from_code(code: &str) -> Lang {
        match gpu_unlock::logs::normalize_lang_code(code) {
            "de" => Lang::De,
            "zh" => Lang::Zh,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
            Lang::Zh => "zh",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::De => "DE",
            Lang::Zh => "中文",
        }
    }
}

macro_rules! texts {
    ($($name:ident: $en:literal, $de:literal, $zh:literal;)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum T { $($name),* }

        #[cfg(test)]
        pub const ALL: &[T] = &[$(T::$name),*];

        pub fn text(key: T, lang: Lang) -> &'static str {
            match (key, lang) {
                $((T::$name, Lang::En) => $en, (T::$name, Lang::De) => $de, (T::$name, Lang::Zh) => $zh,)*
            }
        }
    };
}

/// The text with `{0}`, `{1}` and so on replaced.
pub fn fill(key: T, lang: Lang, values: &[&str]) -> String {
    let mut out = text(key, lang).to_string();
    for (i, value) in values.iter().enumerate() {
        out = out.replace(&format!("{{{i}}}"), value);
    }
    out
}

texts! {
    By: "by BrightRaider", "von BrightRaider", "BrightRaider 制作";
    ByCurrent: "{0} is the newest version", "{0} ist aktuell", "{0} 已是最新版本";
    ByOlder: "You are using {0}", "Du nutzt die {0}", "正在使用 {0}";
    ToNewest: "To the newest version", "Zur neuesten Version", "换回最新版本";
    OlderVersion: "Older version", "Ältere Version", "旧版本";
    TryNew: "Try {0}", "{0} ausprobieren", "试用 {0}";
    Checking: "Checking your PC...", "Ich prüfe kurz deinen PC...", "正在检查你的电脑...";

    // The start card
    Ready: "Your card is not unlocked yet", "Deine Karte ist noch nicht entsperrt", "你的显卡还没有解锁";
    CanUnlock: "Your card can be unlocked", "Deine Karte kann entsperrt werden", "你的显卡可以解锁";
    AlreadySetUp: "Already set up? \"Test the speed\" shows if it is unlocked.", "Schon eingerichtet? „Tempo messen“ zeigt, ob sie entsperrt ist.", "已经设置过了？“测速”会显示是否已解锁。";
    SetUp: "Unlock my card", "Karte entsperren", "解锁显卡";
    SetUpWhy: "For this PC. Then you restart once.", "Für diesen PC. Danach startest du einmal neu.", "用于这台电脑。之后重启一次即可。";
    SetUpAlways: "Unlock at every start", "Bei jedem Start entsperren", "每次启动都解锁";
    TakesSpace: "\"{1}\" takes 512 MB from drive {0}:. Your files stay.", "„{1}“ nimmt 512 MB von Laufwerk {0}:. Deine Dateien bleiben.", "“{1}”会从驱动器 {0}: 划出 512 MB。你的文件会保留。";
    TakesSpaceLoad: "\"{1}\" downloads {2} from GitHub and takes 512 MB from drive {0}:. Your files stay.", "„{1}“ lädt {2} von GitHub und nimmt 512 MB von Laufwerk {0}:. Deine Dateien bleiben.", "“{1}”会从 GitHub 下载 {2}，并从驱动器 {0}: 划出 512 MB。你的文件会保留。";
    KeepsDrives: "Your drives stay as they are.", "Deine Laufwerke bleiben, wie sie sind.", "你的驱动器保持不变。";
    KeepsDrivesLoad: "\"{0}\" downloads {1} from GitHub. Your drives stay as they are.", "„{0}“ lädt {1} von GitHub. Deine Laufwerke bleiben, wie sie sind.", "“{0}”会从 GitHub 下载 {1}。你的驱动器保持不变。";
    TheFiles: "the files", "die Dateien", "文件";
    ThenRestart: "Then you restart once.", "Danach startest du einmal neu.", "之后重启一次即可。";
    OtherDrive: "Another drive", "Anderes Laufwerk", "其他驱动器";
    Unlocked: "Your card is unlocked", "Deine Karte ist entsperrt", "你的显卡已解锁";
    SpeedScopeTip: "Faster: image/video AI, training and long prompts; single chats barely.", "Schneller werden Bild- und Video-KI, Training und lange Prompts, einzelne Chats kaum.", "提速明显：图像/视频 AI、训练和长提示词；单轮聊天几乎不变。";
    BootUnknown: "No log for this boot", "Kein Log für diesen Start", "本次启动没有日志";
    CheckSpeed: "Test the speed to see how the card is running.", "Miss das Tempo, um den aktuellen Zustand zu prüfen.", "请测速检查当前显卡状态。";
    PartialBoot: "The boot log reports a partial result. Check the individual cards below.", "Laut Startprotokoll war nur ein Teil der Karten erfolgreich. Prüfe jede Karte einzeln.", "启动日志显示仅部分显卡成功。请逐个检查。";
    NotUnlocked: "Your card is not unlocked", "Deine Karte ist nicht entsperrt", "你的显卡未解锁";
    ByStick: "The USB stick did that at this start. From now on it can happen by itself, without the stick.", "Das hat bei diesem Start der USB-Stick gemacht. Ab jetzt geht es auch von selbst, ohne Stick.", "这次启动由 U 盘完成解锁。以后也可以自动解锁，不需要 U 盘。";
    IsOlder: "An older version is set up on this PC", "Auf diesem PC ist eine ältere Version", "这台电脑上设置的是旧版本";
    ToThis: "One click changes it to {0}.", "Ein Klick wechselt auf die {0}.", "点击一下即可换成 {0}。";
    Refresh: "Update", "Aktualisieren", "更新";
    UpdateTo: "Update to {0}", "Auf {0} aktualisieren", "更新到 {0}";
    UpdateMissed: "The update did not work at the restart. Just try it again.", "Das Update hat beim Neustart nicht geklappt. Versuche es einfach noch einmal.", "重启时更新没有完成，请再试一次。";
    UpdateFroze: "The update froze at the restart. The next try removes the old version first.", "Das Update ist beim Neustart hängen geblieben. Der nächste Versuch entfernt zuerst die alte Version.", "重启时更新卡住了。下次尝试会先移除旧版本。";
    UpdateStuck: "The update is still missing. Restart, tap {0} and choose \"GPU Unlock Setup\".", "Das Update fehlt noch. Starte neu, drücke mehrmals {0} und wähle „GPU Unlock Setup“.", "更新仍未完成。请重启并反复按 {0}，然后选择“GPU Unlock Setup”。";
    UpdateOptional: "Your card is already unlocked — updating is optional.", "Deine Karte ist schon entsperrt — das Update ist freiwillig.", "你的显卡已经解锁——更新是可选的。";
    PrepareAgain: "Prepare again", "Erneut vorbereiten", "重新准备";
    IsOff: "The unlock is switched off", "Die Entsperrung ist ausgeschaltet", "解锁已关闭";
    IsOffWhy: "It is set up, but it does not run at the start.", "Sie ist eingerichtet, läuft beim Start aber nicht mit.", "已经设置好，但启动时不会运行。";
    IsPaused: "The unlock is paused", "Die Entsperrung macht Pause", "解锁已暂停";
    IsPausedWhy: "Your card starts as from the factory until you switch it on again.", "Deine Karte startet wie ab Werk, bis du sie wieder einschaltest.", "在重新开启之前，显卡会以出厂状态启动。";
    StillOn: "At this start your card is still unlocked.", "Bei diesem Start ist deine Karte noch entsperrt.", "这次启动时显卡仍处于解锁状态。";
    SwitchOn: "Switch on", "Einschalten", "开启";
    OneThing: "One thing is still missing", "Eine Sache fehlt noch", "还差一件事";
    OneStep: "Almost done. One step is missing", "Fast fertig. Ein Schritt fehlt noch", "快完成了，还差一步";
    RestartAgain: "Almost done. Restart once more", "Fast fertig. Starte noch einmal neu", "快完成了，请再重启一次";
    MenuMissing: "The PC started without the black screen of the unlock.", "Der PC ist ohne den schwarzen Bildschirm der Entsperrung gestartet.", "电脑启动时没有出现解锁的黑色画面。";
    MenuStuck: "The unlock does not start by itself", "Die Entsperrung startet nicht von selbst", "解锁没有自动启动";
    MenuStuckWhy: "The PC started {0} times without the black screen of the unlock. Use a USB stick instead, or report the problem to me.", "Der PC ist {0}-mal ohne den schwarzen Bildschirm der Entsperrung gestartet. Nimm stattdessen einen USB-Stick, oder melde mir das Problem.", "电脑已有 {0} 次启动时没有出现解锁的黑色画面。请改用 U 盘，或向我反馈问题。";
    StickInstead: "You choose it once when the PC starts.", "Du wählst ihn einmal beim Start des PCs aus.", "启动电脑时选择它一次即可。";
    OpenMenu: "No black screen again? Restart, tap {0} and choose \"GPU Unlock Setup\".", "Wieder kein schwarzer Bildschirm? Starte neu, drücke mehrmals {0} und wähle „GPU Unlock Setup“.", "还是没有黑色画面？请重启并反复按 {0}，然后选择“GPU Unlock Setup”。";
    CsmIsOn: "CSM is still on in the BIOS. The screen could stay black with it, so I left your card as it is.", "Im BIOS ist noch CSM an. Damit könnte der Bildschirm schwarz bleiben, deshalb habe ich deine Karte so gelassen, wie sie ist.", "BIOS 中的 CSM 仍然开启。这可能导致黑屏，所以我没有改动你的显卡。";
    KeyMissing: "Secure Boot is on and does not know my key yet.", "Secure Boot ist an und kennt meinen Schlüssel noch nicht.", "安全启动（Secure Boot）已开启，但还不认识我的密钥。";
    FastBoot: "Fast Boot is on in the BIOS and probably skipped the unlock.", "Fast Boot ist im BIOS an und hat die Entsperrung vermutlich übersprungen.", "BIOS 中的 Fast Boot 已开启，可能跳过了解锁。";
    OldBios: "Windows runs in the old BIOS mode (CSM). The unlock needs UEFI. Do not simply switch CSM off, because Windows would not start then.", "Windows läuft im alten BIOS-Modus (CSM). Die Entsperrung braucht UEFI. Schalte CSM nicht einfach aus, denn dann startet Windows nicht mehr.", "Windows 正在旧的 BIOS 模式（CSM）下运行，而解锁需要 UEFI。请不要直接关闭 CSM，否则 Windows 将无法启动。";
    UefiConvertOk: "Good news: this Windows passed the read-only check for switching to UEFI (make a backup first, then follow the guide).", "Gute Nachricht: Dieses Windows hat die reine Prüfung für den Wechsel auf UEFI bestanden (vorher Backup machen, dann der Anleitung folgen).", "好消息：当前 Windows 通过了只读的 UEFI 转换检查（请先备份，再按说明操作）。";
    UefiConvertNo: "The read-only check says this drive cannot be switched to UEFI automatically (for example more than 3 partitions). Do not turn CSM off.", "Laut reiner Prüfung lässt sich dieses Laufwerk nicht automatisch auf UEFI umstellen (z. B. mehr als 3 Partitionen). Schalte CSM nicht aus.", "只读检查显示此硬盘无法自动转换为 UEFI（例如超过 3 个分区）。请不要关闭 CSM。";
    UefiConvertLocked: "This drive is encrypted with BitLocker. Suspend BitLocker before you switch to UEFI, and then follow the guide.", "Dieses Laufwerk ist mit BitLocker verschlüsselt. Halte BitLocker an, bevor du auf UEFI wechselst, und folge dann der Anleitung.", "此硬盘已用 BitLocker 加密。转换为 UEFI 之前请先暂停 BitLocker，然后按说明操作。";
    UefiConvertUnknown: "I could not check whether Windows can switch to UEFI. The guide shows you how to check it yourself.", "Ob Windows auf UEFI wechseln kann, konnte ich nicht prüfen. Die Anleitung zeigt dir, wie du es selbst prüfst.", "我无法检查 Windows 能否转换为 UEFI。说明中有自行检查的方法。";
    UefiConvertAdmin: "Start this program as administrator, then it checks whether Windows can switch to UEFI. It changes nothing.", "Starte dieses Programm als Administrator, dann prüft es, ob Windows auf UEFI wechseln kann. Verändert wird dabei nichts.", "以管理员身份运行本程序，它会检查 Windows 能否转换为 UEFI，不会做任何改动。";
    NoSpace: "No drive in this PC has room for the small extra partition. It needs 1 GB of free space. You can use a USB stick instead.", "Auf keinem Laufwerk ist Platz für die kleine Extra-Partition. Sie braucht 1 GB freien Platz. Du kannst stattdessen einen USB-Stick nehmen.", "没有驱动器能容纳这个小型额外分区，它需要 1 GB 可用空间。你可以改用 U 盘。";
    TakeStick: "Use a USB stick", "USB-Stick nehmen", "使用 U 盘";
    NoCard: "No NVIDIA card found", "Keine NVIDIA-Karte gefunden", "未找到 NVIDIA 显卡";
    WrongCard: "This card is not supported", "Diese Karte wird nicht unterstützt", "不支持此显卡";
    Blackwell: "RTX 50 series (Blackwell) is currently unsupported. No support request is needed.", "RTX 50 (Blackwell) wird derzeit nicht unterstützt. Eine Supportanfrage ist dafür nicht nötig.", "目前不支持 RTX 50 系列 (Blackwell)，无需提交支持请求。";
    DriverBoot: "Check BIOS → Boot → Fast Boot / Ultra Fast → Disabled, even if Windows reports no Fast Boot.", "Prüfe im BIOS → Boot → Fast Boot / Ultra Fast → Disabled, auch wenn Windows keinen Schnellstart erkennt.", "请检查 BIOS → Boot → Fast Boot / Ultra Fast → Disabled，即使 Windows 未检测到快速启动。";
    ProbeStopped: "The setup has stopped", "Die Einrichtung wurde angehalten", "安装已停止";
    ProbeUnclear: "It was unclear at the start whether CSM is still on in the BIOS. A USB stick can unlock the card anyway.", "Beim Start war unklar, ob CSM im BIOS noch an ist. Mit einem USB-Stick kannst du die Karte trotzdem entsperren.", "启动时无法确定 BIOS 中的 CSM 是否仍然开启。使用 U 盘仍然可以解锁显卡。";
    PlanChanged: "PCIe power saving is on in the current AC power plan.", "Im aktuellen Energiesparplan ist PCIe-Stromsparen bei Netzbetrieb aktiv.", "当前电源计划在接通电源时启用了 PCIe 节能。";
    ReapplyAwake: "Apply again", "Erneut anwenden", "重新应用";
    UndoAwake: "Restore power settings", "Energieeinstellungen zurücksetzen", "恢复电源设置";
    PartialGuard: "\"Keep the card awake\" only works in part.", "„Karte wach halten“ wirkt nur teilweise.", "“保持显卡唤醒”只有部分生效。";
    ConsoleGap: "The unlock froze at the restart before its menu was visible. Please report the problem to me, the log goes with it.", "Die Entsperrung ist beim Neustart hängen geblieben, bevor ihr Menü zu sehen war. Melde mir das Problem bitte, das Log geht mit.", "重启时解锁在菜单出现之前卡住了。请点击“反馈问题”告诉我，日志会一并附上。";
    NoTensor: "It has no Tensor cores, so there is nothing to unlock.", "Sie hat keine Tensor-Kerne, deshalb gibt es nichts zu entsperren.", "它没有 Tensor 核心，所以没有可解锁的内容。";
    OtherPc: "You can still prepare a USB stick for another PC.", "Du kannst trotzdem einen USB-Stick für einen anderen PC vorbereiten.", "你仍然可以为其他电脑制作 U 盘。";
    RequestSupport: "Request support", "Unterstützung anfragen", "申请支持";
    RequestSupportWhy: "Copies your card info for GitHub (no terminal needed).", "Kopiert deine Karteninfos für GitHub (ohne Terminal).", "将显卡信息复制到剪贴板，方便发到 GitHub（无需命令行）。";
    EncryptionUnknown: "Encryption unknown. Check your recovery key.", "Verschlüsselung unbekannt. Prüfe deinen Recovery-Key.", "无法确认磁盘加密状态。请检查恢复密钥。";
    BitLocker: "Your drive is encrypted with BitLocker, and Windows may ask for the key. Write it down first: aka.ms/myrecoverykey", "Deine Festplatte ist mit BitLocker verschlüsselt, und Windows kann nach dem Schlüssel fragen. Schreib ihn dir vorher auf: aka.ms/myrecoverykey", "硬盘已用 BitLocker 加密，Windows 可能会要求输入密钥。请先记下它：aka.ms/myrecoverykey";
    ModernStandby: "If the card is slow after sleep, restart the PC.", "Ist die Karte nach dem Standby langsam, starte den PC neu.", "如果睡眠后显卡变慢，请重启电脑。";
    VanguardNote: "Vanguard tested with Secure Boot on. Append AdaUnlock_SecureBoot.cer to db.", "Vanguard mit aktivem Secure Boot getestet. AdaUnlock_SecureBoot.cer per Append zu db hinzufügen.", "已在开启 Secure Boot 时测试 Vanguard。请用 Append 将 AdaUnlock_SecureBoot.cer 追加到 db。";
    FastBootNote: "If the unlock does not work, turn off Fast Boot in the BIOS.", "Klappt die Entsperrung nicht, schalte Fast Boot im BIOS aus.", "如果解锁没有成功，请在 BIOS 中关闭 Fast Boot。";
    BoardB760mTip: "ASRock B760M: turn off Fast Boot and Ultra Fast Boot in the BIOS first.", "ASRock B760M: Schalte vorher Fast Boot und Ultra Fast Boot im BIOS aus.", "ASRock B760M：请先在 BIOS 中关闭 Fast Boot 和 Ultra Fast Boot。";
    LaptopChargerTip: "Laptop: plug in the charger. After the setup I show you how the card stays unlocked.", "Laptop: Steck das Netzteil an. Nach dem Einrichten zeige ich dir, wie die Karte entsperrt bleibt.", "笔记本：请接通电源。设置完成后，我会告诉你如何让显卡保持解锁。";
    LaptopMuxTip: "Laptop: if the unlock does not work, switch the graphics mode in the BIOS (Hybrid / Discrete).", "Laptop: Klappt die Entsperrung nicht, wechsle im BIOS den Grafikmodus (Hybrid / Discrete).", "笔记本：如果解锁没有成功，请在 BIOS 中切换显卡模式（Hybrid / Discrete）。";

    // Why the card is not unlocked
    WhySkipped: "The last start was interrupted, so the unlock was skipped once to be safe. Restart the PC.", "Der letzte Start wurde unterbrochen, deshalb wurde die Entsperrung zur Sicherheit einmal übersprungen. Starte den PC neu.", "上次启动被中断，为了安全，这次跳过了解锁。请重启电脑。";
    WhyThree: "It switched itself off after 3 interrupted starts, to be safe. Your card runs normally.", "Sie hat sich nach 3 abgebrochenen Starts zur Sicherheit ausgeschaltet. Deine Karte läuft normal.", "连续 3 次启动中断后，解锁为了安全自动关闭。你的显卡运行正常。";
    WhySlept: "Your PC was in sleep mode since the unlock.", "Dein PC war seit der Entsperrung im Standby.", "解锁之后电脑进入过睡眠。";
    WhatDoesItMean: "What does that mean?", "Was heißt das?", "这是什么意思？";
    MeasureWhy: "Shows it in a few seconds.", "Zeigt es dir in ein paar Sekunden.", "几秒钟就能知道。";
    RestartWhy: "Unlocks it again. Save your work first.", "Entsperrt sie neu. Speichere vorher alles.", "会重新解锁。请先保存你的工作。";
    WasAsleep: "Is your card still unlocked?", "Ist deine Karte noch entsperrt?", "你的显卡还是解锁状态吗？";
    WhyRestart: "Restart the PC. If that does not help, report the problem to me.", "Starte den PC neu. Hilft das nicht, melde mir das Problem.", "请重启电脑。如果仍然不行，请向我反馈问题。";
    RestartNow: "Restart now", "Jetzt neu starten", "立即重启";
    SaveFirst: "Save your work first.", "Speichere vorher deine Arbeit.", "请先保存你的工作。";
    DidNotWork: "The unlock did not work", "Die Entsperrung hat nicht geklappt", "解锁没有成功";
    RunsNormally: "Your card runs normally, just without the extra AI speed.", "Deine Karte läuft normal, nur ohne das zusätzliche KI-Tempo.", "你的显卡运行正常，只是没有额外的 AI 速度。";
    ColdBootTip: "If a restart does not help, hold Shift while clicking Shut down, then power the PC back on.", "Hilft ein Neustart nicht, halte beim Klick auf Herunterfahren die Umschalttaste (Shift) gedrückt und schalte den PC frisch ein.", "如果重启无效，请按住 Shift 键点击“关机”，再重新开机。";
    FileDamaged: "A file is damaged", "Eine Datei ist beschädigt", "有一个文件已损坏";
    FileDamagedWhy: "The unlock checks its files at every start. One of them is damaged on the drive, so it stopped to be safe. Your card runs normally.", "Die Entsperrung prüft ihre Dateien bei jedem Start. Eine davon ist auf dem Laufwerk beschädigt, deshalb hat sie zur Sicherheit angehalten. Deine Karte läuft normal.", "解锁每次启动都会检查自己的文件。驱动器上有一个文件已损坏，为了安全，解锁已停止。你的显卡运行正常。";
    CopyAgain: "Copy the files again", "Dateien neu kopieren", "重新复制文件";
    CopyAgainWhy: "Replaces the damaged file. Then restart once.", "Ersetzt die beschädigte Datei. Danach einmal neu starten.", "替换损坏的文件，然后重启一次。";
    CopyAgainStick: "Replaces the damaged file on the USB stick.", "Ersetzt die beschädigte Datei auf dem USB-Stick.", "替换 U 盘上损坏的文件。";
    NoDisplayTip: "No monitor was detected during boot. Plug a monitor directly into this card, turn it on, then restart — or use a dummy plug if this PC runs without a monitor.", "Beim Start wurde kein Monitor erkannt. Schließe einen Monitor direkt an diese Karte an, schalte ihn ein und starte neu — oder nutze ohne Monitor einen Dummy-Plug.", "启动时未检测到显示器。请将显示器直接接到这张显卡上并开机后重启；如果主机不接显示器，请使用显卡欺骗器。";
    FastBootRaceTip: "The GPU was not ready yet at startup (Fast Boot / Ultra Fast Boot, e.g. ASRock B760M). Turn both off in the BIOS, then restart.", "Die GPU war beim Start noch nicht fertig (Fast Boot / Ultra Fast Boot, z. B. ASRock B760M). Schalte beides im BIOS aus und starte neu.", "启动时显卡尚未初始化完成（Fast Boot / Ultra Fast Boot，例如 ASRock B760M）。请在 BIOS 中关闭这两项，然后重启。";
    FastBootOff: "Turn off Fast Boot", "Fast Boot ausschalten", "关闭 Fast Boot";
    FastBootOffWhy: "Shows the steps, then opens the BIOS.", "Zeigt die Schritte, öffnet dann das BIOS.", "先显示步骤，然后打开 BIOS。";
    WhatIs: "Error {0}: What does that mean?", "Fehler {0}: Was heißt das?", "错误 {0}：这是什么意思？";
    BackAndReport: "Back to {0} and report", "Zurück zur {0} und melden", "换回 {0} 并反馈";
    WorkedOn: "{0} last worked here on {1}.", "Die {0} lief hier zuletzt am {1}", "{0} 上次在这里成功是 {1}。";
    Report: "Report the problem", "Problem melden", "反馈问题";
    StayAndReport: "Stay on {0} and let me know.", "Bei der {0} bleiben und mir Bescheid geben.", "继续使用 {0}，并告诉我。";
    ReportWhy: "The report is already filled in.", "Der Bericht ist schon fertig ausgefüllt.", "报告已经填好了。";
    TryAgain: "Try again", "Noch einmal versuchen", "再试一次";
    TryAgainWhy: "Sometimes a second start is enough.", "Manchmal reicht ein zweiter Start.", "有时再启动一次就好了。";
    RetryWhy: "Check your internet connection first.", "Prüfe vorher deine Internetverbindung.", "请先检查网络连接。";
    LastStep: "To the last step", "Zum letzten Schritt", "前往最后一步";
    OpenGuide: "Open the guide", "Anleitung öffnen", "打开说明";
    BackTo: "Back to {0}", "Zurück zur {0}", "换回 {0}";
    BackOnly: "Back to {0} without a report", "Ohne Melden zurück zur {0}", "只换回 {0}，不反馈";
    TryOlder: "Try an older version", "Ältere Version probieren", "试试旧版本";

    // Speed
    Changes: "Since the last successful boot", "Seit dem letzten erfolgreichen Start", "自上次成功启动后";
    Measure: "Test the speed", "Tempo messen", "测速";
    Measuring: "Testing the speed...", "Ich messe das Tempo...", "正在测速...";
    MeasuringWhy: "Three runs per card. Close games and AI programs for a reliable result.", "Drei Durchläufe pro Karte. Schließe Spiele und KI-Programme für ein verlässliches Ergebnis.", "每张卡测试三次。请先关闭游戏和 AI 程序。";
    Before: "Before", "Vorher", "之前";
    Now: "Now", "Jetzt", "现在";
    Busy: "Another program is using the card, so the value is too low. Close it and test again.", "Ein anderes Programm nutzt gerade die Karte, deshalb ist der Wert zu niedrig. Schließe es und miss noch einmal.", "其他程序正在使用显卡，所以数值偏低。请关闭后重新测速。";
    Unsure: "The test gave no clear answer. Close other programs and test again.", "Der Test war nicht eindeutig. Schließe andere Programme und miss noch einmal.", "测速结果不明确。请关闭其他程序后重试。";
    StockSpeed: "The test shows the normal factory speed.", "Der Test zeigt das normale Werkstempo.", "测速显示为出厂速度。";
    LaptopResetTip: "It unlocked at startup, but Windows put the card back to stock. Plug in the charger first, and test again after the restart.", "Beim Start hat die Entsperrung geklappt, unter Windows fiel die Karte aber zurück. Steck zuerst das Netzteil an und miss nach dem Neustart noch einmal.", "启动时已解锁，但 Windows 又把显卡恢复到了原厂速度。请先接通电源，重启后再测速一次。";
    AwakeRestart: "Keep awake and restart", "Wach halten und neu starten", "保持唤醒并重启";
    AwakeFirstWhy: "Best for laptops, otherwise the unlock can get lost.", "Für Laptops empfohlen, sonst kann die Entsperrung verloren gehen.", "推荐笔记本使用，否则可能会失去解锁。";
    AwakeLaterWhy: "Saves battery. You can turn it on later.", "Spart Akku. Du kannst es später noch einschalten.", "更省电，之后也可以再开启。";
    SaveAndCharger: "Save your work first and keep the charger plugged in.", "Speichere vorher deine Arbeit und lass das Netzteil angesteckt.", "请先保存你的工作，并保持电源接通。";
    LaptopAwakeOn: "\"Keep the card awake\" is on. Restart once and test again. If that does not help, report the problem to me.", "„Karte wach halten“ ist an. Starte einmal neu und miss noch einmal. Hilft das nicht, melde mir das Problem.", "“保持显卡唤醒”已开启。请重启一次再测速。如果仍然不行，请向我反馈问题。";
    DefenderBlocked: "Windows Defender blocked a helper file (probably a false alarm). Open Windows Security -> Protection history, restore it, and try again.", "Windows Defender hat eine Hilfsdatei blockiert (wahrscheinlich ein Fehlalarm). Öffne Windows-Sicherheit -> Schutzverlauf, stelle sie wieder her und versuche es noch einmal.", "Windows Defender 拦截了一个辅助文件（很可能是误报）。请打开“Windows 安全中心 -> 保护历史记录”，将其恢复后再重试。";
    JustMeasured: "Just measured", "Gerade gemessen", "刚刚测得";
    Share: "Share the result", "Ergebnis teilen", "分享结果";

    // The switches
    SwUnlock: "Unlock at every start", "Bei jedem Start entsperren", "每次启动都解锁";
    SwUnlockWhy: "Off means pause", "Aus heißt Pause", "关闭即暂停";
    SwHibernate: "Show Hibernate in the Start menu", "Ruhezustand im Startmenü anzeigen", "在开始菜单中显示休眠";
    SwHibernateWhy: "Needs no power, card stays unlocked", "Braucht keinen Strom, Karte bleibt entsperrt", "不耗电，显卡保持解锁";
    SwAwake: "Keep the card awake", "Karte wach halten", "保持显卡唤醒";
    SwAwakeWhy: "Laptops can lose the unlock without it, costs battery", "Laptops können sonst die Entsperrung verlieren, kostet Akku", "否则笔记本可能失去解锁；会耗电";
    SwSleep: "Hide \"Sleep\" in the Start menu", "„Energie sparen“ im Startmenü ausblenden", "在开始菜单中隐藏“睡眠”";
    SwSleepWhy: "If the card is slow afterwards", "Falls die Karte danach langsam ist", "如果睡眠后显卡变慢";
    SwGsp: "Setting for RTX 20 cards (GSP)", "Einstellung für RTX-20-Karten (GSP)", "RTX 20 显卡设置（GSP）";
    SwGspWhy: "RTX 20 cards need it", "RTX-20-Karten brauchen sie", "RTX 20 显卡需要";
    On: "On", "An", "开";
    Off: "Off", "Aus", "关";
    NextStart: "Done. This counts from the next start.", "Fertig. Das gilt ab dem nächsten Start.", "完成。从下次启动起生效。";
    NextSignIn: "Done. You see it after you sign out and in again.", "Fertig. Du siehst es, wenn du dich ab- und wieder anmeldest.", "完成。注销并重新登录后即可看到。";

    // What else the program can do
    PrepareStick: "Prepare a USB stick", "USB-Stick vorbereiten", "制作 U 盘";
    PrepareStickWhy: "To try it out or for another PC.", "Zum Ausprobieren oder für einen anderen PC.", "用来试用，或给其他电脑使用。";
    Dashboard: "Open the Dashboard", "Dashboard öffnen", "打开仪表板";
    SaveLog: "Save log", "Log speichern", "保存日志";
    Remove: "Remove the unlock", "Entsperrung entfernen", "移除解锁";
    RemoveWhy: "Shows first what will happen.", "Zeigt dir vorher, was passiert.", "会先显示将要执行的操作。";
    Help: "Help", "Hilfe", "帮助";
    Back: "Back", "Zurück", "返回";
    Cancel: "Cancel", "Abbrechen", "取消";

    // The line at the bottom
    GetNew: "Get the new version {0}", "Neue Version {0} holen", "获取新版本 {0}";
    MoreFromMe: "More from me", "Mehr von mir", "我的其他项目";
    ProjectDisplay: "Adds what games are missing", "Rüstet nach, was Spielen fehlt", "补上游戏缺少的功能";
    StripHead: "Everything your game is missing", "Alles, was deinem Spiel fehlt", "你的游戏缺少的，这里都有";
    // One line next to the button. Crosshair and autorun belong to Pro, so the last part must stay.
    StripWhat: "Vibrance · autorun · crosshair · FPS limit · start free, Pro is optional", "Vibrance · Autorun · Fadenkreuz · FPS-Limit · kostenlos starten, Pro optional", "鲜艳度 · 自动奔跑 · 准星 · 帧率限制 · 免费开始，Pro 可选";
    StripButton: "Discover BrightRaider", "BrightRaider entdecken", "了解 BrightRaider";
    ProjectRyzen: "Tune AMD Ryzen", "AMD Ryzen einstellen", "AMD Ryzen 调校";
    ProjectAll: "All projects", "Alle Projekte", "全部项目";

    // Setup
    AskWindows: "Windows will ask for permission. Please click Yes.", "Windows fragt gleich nach einer Erlaubnis. Klicke bitte auf Ja.", "Windows 会请求权限，请点击“是”。";
    Working: "I am setting everything up...", "Ich richte alles ein...", "正在设置...";
    DoLoad: "Downloading {0} from GitHub...", "{0} wird von GitHub geladen...", "正在从 GitHub 下载 {0}...";
    WaitForDrive: "Windows is preparing the drive. This can take several minutes. Leave it connected.", "Windows bereitet das Laufwerk vor. Das kann einige Minuten dauern. Lass es angeschlossen.", "Windows 正在准备驱动器，可能需要几分钟，请勿断开连接。";
    ResumeCheck: "Files checked. Checking the destination before copying.", "Die Dateien sind geprüft. Jetzt prüfe ich das Ziel vor dem Kopieren.", "文件已检查，正在复制前检查目标。";
    DoCheck: "Checking the files...", "Ich prüfe die Dateien...", "正在检查文件...";
    DoPartition: "Making room for the small extra partition...", "Ich schaffe Platz für die kleine Extra-Partition...", "正在为小型额外分区腾出空间...";
    DoRemove: "Removing the older unlock...", "Ich entferne die ältere Entsperrung...", "正在移除旧版解锁...";
    DoCopy: "Copying the files. Please wait...", "Dateien werden kopiert. Bitte warten...", "正在复制文件，请稍候...";
    SetupDone: "Everything is prepared. Restart once now", "Alles vorbereitet. Starte jetzt einmal neu", "一切就绪，现在重启一次";
    Tile1: "The PC restarts", "PC startet neu", "电脑重启";
    Tile1Why: "You do not have to press anything.", "Du musst nichts drücken.", "不需要按任何键。";
    Tile2: "Black screen", "Schwarzer Bildschirm", "黑色画面";
    Tile2Why: "It counts down 10 seconds and unlocks your card.", "Er zählt 10 Sekunden herunter und entsperrt deine Karte.", "倒数 10 秒后解锁你的显卡。";
    Tile2Key: "Press I, type INSTALL and press Enter. The PC then restarts once more.", "Drücke I, tippe INSTALL und drücke Enter. Der PC startet dann noch einmal neu.", "按 I，输入 INSTALL，再按 Enter。之后电脑会再重启一次。";
    Tile3: "Windows starts", "Windows startet", "Windows 启动";
    Tile3Why: "Your card is unlocked.", "Deine Karte ist entsperrt.", "你的显卡已解锁。";
    NoBlackScreen: "No black screen? Open this program again, and it shows you how to go on.", "Kein schwarzer Bildschirm? Öffne dieses Programm noch einmal, es zeigt dir dann, wie es weitergeht.", "没有出现黑色画面？请再次打开本程序，它会告诉你接下来怎么做。";
    LockPaused: "BitLocker pauses briefly so Windows will not ask for the key.", "BitLocker macht kurz Pause, damit Windows nicht nach dem Schlüssel fragt.", "BitLocker 会短暂暂停，这样 Windows 不会要求输入密钥。";
    PausedOff: "Done. The unlock is on again", "Fertig. Die Entsperrung ist wieder an", "完成。解锁已重新开启";
    FromNextStart: "Your card is unlocked from the next start.", "Ab dem nächsten Start ist deine Karte entsperrt.", "从下次启动起，显卡会被解锁。";
    GspFailed: "The extra setting for RTX 20 cards did not work. Click \"Back\" and switch it on there.", "Die Zusatz-Einstellung für RTX-20-Karten hat nicht geklappt. Klicke auf „Zurück“ und schalte sie dort ein.", "RTX 20 显卡的额外设置没有成功。请点击“返回”，在那里开启它。";
    LetterStays: "The new small partition still shows up as a drive in Explorer. That does no harm.", "Die neue kleine Partition ist im Explorer noch als Laufwerk zu sehen. Das stört nicht.", "新的小分区仍会在资源管理器中显示为驱动器，这没有影响。";
    ChooseDrive: "Which drive can give up 512 MB?", "Welches Laufwerk kann 512 MB abgeben?", "从哪个驱动器划出 512 MB？";
    ChooseDriveWhy: "Your files stay where they are. The best one is at the top.", "Deine Dateien bleiben, wo sie sind. Das beste steht oben.", "你的文件不受影响。最合适的排在最前面。";
    DriveItem: "{0}: {1}   {2} GB of {3} GB free", "{0}: {1}   {2} GB von {3} GB frei", "{0}: {1}   可用 {2} GB，共 {3} GB";
    DrivesChanged: "The drives of this PC have changed. Please check again and click once more.", "Die Laufwerke dieses PCs haben sich geändert. Sieh bitte noch einmal nach und klicke dann erneut.", "这台电脑的驱动器发生了变化。请重新确认后再点击。";
    NoShrink: "Drive {0} cannot give up 512 MB.", "Laufwerk {0} kann keine 512 MB abgeben.", "驱动器 {0} 无法让出 512 MB。";
    DriveUntouched: "Nothing was changed on it.", "Daran wurde nichts geändert.", "该驱动器没有任何更改。";
    OtherDriveWhy: "Choose which one gives up the 512 MB.", "Wähle, welches die 512 MB abgibt.", "选择由哪个驱动器让出 512 MB。";
    BitLockerPartition: "Windows encrypted the small extra partition with BitLocker, so the BIOS cannot read it. Remove the unlock here, switch Secure Boot off in the BIOS and then unlock your card again.", "Windows hat die kleine Extra-Partition mit BitLocker verschlüsselt, deshalb kann das BIOS sie nicht lesen. Entferne hier die Entsperrung, schalte im BIOS Secure Boot aus und entsperre deine Karte dann neu.", "Windows 用 BitLocker 加密了小型额外分区，所以 BIOS 无法读取它。请先在这里移除解锁，在 BIOS 中关闭安全启动（Secure Boot），然后重新解锁显卡。";
    TwoPartitions: "This PC has more than one small extra partition, and I delete none of them. Right-click the Start button of Windows and open Disk Management. Delete only the partitions named GPU_UNLOCK or UNLOCK_ESP there. Then unlock your card here again.", "Auf diesem PC gibt es mehr als eine kleine Extra-Partition, und ich lösche davon keine. Klicke mit rechts auf das Start-Symbol von Windows und öffne die Datenträgerverwaltung. Lösche dort nur die Partitionen mit dem Namen GPU_UNLOCK oder UNLOCK_ESP. Entsperre deine Karte dann hier neu.", "这台电脑上有不止一个小型额外分区，我不会删除其中任何一个。请右键点击 Windows 的“开始”按钮，打开“磁盘管理”，只删除其中名为 GPU_UNLOCK 或 UNLOCK_ESP 的分区，然后在这里重新解锁显卡。";

    // Files of this version
    NeedFiles: "I need the files of {0} for that", "Dafür brauche ich die Dateien von {0}", "这需要 {0} 的文件";
    NeedFilesWhy: "Keep the matching ZIP and .zip.sha256 next to the app for offline setup. Otherwise the app uses GitHub.", "Offline kannst du ZIP und .zip.sha256 neben die App legen. Sonst lädt die App die Dateien von GitHub.", "离线安装时请将对应的 ZIP 和 .zip.sha256 放在应用旁边，否则将从 GitHub 下载。";
    Repair: "Check files again", "Dateien erneut prüfen", "重新检查文件";
    TkMissing: "Python could not load Tkinter. Check the Python installation.", "Python konnte Tkinter nicht laden. Prüfe die Python-Installation.", "Python 无法加载 Tkinter，请检查安装。";
    ReviewUndo: "Review remaining steps", "Offene Schritte prüfen", "检查剩余步骤";
    Download: "Download", "Herunterladen", "下载";
    NoDownload: "The files could not be downloaded from GitHub. Nothing was changed.", "Die Dateien ließen sich nicht von GitHub laden. Es wurde nichts geändert.", "无法从 GitHub 下载文件。没有任何改变。";
    NotDone: "I could not finish this.", "Ich konnte das nicht zu Ende bringen.", "我没能完成这一步。";
    LoadFailed: "Or download the ZIP file yourself, extract it and start this program from there.", "Oder lade die ZIP-Datei selbst herunter, entpacke sie und starte dieses Programm daraus.", "或者自己下载 ZIP 文件，解压后从那里启动本程序。";
    OpenDownload: "Open the download page", "Download-Seite öffnen", "打开下载页面";
    NoGitHub: "GitHub cannot be reached ({0}).", "GitHub ist nicht erreichbar ({0}).", "无法连接 GitHub（{0}）。";
    NotOnGitHub: "This version is not on GitHub.", "Diese Version gibt es auf GitHub nicht.", "GitHub 上没有这个版本。";
    StickGone: "The USB stick has changed or was removed. Please choose it again.", "Der USB-Stick ist ein anderer oder nicht mehr da. Wähle ihn bitte noch einmal aus.", "U 盘已更换或被拔出，请重新选择。";

    // USB stick
    PlugIn: "Plug in a USB stick", "Stecke einen USB-Stick ein", "请插入 U 盘";
    PlugInWhy: "I notice it by myself.", "Ich merke es von selbst.", "我会自动识别。";
    WhichStick: "Which stick shall I use?", "Welchen Stick soll ich nehmen?", "要使用哪个 U 盘？";
    StickName: "{0} {1} ({2} GB)", "{0} {1} ({2} GB)", "{0} {1}（{2} GB）";
    StickNew: "Prepare this stick?", "Diesen Stick vorbereiten?", "制作这个 U 盘吗？";
    StickUpdate: "Update this stick?", "Diesen Stick aktualisieren?", "更新这个 U 盘吗？";
    StickKeeps: "Your files stay. If I have to delete something, I ask first.", "Deine Dateien bleiben. Muss ich etwas löschen, frage ich vorher.", "你的文件会保留。如果需要删除内容，我会先询问。";
    StickNewest: "The newest version goes on the stick, {0}.", "Auf den Stick kommt die neueste Version, {0}.", "U 盘上会放入最新版本 {0}。";
    StickVersion: "Version {0} goes on the stick.", "Auf den Stick kommt die Version {0}.", "U 盘上会放入版本 {0}。";
    TakeNewest: "Use the newest version", "Neueste Version nehmen", "使用最新版本";
    StickStays: "Your files on it stay.", "Deine Dateien darauf bleiben.", "里面的文件会保留。";
    Copy: "Prepare the stick", "Stick vorbereiten", "制作 U 盘";
    CopyNew: "Update the stick", "Stick aktualisieren", "更新 U 盘";
    StickFormat: "Everything on this stick will be deleted", "Alles auf diesem Stick wird gelöscht", "这个 U 盘上的所有内容都会被删除";
    StickFormatWhy: "The PC can only start from a stick with FAT32, so I must format it first.", "Der PC kann nur von einem Stick mit FAT32 starten, deshalb muss ich ihn zuerst formatieren.", "电脑只能从 FAT32 格式的 U 盘启动，因此需要先格式化。";
    StickSplitWhy: "The stick is larger than 32 GB, so I split it: 1 GB for the start and about {0} GB for your files.", "Der Stick ist größer als 32 GB, deshalb teile ich ihn auf: 1 GB zum Starten und etwa {0} GB für deine Dateien.", "U 盘大于 32 GB，因此我会把它分成两部分：1 GB 用于启动，约 {0} GB 存放你的文件。";
    StickLooksBig: "This looks like an external hard drive. Please check that there is nothing important on it.", "Das sieht wie eine externe Festplatte aus. Prüfe bitte, dass nichts Wichtiges darauf ist.", "这看起来像外接硬盘。请确认里面没有重要数据。";
    StickErase: "Delete everything on {0}", "Alles auf {0} löschen", "删除 {0} 上的所有内容";
    StickMany: "This stick has more than one partition with data ({0}). To be safe, I leave it as it is.", "Dieser Stick hat mehr als eine Partition mit Daten ({0}). Zur Sicherheit lasse ich ihn, wie er ist.", "这个 U 盘有多个数据分区（{0}）。为了安全，我不会更改它。";
    StickConflict: "A file on this USB stick belongs to another installation or has been edited. Use an empty stick or back up your files first.", "Auf dem Stick liegt eine fremde oder geänderte Datei. Nimm einen leeren Stick oder sichere zuerst deine Dateien.", "U 盘上已有其他安装的文件或文件已修改。请使用空白 U 盘或先备份文件。";
    StickSame: "This program runs from this stick. Copy it to your PC and start it there.", "Dieses Programm läuft von diesem Stick. Kopiere es auf deinen PC und starte es dort.", "本程序正在从这个 U 盘运行。请把它复制到电脑上再运行。";
    StickJoin: "Make it one full-size drive again", "Wieder ein ganzes Laufwerk daraus machen", "恢复为一个完整的驱动器";
    StickJoinWhy: "Afterwards it is a normal stick again, without the unlock.", "Danach ist es wieder ein normaler Stick, ohne die Entsperrung.", "之后它会恢复为普通 U 盘，不再包含解锁。";
    StickJoined: "The stick is one full-size drive again", "Der Stick ist wieder ein ganzes Laufwerk", "U 盘已恢复为一个完整的驱动器";
    DoFormat: "Formatting the stick...", "Der Stick wird formatiert...", "正在格式化 U 盘...";
    DoStick: "Copying the files. Leave the stick plugged in...", "Dateien werden kopiert. Lass den Stick stecken...", "正在复制文件，不要拔出 U 盘...";
    StickDone: "Your USB stick is ready", "Dein USB-Stick ist bereit", "U 盘已准备好";
    StickDone1: "Restart and start from the stick. If it is not offered, tap **{0}** at the start.", "Starte neu, und zwar vom Stick. Wird er nicht angeboten, drücke beim Start mehrmals **{0}**.", "重启电脑并从 U 盘启动。如果没有列出，请在启动时反复按 **{0}**。";
    StickDone2: "Press **U** in the menu. Windows then starts with your card unlocked.", "Drücke im Menü **U**. Danach startet Windows, und deine Karte ist entsperrt.", "在菜单中按 **U**。之后 Windows 会启动，显卡已解锁。";
    StickDone3: "Click **Restart now**. In the blue menu, choose **Use a device** and then your USB stick.", "Klicke auf **Jetzt neu starten**. Wähle im blauen Menü **Ein Gerät verwenden** und dann deinen USB-Stick.", "点击**立即重启**。在蓝色菜单中选择**使用设备**，然后选择你的 U 盘。";
    StickNoMenu: "No blue menu? Tap {0} at the start and choose the stick.", "Kein blaues Menü? Drücke beim Start mehrmals {0} und wähle den Stick.", "没有蓝色菜单？请在启动时反复按 {0} 并选择 U 盘。";
    StickGsp: "Your RTX 20 card needs one more setting: click \"Back\" and switch it on before you restart.", "Deine RTX-20-Karte braucht noch eine Einstellung: Klicke auf „Zurück“ und schalte sie ein, bevor du neu startest.", "你的 RTX 20 显卡还需要一项设置：请点击“返回”，在重启前开启它。";
    StickNeedsBios: "Secure Boot is on in this PC, so there is one step in the BIOS first.", "In diesem PC ist Secure Boot an, deshalb kommt zuerst ein Schritt im BIOS.", "这台电脑开启了安全启动，所以需要先在 BIOS 中操作一步。";

    // An older version
    DoOlder: "Going back to the older version...", "Ich wechsle zur älteren Version...", "正在换回旧版本...";
    OlderTitle: "Which older version?", "Welche ältere Version?", "要使用哪个旧版本？";
    OlderWhy: "You can go back to {0} at any time.", "Zurück zur {0} geht es jederzeit.", "你可以随时换回 {0}。";
    VersionName: "Version {0}", "Version {0}", "版本 {0}";
    IsIncluded: "Already included, works without internet", "Ist schon dabei, geht ohne Internet", "已包含在内，无需联网";
    OnThisPc: "On this PC", "Auf diesem PC", "装到这台电脑";
    OnStick: "On a USB stick", "Auf USB-Stick", "装到 U 盘";
    OlderNote: "Versions before 2.6 are only for the stick. They do not switch themselves off after three interrupted starts.", "Ältere als 2.6 gibt es nur für den Stick. Ihnen fehlt der Schutz, der nach drei abgebrochenen Starts abschaltet.", "2.6 之前的版本只能用于 U 盘。它们没有连续三次启动中断后自动关闭的保护。";
    OlderDone: "Then {0} runs again.", "Danach läuft wieder die {0}.", "之后会重新使用 {0}。";

    // Into the BIOS
    ToBios: "Go to the BIOS", "Weiter ins BIOS", "进入 BIOS";
    BiosOpens: "The PC opens the BIOS by itself.", "Der PC öffnet das BIOS von selbst.", "电脑会自动打开 BIOS。";
    BiosOpensBoard: "The PC opens the BIOS by itself. For your {0} board:", "Der PC öffnet das BIOS von selbst. Für dein {0}-Board:", "电脑会自动打开 BIOS。你的 {0} 主板请这样操作：";
    BiosWay: "Press {0} and click your way there:", "Drücke {0} und klicke dich dorthin:", "按 {0}，然后依次点击：";
    BiosFind: "Look for this setting there:", "Suche dort diese Einstellung:", "在里面找到这个设置：";
    SaveBios: "Press F10 and confirm.", "Drücke F10 und bestätige.", "按 F10 并确认。";
    RestByItself: "The rest happens by itself.", "Der Rest geht von selbst.", "其余步骤会自动完成。";
    OnPhone: "Read on your phone", "Aufs Handy holen", "用手机查看";
    KeepSecureBoot: "I need Secure Boot, for example for a game", "Ich brauche Secure Boot, zum Beispiel für ein Spiel", "我需要保留安全启动，例如玩某个游戏";
    KeyTitle: "Keep Secure Boot and add my key", "Secure Boot anlassen, meinen Schlüssel hinzufügen", "保留安全启动并添加我的密钥";
    KeyMode: "Set the mode of Secure Boot to **Custom**.", "Stelle den Modus von Secure Boot auf **Custom**.", "将安全启动的模式设为 **Custom**。";
    KeyMenu: "Go there:", "Gehe dorthin:", "依次进入：";
    KeyFile: "Choose **Append**, never \"Delete\" or \"Clear\". Then pick the file **AdaUnlock_SecureBoot.cer**. It is already on this PC.", "Wähle **Append**, nie „Delete“ oder „Clear“. Nimm dann die Datei **AdaUnlock_SecureBoot.cer**. Sie liegt schon auf diesem PC.", "选择 **Append**，不要选“Delete”或“Clear”。然后选择文件 **AdaUnlock_SecureBoot.cer**，它已经在这台电脑上。";
    KeyFileStick: "Choose **Append**, never \"Delete\" or \"Clear\". Then pick the file **AdaUnlock_SecureBoot.cer** on the stick.", "Wähle **Append**, nie „Delete“ oder „Clear“. Nimm dann die Datei **AdaUnlock_SecureBoot.cer** auf dem Stick.", "选择 **Append**，不要选“Delete”或“Clear”。然后选择 U 盘上的文件 **AdaUnlock_SecureBoot.cer**。";
    KeyStickEnd: "Press F10 and confirm. Then start from the stick and press **U**.", "Drücke F10 und bestätige. Starte dann vom Stick und drücke **U**.", "按 F10 并确认。然后从 U 盘启动并按 **U**。";
    BiosFailed: "This PC cannot open the BIOS by itself. Restart it and tap Del or F2.", "Dieser PC kann das BIOS nicht von selbst öffnen. Starte ihn neu und drücke mehrmals Entf oder F2.", "这台电脑无法自动打开 BIOS。请重启并连续按 Del 或 F2。";
    RestartFailed: "Windows did not start the restart. Please restart the PC yourself.", "Windows hat den Neustart nicht ausgeführt. Starte den PC bitte selbst neu.", "Windows 没有执行重启，请自己重启电脑。";

    // Log
    DoLog: "Looking for the newest log...", "Ich suche das neueste Log...", "正在查找最新日志...";
    LogDone: "The log is saved", "Das Log ist gespeichert", "日志已保存";
    LogFound: "Newest log: {1} ({0} in total)", "Neuestes Log: {1} (insgesamt {0})", "最新日志：{1}（共 {0} 份）";
    LogEmpty: "No RUN*.TXT log was found inside.", "Kein RUN*.TXT-Log enthalten.", "未在其中找到 RUN*.TXT 日志。";
    LogNext: "\"Report the problem\" writes a finished report with the log for you.", "„Problem melden“ schreibt dir einen fertigen Bericht, in dem das Log schon drin ist.", "点击“反馈问题”，会自动生成包含日志的完整报告。";
    LogNone: "No log found. The unlock has not run on this PC yet, or its log is on a USB stick that is not plugged in.", "Kein Log gefunden. Die Entsperrung ist auf diesem PC noch nicht gelaufen, oder das Log liegt auf einem USB-Stick, der nicht steckt.", "未找到日志。解锁还没有在这台电脑上运行过，或者日志在未插入的 U 盘上。";
    ShowFile: "Show the file", "Datei zeigen", "显示文件";

    // A report for GitHub
    DoReport: "Writing the report...", "Ich schreibe den Bericht...", "正在生成报告...";
    ReportDone: "Report copied — press Ctrl+V on GitHub", "Bericht kopiert — auf GitHub Strg+V drücken", "报告已复制 — 请到 GitHub 按 Ctrl+V";
    AlmostDone: "Almost done: just send it", "Fast fertig: nur noch absenden", "快完成了：只差提交";
    NotCopied: "The text is not copied yet", "Der Text ist noch nicht kopiert", "文本还没有复制";
    ResultDone: "Result copied — press Ctrl+V on GitHub", "Ergebnis kopiert — auf GitHub Strg+V drücken", "结果已复制 — 请到 GitHub 按 Ctrl+V";
    ReportVersion: "Report a problem with {0}", "Problem mit {0} melden", "报告 {0} 的问题";
    ReportOpen: "The page on GitHub is already open — ONLY the title is filled in so far.", "Die Seite auf GitHub ist schon offen — dort steht bisher NUR der Titel.", "GitHub 页面已经打开——目前只填好了标题。";
    ReportFilled: "The page is open. Your card, mainboard and the error are already filled in.", "Die Seite ist offen. Karte, Mainboard und Fehler sind schon eingetragen.", "页面已经打开。显卡、主板和错误信息都已填好。";
    RequestFilled: "The page is open. Your card and mainboard are already filled in.", "Die Seite ist offen. Karte und Mainboard sind schon eingetragen.", "页面已经打开。显卡和主板信息都已填好。";
    ReportLog: "Click below the text there and press **Ctrl+V**. That adds the log.", "Klicke dort unter den Text und drücke **Strg+V**. Das fügt das Log ein.", "点击那段文字的下方，按 **Ctrl+V**，即可加入日志。";
    ReportSafe: "Never run commands that strangers send you there. I only answer as BrightRaider.", "Führe keine Befehle aus, die Fremde dir dort schicken. Ich antworte nur als BrightRaider.", "不要运行陌生人在那里发给你的命令。我只用 BrightRaider 这个账号回复。";
    ReportPaste: "Click into the large empty field and press **Ctrl+V** to paste your details.", "Klicke in das große leere Feld und drücke **Strg+V**, um alles einzufügen.", "点击大号空白输入框，按 **Ctrl+V** 粘贴内容。";
    ReportSend: "Click **{0}** at the bottom.", "Klicke unten auf **{0}**.", "点击下方的 **{0}**。";
    ReportRestart: "Restart. Then {0} runs again.", "Starte neu. Danach läuft wieder die {0}.", "重启电脑。之后会重新使用 {0}。";
    ReportAccount: "You need a free GitHub account.", "Du brauchst ein kostenloses GitHub-Konto.", "你需要一个免费的 GitHub 账号。";
    ReportClosed: "Your browser did not open", "Dein Browser ist nicht aufgegangen", "浏览器没有打开";
    ReportCopied: "The whole text is copied.", "Der ganze Text ist kopiert.", "全部内容都已复制。";
    ReportByHand: "Open **{0}** in your browser and type a short title at the top.", "Öffne in deinem Browser **{0}** und schreib oben einen kurzen Titel.", "在浏览器中打开 **{0}**，并在上方填写一个简短的标题。";
    NotOpened: "Windows did not open that. Close this program, open it again and click once more.", "Windows hat das nicht geöffnet. Schließe dieses Programm, öffne es neu und klicke dann noch einmal.", "Windows 没有打开它。请关闭本程序，重新打开后再点击一次。";
    ReportAgain: "Open the page again", "Seite noch einmal öffnen", "重新打开页面";
    CopyFailed: "Another program is using the clipboard. Click \"Open the page again\".", "Ein anderes Programm nutzt gerade die Zwischenablage. Klicke auf „Seite noch einmal öffnen“.", "其他程序正在使用剪贴板。请点击“重新打开页面”。";

    // Dashboard
    PythonMissing: "The Dashboard needs Python", "Das Dashboard braucht Python", "仪表板需要 Python";
    PythonMissing1: "It was not found on this PC. In the installer, tick \"Add python.exe to PATH\".", "Es wurde auf diesem PC nicht gefunden. Setze im Installer den Haken bei „Add python.exe to PATH“.", "这台电脑上没有找到。安装时请勾选“Add python.exe to PATH”。";
    PythonMissing2: "The unlock, the switches and the speed test work without it.", "Die Entsperrung, die Schalter und der Tempo-Test gehen auch ohne.", "解锁、开关和测速都不需要它。";
    PythonGet: "Get Python", "Python holen", "获取 Python";

    // Remove
    UndoTitle: "Remove the unlock from this PC?", "Entsperrung von diesem PC entfernen?", "从这台电脑移除解锁？";
    UndoUnlock: "• Your card is no longer unlocked at the start.", "• Deine Karte wird beim Start nicht mehr entsperrt.", "• 启动时不再解锁显卡。";
    UndoWindows: "• Saved settings are restored unless you changed them later.", "• Gesicherte Einstellungen werden wiederhergestellt. Spätere Änderungen bleiben erhalten.", "• 仅恢复已备份且之后未更改的设置。";
    UndoPart: "• The small extra partition ({0} MB) with its logs is deleted.", "• Die kleine Extra-Partition ({0} MB) mit ihren Logs wird gelöscht.", "• 删除小型额外分区（{0} MB）及其中的日志。";
    UndoGrow: "• Drive {0}: gets its space back.", "• Laufwerk {0}: bekommt seinen Platz zurück.", "• 把空间还给驱动器 {0}:。";
    UndoFree: "• Its space stays free. You can use it in Windows Disk Management.", "• Ihr Platz bleibt frei. Du kannst ihn in der Windows-Datenträgerverwaltung nutzen.", "• 这部分空间会保持空闲，你可以在 Windows 磁盘管理中使用它。";
    UndoMany: "There is more than one extra partition, so I delete none of them. You can do that in Windows Disk Management.", "Es gibt mehr als eine Extra-Partition, deshalb lösche ich keine. Das geht in der Windows-Datenträgerverwaltung.", "额外分区不止一个，因此我一个也不删除。你可以在 Windows 磁盘管理中处理。";
    UndoStrange: "The extra partition looks different than expected, so I do not delete it.", "Die Extra-Partition sieht anders aus als erwartet, deshalb lösche ich sie nicht.", "额外分区与预期不符，因此我不会删除它。";
    UndoForeign: "There are other files on the extra partition, so I do not delete it.", "Auf der Extra-Partition liegen noch andere Dateien, deshalb lösche ich sie nicht.", "额外分区上还有其他文件，因此我不会删除它。";
    UndoFiles: "Your own files stay. USB sticks stay as they are.", "Deine eigenen Dateien bleiben. USB-Sticks bleiben, wie sie sind.", "你自己的文件会保留，U 盘也保持不变。";
    DoUndo: "Removing the unlock...", "Ich entferne die Entsperrung...", "正在移除解锁...";
    UndoDone: "Done. The unlock is removed", "Fertig. Die Entsperrung ist entfernt", "完成。解锁已移除";
    UndoDoneWhy: "After the next restart your card is as it was before.", "Nach dem nächsten Neustart ist deine Karte wieder wie vorher.", "下次重启后，你的显卡会恢复原状。";
    UndoKey: "Did you add my key in the BIOS or change Secure Boot or Fast Boot there? Only you can change that back.", "Hast du im BIOS meinen Schlüssel hinzugefügt oder Secure Boot oder Fast Boot geändert? Das kannst nur du dort zurückstellen.", "你是否在 BIOS 中添加过我的密钥，或更改过安全启动或 Fast Boot？这些只能由你在 BIOS 中改回。";

    // Problems
    Failed: "That did not work", "Das hat nicht geklappt", "操作没有成功";
    Stopped: "Stopped. Nothing was changed.", "Abgebrochen. Es wurde nichts geändert.", "已取消，没有做任何更改。";
    LookAtDrive: "Open Windows Disk Management and check the drive before you try again.", "Öffne die Windows-Datenträgerverwaltung und sieh dir das Laufwerk an, bevor du es noch einmal versuchst.", "重试之前，请打开 Windows 磁盘管理检查该驱动器。";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_the_same_placeholders() {
        let marks = |s: &str| (0..4).filter(|i| s.contains(&format!("{{{i}}}"))).collect::<Vec<_>>();
        for &key in ALL {
            let en = text(key, Lang::En);
            for lang in Lang::ALL {
                let t = text(key, lang);
                assert!(!t.trim().is_empty(), "{key:?} {lang:?}");
                assert_eq!(marks(t), marks(en), "{key:?} {lang:?}");
                assert!(!t.contains("Setup.bat"), "{key:?} {lang:?}");
            }
        }
        assert_eq!(fill(T::VersionName, Lang::De, &["3.0.0"]), "Version 3.0.0");
        assert_eq!((Lang::from_code("de-AT"), Lang::from_code("zh-CN"), Lang::from_code("fr")), (Lang::De, Lang::Zh, Lang::En));
    }
}
