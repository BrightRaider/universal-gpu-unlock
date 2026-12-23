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
    Checking: "Checking your PC...", "Ich prüfe kurz deinen PC...", "正在检查你的电脑...";

    // The start card
    Ready: "Your card is not unlocked yet", "Deine Karte ist noch nicht entsperrt", "你的显卡还没有解锁";
    CardWorks: "It works with your card. You do not need a USB stick.", "Mit deiner Karte klappt es. Du brauchst keinen USB-Stick.", "你的显卡支持解锁，不需要 U 盘。";
    SetUp: "Unlock my card", "Karte entsperren", "解锁显卡";
    SetUpAlways: "Unlock at every start", "Bei jedem Start entsperren", "每次启动都解锁";
    NoteSetup: "Sets everything up. Then you restart once.", "Richtet alles ein. Danach startest du einmal neu.", "自动完成设置，之后只需重启一次。";
    NoteLoad: "Downloads {0} from GitHub ({1} MB), checks the files and sets everything up. Then you restart once.", "Lädt {0} von GitHub ({1} MB), prüft die Dateien und richtet alles ein. Danach startest du einmal neu.", "从 GitHub 下载 {0}（{1} MB），检查文件并完成设置。之后只需重启一次。";
    NoteLoadPlain: "Downloads the files from GitHub, checks them and sets everything up. Then you restart once.", "Lädt die Dateien von GitHub, prüft sie und richtet alles ein. Danach startest du einmal neu.", "从 GitHub 下载文件，检查后完成设置。之后只需重启一次。";
    DriveGives: "Drive {0}: gives up 512 MB for a small extra partition. Your files stay where they are.", "Laufwerk {0}: gibt 512 MB für eine kleine Extra-Partition ab. Deine Dateien bleiben, wo sie sind.", "驱动器 {0}: 会让出 512 MB，用于一个小型额外分区。你的文件不受影响。";
    OtherDrive: "Use another drive", "Anderes Laufwerk nehmen", "使用其他驱动器";
    Unlocked: "Your card is unlocked", "Deine Karte ist entsperrt", "你的显卡已解锁";
    NotUnlocked: "Your card is not unlocked", "Deine Karte ist nicht entsperrt", "你的显卡未解锁";
    ByStick: "The USB stick did that at this start. From now on it can happen by itself, without the stick.", "Das hat bei diesem Start der USB-Stick gemacht. Ab jetzt geht es auch von selbst, ohne Stick.", "这次启动由 U 盘完成解锁。以后也可以自动解锁，不需要 U 盘。";
    IsOlder: "An older version is set up on this PC", "Auf diesem PC ist eine ältere Version", "这台电脑上设置的是旧版本";
    ToThis: "One click changes it to {0}.", "Ein Klick wechselt auf {0}.", "点击一下即可换成 {0}。";
    Refresh: "Update", "Aktualisieren", "更新";
    IsOff: "The unlock is switched off", "Die Entsperrung ist ausgeschaltet", "解锁已关闭";
    IsOffWhy: "It is set up, but it does not run at the start.", "Sie ist eingerichtet, läuft beim Start aber nicht mit.", "已经设置好，但启动时不会运行。";
    IsPaused: "The unlock is paused", "Die Entsperrung macht Pause", "解锁已暂停";
    IsPausedWhy: "Your card starts as from the factory until you switch it on again.", "Deine Karte startet wie ab Werk, bis du sie wieder einschaltest.", "在重新开启之前，显卡会以出厂状态启动。";
    StillOn: "At this start your card is still unlocked.", "Bei diesem Start ist deine Karte noch entsperrt.", "这次启动时显卡仍处于解锁状态。";
    SwitchOn: "Switch on", "Einschalten", "开启";
    IsOld: "An older unlock must go first", "Eine ältere Entsperrung muss zuerst weg", "需要先移除旧版解锁";
    IsOldWhy: "I remove it and set up the new one.", "Ich entferne sie und richte die neue ein.", "我会移除它，然后设置新版本。";
    Replace: "Replace", "Austauschen", "替换";
    OneThing: "One thing is still missing", "Eine Sache fehlt noch", "还差一件事";
    KeyMissing: "Secure Boot is on and does not know my key. Switch it off in the BIOS, then start this program again.", "Secure Boot ist an und kennt meinen Schlüssel nicht. Schalte es im BIOS aus und starte dieses Programm dann noch einmal.", "安全启动（Secure Boot）已开启，但不认识我的密钥。请在 BIOS 中关闭它，然后重新运行本程序。";
    FastBoot: "Fast Boot is on in the BIOS and probably skipped the unlock. Switch it off there.", "Fast Boot ist im BIOS an und hat die Entsperrung vermutlich übersprungen. Schalte es dort aus.", "BIOS 中的 Fast Boot 已开启，可能跳过了解锁。请在 BIOS 中关闭它。";
    OldBios: "Windows runs in the old BIOS mode (CSM). The unlock needs UEFI. Do not simply switch CSM off, because Windows would not start then.", "Windows läuft im alten BIOS-Modus (CSM). Die Entsperrung braucht UEFI. Schalte CSM nicht einfach aus, denn dann startet Windows nicht mehr.", "Windows 正在旧的 BIOS 模式（CSM）下运行，而解锁需要 UEFI。请不要直接关闭 CSM，否则 Windows 将无法启动。";
    NoSpace: "No drive in this PC has room for the small extra partition. It needs 1 GB of free space. You can use a USB stick instead.", "Auf keinem Laufwerk ist Platz für die kleine Extra-Partition. Sie braucht 1 GB freien Platz. Du kannst stattdessen einen USB-Stick nehmen.", "没有驱动器能容纳这个小型额外分区，它需要 1 GB 可用空间。你可以改用 U 盘。";
    ShowMe: "Show me how", "Zeig mir, wie", "告诉我怎么做";
    TakeStick: "Use a USB stick", "USB-Stick nehmen", "使用 U 盘";
    NoCard: "No NVIDIA card found", "Keine NVIDIA-Karte gefunden", "未找到 NVIDIA 显卡";
    WrongCard: "This card is not supported", "Diese Karte wird nicht unterstützt", "不支持此显卡";
    OtherPc: "You can still prepare a USB stick for another PC.", "Du kannst trotzdem einen USB-Stick für einen anderen PC vorbereiten.", "你仍然可以为其他电脑制作 U 盘。";
    BitLocker: "Your drive is encrypted with BitLocker. Write down your recovery key first: aka.ms/myrecoverykey", "Deine Festplatte ist mit BitLocker verschlüsselt. Schreib dir vorher den Schlüssel auf: aka.ms/myrecoverykey", "硬盘已用 BitLocker 加密。请先记下恢复密钥：aka.ms/myrecoverykey";
    ModernStandby: "This PC uses Modern Standby. If the card is slow after sleep mode, restart the PC.", "Dieser PC nutzt Modern Standby. Ist die Karte nach dem Standby langsam, starte den PC neu.", "此电脑使用现代待机。如果睡眠后显卡变慢，请重启电脑。";
    FastBootNote: "Fast Boot seems to be on in the BIOS. If the unlock is skipped later, switch it off there.", "Fast Boot ist im BIOS anscheinend an. Wird die Entsperrung später übersprungen, schalte es dort aus.", "BIOS 中的 Fast Boot 似乎已开启。如果以后解锁被跳过，请在 BIOS 中关闭它。";

    // Why the card is not unlocked
    WhyMenu: "The unlock menu did not open at the restart. Restart, tap {0} and choose \"GPU Unlock Setup\".", "Das Unlock-Menü hat sich beim Neustart nicht geöffnet. Starte neu, drücke dabei mehrmals {0} und wähle „GPU Unlock Setup“.", "重启时没有打开解锁菜单。请重新启动，反复按 {0}，然后选择“GPU Unlock Setup”。";
    WhySkipped: "The last start was interrupted, so the unlock was skipped once to be safe. Restart the PC.", "Der letzte Start wurde unterbrochen, deshalb wurde die Entsperrung zur Sicherheit einmal übersprungen. Starte den PC neu.", "上次启动被中断，为了安全，这次跳过了解锁。请重启电脑。";
    WhyThree: "The unlock switched itself off after 3 interrupted starts, to be safe. Please save the log first, then switch it on again.", "Die Entsperrung hat sich nach 3 abgebrochenen Starts zur Sicherheit ausgeschaltet. Speichere bitte zuerst das Log und schalte sie dann wieder ein.", "连续 3 次启动中断后，解锁为了安全自动关闭。请先保存日志，再重新开启。";
    WhySlept: "Your PC was in sleep mode since the unlock. Test the speed to see if it is still on.", "Dein PC war seit der Entsperrung im Standby. Miss das Tempo, dann siehst du, ob sie noch da ist.", "解锁之后电脑进入过睡眠。请测速，看看解锁是否仍然有效。";
    WhyRestart: "Restart the PC. If that does not help, save the log and send it to me.", "Starte den PC neu. Hilft das nicht, speichere das Log und schick es mir.", "请重启电脑。如果仍然不行，请保存日志并发给我。";
    RestartNow: "Restart now", "Jetzt neu starten", "立即重启";
    SaveFirst: "Save your work first.", "Speichere vorher deine Arbeit.", "请先保存你的工作。";

    // Speed
    Measure: "Test the speed", "Tempo messen", "测速";
    Measuring: "Testing the speed...", "Ich messe das Tempo...", "正在测速...";
    MeasuringWhy: "This takes a few seconds. Please close games and AI programs first.", "Das dauert ein paar Sekunden. Schließe bitte vorher Spiele und KI-Programme.", "需要几秒钟。请先关闭游戏和 AI 程序。";
    Before: "Before", "Vorher", "之前";
    Now: "Now", "Jetzt", "现在";
    Busy: "Another program is using the card, so the value is too low. Close it and test again.", "Ein anderes Programm nutzt gerade die Karte, deshalb ist der Wert zu niedrig. Schließe es und miss noch einmal.", "其他程序正在使用显卡，所以数值偏低。请关闭后重新测速。";
    Unsure: "The test gave no clear answer. Close other programs and test again.", "Der Test war nicht eindeutig. Schließe andere Programme und miss noch einmal.", "测速结果不明确。请关闭其他程序后重试。";
    StockSpeed: "The test shows the normal factory speed.", "Der Test zeigt das normale Werkstempo.", "测速显示为出厂速度。";

    // The switches
    SwUnlock: "Unlock at every start", "Bei jedem Start entsperren", "每次启动都解锁";
    SwUnlockWhy: "Off means pause: the card starts as from the factory, everything stays set up.", "Aus heißt Pause: Die Karte startet wie ab Werk, eingerichtet bleibt alles.", "关闭即暂停：显卡以出厂状态启动，设置全部保留。";
    SwHibernate: "Hibernate button on the desktop", "Knopf für den Ruhezustand auf dem Desktop", "桌面休眠按钮";
    SwHibernateWhy: "Needs no power, and your card stays unlocked.", "Braucht keinen Strom, und deine Karte bleibt entsperrt.", "休眠不耗电，显卡也会保持解锁。";
    SwAwake: "Keep the card awake", "Karte wach halten", "保持显卡唤醒";
    SwAwakeWhy: "Only needed if your card gets slow again while idle. Costs battery life.", "Nur nötig, wenn deine Karte im Leerlauf wieder langsam wird. Kostet Akkulaufzeit.", "仅在显卡空闲后又变慢时需要。会缩短电池续航。";
    SwSleep: "Hide \"Sleep\" in the Start menu", "„Energie sparen“ im Startmenü ausblenden", "在开始菜单中隐藏“睡眠”";
    SwSleepWhy: "Only needed if your card is slow again after sleep.", "Nur nötig, wenn deine Karte nach dem Energiesparen wieder langsam ist.", "仅在睡眠后显卡又变慢时需要。";
    SwGsp: "Setting for RTX 20 cards (GSP)", "Einstellung für RTX-20-Karten (GSP)", "RTX 20 显卡设置（GSP）";
    SwGspWhy: "RTX 20 cards need it for the unlock.", "RTX-20-Karten brauchen sie für die Entsperrung.", "RTX 20 显卡解锁需要此设置。";
    On: "On", "An", "开";
    Off: "Off", "Aus", "关";
    NextStart: "Done. This counts from the next start.", "Fertig. Das gilt ab dem nächsten Start.", "完成。从下次启动起生效。";
    NextSignIn: "Done. You see it after you sign out and in again.", "Fertig. Du siehst es, wenn du dich ab- und wieder anmeldest.", "完成。注销并重新登录后即可看到。";

    // What else the program can do, each with a line that says what for
    PrepareStick: "Prepare a USB stick", "USB-Stick vorbereiten", "制作 U 盘";
    PrepareStickWhy: "To try it out, or for other PCs", "Zum Ausprobieren oder für andere PCs", "用来试用，或给其他电脑使用";
    Dashboard: "Open the Dashboard", "Dashboard öffnen", "打开仪表板";
    DashboardWhy: "Adjust clock speed and power", "Takt und Stromverbrauch einstellen", "调整频率和功耗";
    SaveLog: "Save log", "Log speichern", "保存日志";
    SaveLogWhy: "To send along if something does not work", "Zum Mitschicken, wenn etwas nicht klappt", "遇到问题时可以一起发给我";
    Remove: "Remove the unlock", "Entsperrung entfernen", "移除解锁";
    RemoveWhy: "Deletes everything this program has set up", "Löscht alles, was dieses Programm eingerichtet hat", "删除本程序设置的所有内容";
    Help: "Guide and help", "Anleitung und Hilfe", "教程与帮助";
    Back: "Back", "Zurück", "返回";
    Cancel: "Cancel", "Abbrechen", "取消";

    // Footer
    NothingYet: "Nothing is downloaded or changed until you click.", "Bis du klickst, wird nichts heruntergeladen und nichts geändert.", "在你点击之前，不会下载或更改任何内容。";
    IsCurrent: "Version {0} is the newest one", "Version {0} ist aktuell", "版本 {0} 已是最新";
    ThisVersion: "Version {0}", "Version {0}", "版本 {0}";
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
    DoCheck: "Checking the files...", "Ich prüfe die Dateien...", "正在检查文件...";
    DoPartition: "Making room for the small extra partition...", "Ich schaffe Platz für die kleine Extra-Partition...", "正在为小型额外分区腾出空间...";
    DoRemove: "Removing the older unlock...", "Ich entferne die ältere Entsperrung...", "正在移除旧版解锁...";
    DoCopy: "Copying the files. Please wait...", "Dateien werden kopiert. Bitte warten...", "正在复制文件，请稍候...";
    SetupDone: "Done. The rest happens at the restart", "Fertig. Der Rest passiert beim Neustart", "完成。其余步骤会在重启时进行";
    SetupDone1: "1. The PC restarts and shows the unlock menu for 10 seconds. You do not have to press anything.", "1. Der PC startet neu und zeigt 10 Sekunden lang das Unlock-Menü. Du musst nichts drücken.", "1. 电脑重启后会显示解锁菜单 10 秒，你不需要按任何键。";
    SetupDone2: "2. It sets itself up and restarts once more. Keep the PC switched on until Windows is up.", "2. Es richtet sich ein und startet noch einmal neu. Lass den PC an, bis Windows da ist.", "2. 它会自动完成设置并再重启一次。请保持开机直到进入 Windows。";
    SetupDone2Key: "2. Press I, type INSTALL and press Enter. The PC restarts by itself. Keep it switched on until Windows is up.", "2. Drücke I, tippe INSTALL und drücke Enter. Der PC startet von selbst neu. Lass ihn an, bis Windows da ist.", "2. 按 I，输入 INSTALL，然后按 Enter。电脑会自动重启。请保持开机直到进入 Windows。";
    SetupDone3: "3. In Windows, start this program again. It says if your card is unlocked.", "3. Starte in Windows dieses Programm noch einmal. Es sagt dir, ob deine Karte entsperrt ist.", "3. 进入 Windows 后再次运行本程序，它会告诉你显卡是否已解锁。";
    SetupNoMenu: "Does Windows start without the menu? Restart, tap {0} and choose \"GPU Unlock Setup\".", "Windows startet ohne das Menü? Starte neu, drücke mehrmals {0} und wähle „GPU Unlock Setup“.", "Windows 直接启动，没有出现菜单？请重启并连续按 {0}，选择“GPU Unlock Setup”。";
    PausedOff: "Done. The unlock is on again", "Fertig. Die Entsperrung ist wieder an", "完成。解锁已重新开启";
    FromNextStart: "Your card is unlocked from the next start.", "Ab dem nächsten Start ist deine Karte entsperrt.", "从下次启动起，显卡会被解锁。";
    GspFailed: "The extra setting for RTX 20 cards did not work. Please use the switch for it below.", "Die Zusatz-Einstellung für RTX-20-Karten hat nicht geklappt. Nimm dafür bitte den Schalter weiter unten.", "RTX 20 显卡的额外设置没有成功。请使用下方的开关。";
    ChooseDrive: "Which drive can give up 512 MB?", "Welches Laufwerk kann 512 MB abgeben?", "从哪个驱动器划出 512 MB？";
    ChooseDriveWhy: "Your files stay where they are. The best one is at the top.", "Deine Dateien bleiben, wo sie sind. Das beste steht oben.", "你的文件不受影响。最合适的排在最前面。";
    DriveItem: "{0}: {1}   {2} GB of {3} GB free", "{0}: {1}   {2} GB von {3} GB frei", "{0}: {1}   可用 {2} GB，共 {3} GB";
    DrivesChanged: "The drives of this PC have changed. Please check again and click once more.", "Die Laufwerke dieses PCs haben sich geändert. Sieh bitte noch einmal nach und klicke dann erneut.", "这台电脑的驱动器发生了变化。请重新确认后再点击。";
    NoShrink: "Drive {0} cannot give up 512 MB. Choose another drive or use a USB stick.", "Laufwerk {0} kann keine 512 MB abgeben. Nimm ein anderes Laufwerk oder einen USB-Stick.", "驱动器 {0} 无法让出 512 MB。请选择其他驱动器或使用 U 盘。";

    // Files of this version
    NeedFiles: "I need the files of {0} for that", "Dafür brauche ich die Dateien von {0}", "这需要 {0} 的文件";
    NeedFilesWhy: "I download them from GitHub and check them. The folder is placed next to this program.", "Ich lade sie von GitHub und prüfe sie. Der Ordner kommt neben dieses Programm.", "我会从 GitHub 下载并检查文件。文件夹会放在本程序旁边。";
    Download: "Download", "Herunterladen", "下载";
    LoadFailed: "Nothing was changed. You can also download the ZIP file yourself, extract it and start this program from there.", "Es wurde nichts geändert. Du kannst die ZIP-Datei auch selbst herunterladen, entpacken und dieses Programm daraus starten.", "没有任何改变。你也可以自己下载 ZIP 文件，解压后从中运行本程序。";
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
    StickKeeps: "Your files on it stay.", "Deine Dateien darauf bleiben.", "里面的文件会保留。";
    Copy: "Prepare the stick", "Stick vorbereiten", "制作 U 盘";
    CopyNew: "Update the stick", "Stick aktualisieren", "更新 U 盘";
    StickFormat: "Everything on this stick will be deleted", "Alles auf diesem Stick wird gelöscht", "这个 U 盘上的所有内容都会被删除";
    StickFormatWhy: "The PC can only start from a stick with FAT32, so I must format it first.", "Der PC kann nur von einem Stick mit FAT32 starten, deshalb muss ich ihn zuerst formatieren.", "电脑只能从 FAT32 格式的 U 盘启动，因此需要先格式化。";
    StickSplitWhy: "The stick is larger than 32 GB, so I split it: 1 GB for the start and about {0} GB for your files.", "Der Stick ist größer als 32 GB, deshalb teile ich ihn auf: 1 GB zum Starten und etwa {0} GB für deine Dateien.", "U 盘大于 32 GB，因此我会把它分成两部分：1 GB 用于启动，约 {0} GB 存放你的文件。";
    StickLooksBig: "This looks like an external hard drive. Please check that there is nothing important on it.", "Das sieht wie eine externe Festplatte aus. Prüfe bitte, dass nichts Wichtiges darauf ist.", "这看起来像外接硬盘。请确认里面没有重要数据。";
    StickErase: "Delete everything on {0}", "Alles auf {0} löschen", "删除 {0} 上的所有内容";
    StickMany: "This stick has more than one partition with data ({0}). To be safe, I leave it as it is.", "Dieser Stick hat mehr als eine Partition mit Daten ({0}). Zur Sicherheit lasse ich ihn, wie er ist.", "这个 U 盘有多个数据分区（{0}）。为了安全，我不会更改它。";
    StickSame: "This program runs from this stick. Copy it to your PC and start it there.", "Dieses Programm läuft von diesem Stick. Kopiere es auf deinen PC und starte es dort.", "本程序正在从这个 U 盘运行。请把它复制到电脑上再运行。";
    StickJoin: "Make it one full-size drive again", "Wieder ein ganzes Laufwerk daraus machen", "恢复为一个完整的驱动器";
    StickJoinWhy: "Afterwards it is a normal stick again, without the unlock.", "Danach ist es wieder ein normaler Stick, ohne die Entsperrung.", "之后它会恢复为普通 U 盘，不再包含解锁。";
    StickJoined: "The stick is one full-size drive again", "Der Stick ist wieder ein ganzes Laufwerk", "U 盘已恢复为一个完整的驱动器";
    DoFormat: "Formatting the stick...", "Der Stick wird formatiert...", "正在格式化 U 盘...";
    DoStick: "Copying the files. Leave the stick plugged in...", "Dateien werden kopiert. Lass den Stick stecken...", "正在复制文件，不要拔出 U 盘...";
    StickDone: "Your USB stick is ready", "Dein USB-Stick ist bereit", "U 盘已准备好";
    StickDone1: "1. Restart and start from the stick. If it is not offered, tap {0} at the start.", "1. Starte neu, und zwar vom Stick. Wird er nicht angeboten, drücke beim Start mehrmals {0}.", "1. 重启电脑并从 U 盘启动。如果没有列出，请在启动时反复按 {0}。";
    StickDone2: "2. Press U in the menu. Windows then starts with your card unlocked.", "2. Drücke im Menü U. Danach startet Windows, und deine Karte ist entsperrt.", "2. 在菜单中按 U。之后 Windows 会启动，显卡已解锁。";
    StickDone3: "With \"Restart now\" a blue menu appears. Choose \"Use a device\" and then your USB stick.", "Bei „Jetzt neu starten“ kommt ein blaues Menü. Wähle „Ein Gerät verwenden“ und dann deinen USB-Stick.", "点击“立即重启”后会出现蓝色菜单，请选择“使用设备”，然后选择你的 U 盘。";
    StickGsp: "Your RTX 20 card needs one more setting: click \"Back\" and switch it on before you restart.", "Deine RTX-20-Karte braucht noch eine Einstellung: Klicke auf „Zurück“ und schalte sie ein, bevor du neu startest.", "你的 RTX 20 显卡还需要一项设置：请点击“返回”，在重启前开启它。";
    KeyGuide: "First: Secure Boot is on. Switch it off in the BIOS, or keep it on and add my key once:", "Zuerst: Secure Boot ist an. Schalte es im BIOS aus, oder lass es an und füge einmal meinen Schlüssel hinzu:", "首先：安全启动已开启。请在 BIOS 中关闭它，或保持开启并添加一次我的密钥：";
    KeyGuide1: "• Set the Secure Boot mode to \"Custom\" and open {0}.", "• Stelle den Secure-Boot-Modus auf „Custom“ und öffne {0}.", "• 将 Secure Boot 模式设为“Custom”，然后打开 {0}。";
    KeyGuide2: "• Choose \"Append\", never \"Delete\" or \"Clear\". Then pick AdaUnlock_SecureBoot.cer on the stick.", "• Wähle „Append“, nie „Delete“ oder „Clear“. Nimm dann AdaUnlock_SecureBoot.cer auf dem Stick.", "• 选择“Append”，不要选“Delete”或“Clear”。然后选择 U 盘上的 AdaUnlock_SecureBoot.cer。";

    // Into the BIOS
    BiosTitle: "Restart into the BIOS", "Ins BIOS neu starten", "重启进入 BIOS";
    BiosKey: "Switch Secure Boot off", "Secure Boot ausschalten", "关闭安全启动";
    BiosKey1: "1. In the BIOS, look for \"Secure Boot\" and set it to \"Disabled\". Some ASUS boards call it \"OS Type\" and \"Other OS\".", "1. Suche im BIOS nach „Secure Boot“ und stelle es auf „Disabled“. Bei manchen ASUS-Boards heißt es „OS Type“ und „Other OS“.", "1. 在 BIOS 中找到“Secure Boot”并设为“Disabled”。部分华硕主板上叫“OS Type”，请选“Other OS”。";
    BiosFast: "Switch Fast Boot off", "Fast Boot ausschalten", "关闭 Fast Boot";
    BiosFast1: "1. In the BIOS, look for \"Fast Boot\", usually on the page \"Boot\". Set it to \"Disabled\".", "1. Suche im BIOS nach „Fast Boot“, meistens auf der Seite „Boot“. Stelle es auf „Disabled“.", "1. 在 BIOS 中找到“Fast Boot”，通常在“Boot”页面。将它设为“Disabled”。";
    BiosSave: "2. Press F10 to save. Windows starts, and you open this program again.", "2. Speichere mit F10. Danach startet Windows, und du öffnest dieses Programm noch einmal.", "2. 按 F10 保存。Windows 启动后，再次打开本程序。";
    BiosKeep: "Do you need Secure Boot, for example for a game? Prepare a USB stick, then I show you how to add my key.", "Brauchst du Secure Boot, zum Beispiel für ein Spiel? Bereite einen USB-Stick vor, dann zeige ich dir, wie du meinen Schlüssel hinzufügst.", "需要保留安全启动（例如玩某些游戏）？请制作 U 盘，我会告诉你如何添加我的密钥。";
    BiosPhone: "Scan this with your phone, so you can read along.", "Scanne das mit dem Handy, dann kannst du mitlesen.", "用手机扫描二维码，可以边看边操作。";
    BiosFailed: "This PC cannot open the BIOS by itself. Restart it and tap Del or F2.", "Dieser PC kann das BIOS nicht von selbst öffnen. Starte ihn neu und drücke mehrmals Entf oder F2.", "这台电脑无法自动打开 BIOS。请重启并连续按 Del 或 F2。";
    RestartFailed: "Windows did not start the restart. Please restart the PC yourself.", "Windows hat den Neustart nicht ausgeführt. Starte den PC bitte selbst neu.", "Windows 没有执行重启，请自己重启电脑。";

    // Log
    DoLog: "Looking for the newest log...", "Ich suche das neueste Log...", "正在查找最新日志...";
    LogDone: "The log is saved", "Das Log ist gespeichert", "日志已保存";
    LogNext: "Attach this file to your question on GitHub. A short text for it is in your clipboard, just press Ctrl+V there.", "Hänge diese Datei auf GitHub an deine Frage an. Ein kurzer Text dafür liegt in der Zwischenablage, drücke dort einfach Strg+V.", "在 GitHub 提问时请附上这个文件。简短说明已复制到剪贴板，直接按 Ctrl+V 即可。";
    LogNone: "No log found. Start the PC once with the unlock and then try again.", "Kein Log gefunden. Starte den PC einmal mit der Entsperrung und versuche es dann noch einmal.", "未找到日志。请先使用解锁功能启动一次电脑，然后重试。";
    ShowFile: "Show the file", "Datei zeigen", "显示文件";
    AskOnGitHub: "Ask on GitHub", "Auf GitHub fragen", "在 GitHub 提问";

    // Dashboard
    PythonMissing: "The Dashboard needs Python", "Das Dashboard braucht Python", "仪表板需要 Python";
    PythonMissing1: "It was not found on this PC. In the installer, tick \"Add python.exe to PATH\".", "Es wurde auf diesem PC nicht gefunden. Setze im Installer den Haken bei „Add python.exe to PATH“.", "这台电脑上没有找到。安装时请勾选“Add python.exe to PATH”。";
    PythonMissing2: "The unlock, the switches and the speed test work without it.", "Die Entsperrung, die Schalter und der Tempo-Test gehen auch ohne.", "解锁、开关和测速都不需要它。";
    PythonGet: "Get Python", "Python holen", "获取 Python";

    // Remove
    UndoTitle: "Remove the unlock from this PC?", "Entsperrung von diesem PC entfernen?", "从这台电脑移除解锁？";
    UndoUnlock: "• Your card is no longer unlocked at the start.", "• Deine Karte wird beim Start nicht mehr entsperrt.", "• 启动时不再解锁显卡。";
    UndoWindows: "• The Windows settings that this program has changed are as before.", "• Die Windows-Einstellungen, die dieses Programm geändert hat, sind wieder wie vorher.", "• 本程序更改过的 Windows 设置会恢复原样。";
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
    HelpFor: "Help for {0}", "Hilfe zu {0}", "{0} 的帮助";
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
        assert_eq!(fill(T::ThisVersion, Lang::De, &["v3.0.0"]), "Version v3.0.0");
        assert_eq!((Lang::from_code("de-AT"), Lang::from_code("zh-CN"), Lang::from_code("fr")), (Lang::De, Lang::Zh, Lang::En));
    }
}
