<#
.SYNOPSIS
    Sets up Universal GPU Unlock, with or without a USB stick.
.DESCRIPTION
    Checks this PC and shows only what needs attention, then copies the files to a FAT32 stick
    or to the small internal GPU_UNLOCK partition, which starts the boot menu once by itself.
    Texts: English, German and Chinese, chosen by the Windows display language. This file holds
    all setup texts; Create-Unlock-Partition.ps1 loads them from here.
.PARAMETER Menu
    Show the start menu of Setup.bat. The exit code is 10 + the chosen number (10 = quit).
.PARAMETER Update
    Update a stick that already contains Universal GPU Unlock.
.PARAMETER SaveLog
    Save the boot logs to the folder Boot-Logs and show the newest one.
.PARAMETER Say
    Print these texts and exit (used by the batch files).
.PARAMETER LoadOnly
    Load the functions without running the setup.
#>
param([switch]$LoadOnly, [switch]$Menu, [switch]$Update, [switch]$SaveLog, [string[]]$Say)

$GuSetupTexts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - Set up the unlock'
        admin = 'Windows will ask for permission. Please click Yes.'
        s1 = 'Step 1 of 3: Checking your PC'
        how = 'How do you want to set it up?'
        how1 = 'Without a USB stick (new). The files go to a small extra partition on this PC.'
        how2 = 'With a USB stick. Choose this for another PC, or if the first way does not work.'
        how_ask = 'Enter 1 or 2 (or Q to stop)'
        int_sb = 'To set it up without a USB stick, first switch Secure Boot off or add my key. Then start Setup again.'
        int_s2 = 'Step 2 of 3: The extra partition on this PC'
        int_have = 'The extra partition is already there.'
        int_why = 'You do not need a USB stick. The files go to a small extra partition on this PC.'
        int_none = 'The extra partition is not there yet, so nothing was set up. You can start Setup again or use a USB stick.'
        int_s3 = 'Step 3 of 3: Copying the files. Please wait...'
        int_done = 'DONE. The unlock menu opens by itself at the next restart, just this once.'
        int_n1 = '1. Restart the PC. The menu appears before Windows.'
        int_n2 = '2. Press I, type INSTALL and press Enter. The PC restarts by itself. Keep it switched on until Windows is up.'
        int_back = 'Does Windows start without the menu? Restart, tap {0} and choose "GPU Unlock Setup". If it is not listed, use a USB stick.'
        int_wait = 'If you press nothing in the menu, Windows starts as usual.'
        s2 = 'Step 2 of 3: Your USB stick'
        s3 = 'Step 3 of 3: Copying the files. Please wait and leave the stick plugged in...'
        gpu_ok = 'Your card works: {0}'
        gpu_no = 'Your card is not supported: {0}. You can still prepare the stick for another PC.'
        gpu_none = 'No NVIDIA card found. You can still prepare the stick for another PC.'
        csm_on = 'CSM is on in the BIOS. Switch it off before you start from the stick, or the screen may stay black.'
        sb_on = 'Secure Boot is on. Switch it off in the BIOS, or add my key AdaUnlock_SecureBoot.cer there.'
        bitlocker = 'Your drive is encrypted with BitLocker. Write down your recovery key first: aka.ms/myrecoverykey'
        s0ix = 'This PC uses Modern Standby. If the card is slow after sleep mode, restart the PC.'
        reinstall = 'An older automatic unlock is installed. In the boot menu press R first, restart, then press I.'
        disabled = 'The automatic unlock is installed but switched off. Press I in the boot menu to switch it on again.'
        update = 'The automatic unlock on this PC is older than this version. Press I in the boot menu to update it.'
        esp_small = 'Your built-in boot partition only has {0} MB free. Run Setup.bat [3] before you use automatic unlock [I].'
        dxe_disabled = 'Auto-unlock is currently paused (DISABLE.FLG). Run tools\Toggle-DXE-Bypass.bat to turn it back on.'
        upd_avail = 'New version {0} is available at github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        bootkey_detected = 'For your {0} board, restart and tap {1} repeatedly to pick the USB stick.'
        phone_board = 'Open on your phone for your board guide: {0}'
        stick_upd_auto = 'This stick already has Universal GPU Unlock — updating it in place.'
        log_zip = 'Support bundle saved: {0}'
        log_clip = 'A short issue summary was copied to your clipboard (just press Ctrl+V on GitHub).'
        by_line = 'by BrightRaider  |  github.com/BrightRaider'
        gsp = 'RTX 20 cards need one extra Windows setting.'
        gsp_ask = 'Set it now? (Y/n)'
        gsp_ok = 'Done.'
        gsp_bad = 'That did not work. Please run tools\Toggle-Turing-GSP.bat later.'
        cli_missing = 'bin\gpu-unlock.exe is missing. Open Windows Security -> Protection history to check if antivirus moved it, or extract the ZIP again.'
        cli_failed = 'bin\gpu-unlock.exe failed to report this PC state. Please try running it again or extract the ZIP again.'
        plug = 'No USB stick found. Plug one in and press Enter (or type Q to stop)'
        pick = 'More than one stick found. Which one? Enter the number (or Q to stop)'
        use = 'Stick: {0}'
        keep = 'Your files on it will be kept.'
        same = 'Setup is running from this stick. Please copy the folder to your PC and start Setup.bat there.'
        big = 'Windows cannot format a stick larger than 32 GB as one FAT32 drive.'
        big_plan = 'I can erase ALL data on {0} (Disk #{1}: {2}) and split it into: 1 GB FAT32 (GPU_UNLOCK, for booting) + {3} GB exFAT (USB_DATA, for normal files).'
        big_ext_warn = 'WARNING: Disk #{0} ({1} GB, MediaType={2}) looks like an external USB HDD/SSD or large drive — double-check that it holds no important data!'
        big_multi = 'Refused to protect your data: Disk #{0} has {1} partitions ({2}). Only single-partition USB sticks are split automatically.'
        big_undo = 'You can undo this anytime with tools\Restore-USB-Stick.bat (puts the stick back to one full-size exFAT drive).'
        big_ask = 'Type DELETE to split this stick, or press Enter to cancel'
        big_run = 'Creating 1 GB boot partition and exFAT data partition...'
        big_done_tip = 'Tip: To return this stick to one full-size drive later, run tools\Restore-USB-Stick.bat.'
        big_no_disk = 'Could not read the physical USB disk for splitting.'
        fmt = 'This stick must be formatted first. EVERYTHING ON {0} WILL BE DELETED.'
        fmt_ask = 'Type DELETE and press Enter to continue. Anything else stops'
        fmt_word = 'DELETE'
        fmt_run = 'Formatting...'
        stopped = 'Stopped. Nothing was changed.'
        failed = 'That did not work: {0}'
        done = 'DONE. Your USB stick is ready.'
        n1 = '1. Restart the PC and start from the stick.'
        n2 = '2. Press U in the menu. Windows then starts with your card unlocked.'
        n3 = '3. In Windows, double-click Check-GPU-Unlock.bat to see if it worked.'
        phone = 'Open this page on your phone, so you can read along: brightraider.github.io/universal-gpu-unlock'
        blue = 'Shall I restart now? A blue menu appears. Choose "Use a device" and then your USB stick.'
        bootkey = 'If the stick is not listed there: restart and press F8 (ASUS), F11 (MSI, ASRock) or F12 (Gigabyte).'
        restart_ask = 'Save your work first. Restart now? (y/N)'
        bye = 'Press Enter to close this window'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - Setup'
        m1 = 'Set up the unlock     (start here)'
        m2 = 'Update a stick you already use'
        m3 = 'Make room on this PC  (only if the boot menu asks for it)'
        m4 = 'Open the Dashboard'
        m5 = 'Save a log to ask for help'
        mq = 'Quit'
        menu_ask = 'Press a number and Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - Update your USB stick'
        upd_plug = 'No stick with Universal GPU Unlock found. Plug it in and press Enter (or type Q to stop)'
        upd_copy = 'Copying the files. Please wait and leave the stick plugged in...'
        upd_done = 'DONE. Your USB stick is up to date.'
        upd_auto = 'Do you use the automatic unlock without the stick? Then start from the stick once, press I and type INSTALL.'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - Save a log'
        log_ok = 'DONE. The newest log is saved here:'
        log_next = 'Attach this file to your question: github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = 'No log found. Start the PC once with the unlock and then try again.'
        py_need = 'The Dashboard needs Python, and it was not found on this PC.'
        chk_line = 'The line RESULT above tells you if your card is unlocked.'
        py_get = 'Get it here: https://www.python.org/downloads/ In the installer, tick "Add python.exe to PATH".'
        py_key = 'You do not need Python for the unlock itself. Press a key to check now if your card is unlocked.'
        p_title = 'UNIVERSAL GPU UNLOCK - Make room on this PC'
        p_why = 'The automatic unlock (key I) needs about 85 MB. On many PCs, the Windows boot partition is too small for that.'
        p_how = 'This step takes 512 MB from a drive and makes a small extra partition. Your files stay where they are.'
        p_exists = 'This PC already has the extra partition ({0} MB). There is nothing to do here.'
        p_none = 'No suitable drive found. It needs at least 1 GB of free space.'
        p_disk_ask = 'Open Windows Disk Management, so you can do it yourself? (y/N)'
        p_list = 'Which drive can give up 512 MB?'
        p_item = '{0}: {1}, {2} GB of {3} GB free ({4})'
        p_nolabel = 'no name'
        p_best = '<- recommended'
        p_windows = '<- Windows'
        p_disk = 'Open Windows Disk Management'
        p_quit = 'Cancel'
        p_ask = 'Enter the number'
        p_bad = 'This choice is not in the list. Nothing was changed.'
        p_plan = 'Drive {0}: gets 512 MB smaller. The new partition is called GPU_UNLOCK.'
        p_go = 'Continue? (y/N)'
        p_hide = 'Hide the new partition in Explorer? (Y/n)'
        p_look = 'Open Windows Disk Management and check the drive before you try again.'
        p_done = 'DONE. The new partition is ready.'
        p_next1 = '1. Start from your USB stick, press I and type INSTALL.'
        p_next2 = '2. The PC restarts by itself. Keep it switched on until Windows is up, then remove the stick.'
        sb_guide = 'Secure Boot is still on. Switch it off in the BIOS, or keep it on and add my key once:'
        sb_g1 = '1. Restart and open the BIOS (usually Del or F2). Set the Secure Boot mode to "Custom" and open: {0}'
        sb_g2 = '2. Choose "Append", never "Delete" or "Clear". Then pick AdaUnlock_SecureBoot.cer on the USB stick.'
        sb_g3 = '3. Leave the mode on "Custom" and save with F10. Menu names can differ a little on your board.'
        space_ask = 'Do you also want to use the automatic unlock (key I)? Then I can make room for it now. (y/N)'
        m6 = 'Undo the split of a big USB stick'
        help_nr = 'Help for {0}: brightraider.github.io/universal-gpu-unlock#{0}'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - Unlock einrichten'
        admin = 'Windows fragt gleich nach einer Erlaubnis. Klicke bitte auf Ja.'
        s1 = 'Schritt 1 von 3: Dein PC wird geprüft'
        how = 'Wie möchtest du es einrichten?'
        how1 = 'Ohne USB-Stick (neu). Die Dateien kommen auf eine kleine Extra-Partition auf diesem PC.'
        how2 = 'Mit USB-Stick. Nimm das für einen anderen PC oder wenn der erste Weg nicht klappt.'
        how_ask = 'Gib 1 oder 2 ein (oder Q zum Abbrechen)'
        int_sb = 'Für die Einrichtung ohne USB-Stick schalte zuerst Secure Boot aus oder füge meinen Schlüssel hinzu. Starte dann das Setup neu.'
        int_s2 = 'Schritt 2 von 3: Die Extra-Partition auf diesem PC'
        int_have = 'Die Extra-Partition ist schon da.'
        int_why = 'Du brauchst keinen USB-Stick. Die Dateien kommen auf eine kleine Extra-Partition auf diesem PC.'
        int_none = 'Die Extra-Partition gibt es noch nicht, deshalb wurde nichts eingerichtet. Starte das Setup neu oder nimm einen USB-Stick.'
        int_s3 = 'Schritt 3 von 3: Dateien werden kopiert. Bitte warten...'
        int_done = 'FERTIG. Beim nächsten Neustart öffnet sich das Unlock-Menü einmal von selbst.'
        int_n1 = '1. Starte den PC neu. Das Menü erscheint vor Windows.'
        int_n2 = '2. Drücke I, tippe INSTALL und drücke Enter. Der PC startet von selbst neu. Lass ihn an, bis Windows da ist.'
        int_back = 'Windows startet ohne das Menü? Starte neu, drücke mehrmals {0} und wähle "GPU Unlock Setup". Steht es dort nicht, nimm einen USB-Stick.'
        int_wait = 'Wenn du im Menü nichts drückst, startet Windows ganz normal.'
        s2 = 'Schritt 2 von 3: Dein USB-Stick'
        s3 = 'Schritt 3 von 3: Dateien werden kopiert. Bitte warten und den Stick stecken lassen...'
        gpu_ok = 'Mit deiner Karte klappt es: {0}'
        gpu_no = 'Deine Karte wird nicht unterstützt: {0}. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        gpu_none = 'Keine NVIDIA-Karte gefunden. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        csm_on = 'CSM ist im BIOS an. Schalte es aus, bevor du vom Stick startest. Sonst kann der Bildschirm schwarz bleiben.'
        sb_on = 'Secure Boot ist an. Schalte es im BIOS aus oder füge dort meinen Schlüssel AdaUnlock_SecureBoot.cer hinzu.'
        bitlocker = 'Deine Festplatte ist mit BitLocker verschlüsselt. Schreib dir vorher den Schlüssel auf: aka.ms/myrecoverykey'
        s0ix = 'Dieser PC nutzt Modern Standby. Ist die Karte nach dem Standby langsam, starte den PC neu.'
        reinstall = 'Eine ältere automatische Entsperrung ist installiert. Drücke im Boot-Menü erst R, starte neu und drücke dann I.'
        disabled = 'Die automatische Entsperrung ist installiert, aber ausgeschaltet. Mit I im Boot-Menü schaltest du sie wieder ein.'
        update = 'Die automatische Entsperrung auf diesem PC ist älter als diese Version. Mit I im Boot-Menü aktualisierst du sie.'
        esp_small = 'Deine interne Startpartition hat nur {0} MB frei. Starte erst Setup.bat [3], bevor du [I] nutzt.'
        dxe_disabled = 'Die automatische Entsperrung ist pausiert (DISABLE.FLG). Mit tools\Toggle-DXE-Bypass.bat schaltest du sie wieder ein.'
        upd_avail = 'Neue Version {0} verfügbar: github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        bootkey_detected = 'Für dein {0}-Board: neu starten und immer wieder {1} drücken, um den Stick zu wählen.'
        phone_board = 'Für dein Handy (passend vorausgefüllt): {0}'
        stick_upd_auto = 'Auf diesem Stick ist Universal GPU Unlock schon drauf — ich aktualisiere ihn direkt.'
        log_zip = 'Support-Paket gespeichert: {0}'
        log_clip = 'Ein kurzer Problem-Text liegt in der Zwischenablage (auf GitHub einfach Strg+V drücken).'
        by_line = 'von BrightRaider  |  github.com/BrightRaider'
        gsp = 'RTX-20-Karten brauchen eine zusätzliche Windows-Einstellung.'
        gsp_ask = 'Jetzt einstellen? (J/n)'
        gsp_ok = 'Erledigt.'
        gsp_bad = 'Das hat nicht geklappt. Starte später bitte tools\Toggle-Turing-GSP.bat.'
        cli_missing = 'bin\gpu-unlock.exe fehlt. Öffne Windows-Sicherheit -> Schutzverlauf, falls ein Virenscanner sie verschoben hat, oder entpacke das ZIP neu.'
        cli_failed = 'bin\gpu-unlock.exe konnte den PC-Status nicht auslesen. Bitte noch einmal versuchen oder das ZIP neu entpacken.'
        plug = 'Kein USB-Stick gefunden. Stecke einen ein und drücke Enter (oder tippe Q zum Beenden)'
        pick = 'Mehrere Sticks gefunden. Welcher soll es sein? Gib die Nummer ein (oder Q zum Beenden)'
        use = 'Stick: {0}'
        keep = 'Deine Dateien darauf bleiben erhalten.'
        same = 'Das Setup läuft gerade von diesem Stick. Kopiere den Ordner bitte auf deinen PC und starte Setup.bat dort.'
        big = 'Windows kann Sticks über 32 GB nicht als ein einziges FAT32-Laufwerk formatieren.'
        big_plan = 'Ich kann ALLE Daten auf {0} (Datenträger #{1}: {2}) löschen und ihn aufteilen in: 1 GB FAT32 (GPU_UNLOCK, zum Booten) + {3} GB exFAT (USB_DATA, für normale Dateien).'
        big_ext_warn = 'WARNUNG: Datenträger #{0} ({1} GB, MediaType={2}) sieht wie eine externe USB-Festplatte/SSD oder ein sehr großes Laufwerk aus — prüfe genau, ob keine wichtigen Daten darauf liegen!'
        big_multi = 'Zum Schutz deiner Daten abgelehnt: Datenträger #{0} hat {1} Partitionen ({2}). Automatisch aufgeteilt werden nur USB-Sticks mit einer einzigen Datenpartition.'
        big_undo = 'Du kannst das jederzeit wieder rückgängig machen: starte dazu tools\Restore-USB-Stick.bat (macht daraus wieder eine einzige volle exFAT-Partition).'
        big_ask = 'Tippe LÖSCHEN zum Aufteilen oder drücke Enter zum Abbrechen'
        big_run = 'Erstelle 1-GB-Boot-Partition und exFAT-Datenpartition...'
        big_done_tip = 'Tipp: Um den Stick später wieder auf volle Größe zurückzustellen, starte tools\Restore-USB-Stick.bat.'
        big_no_disk = 'Der physische USB-Stick konnte zum Aufteilen nicht gelesen werden.'
        fmt = 'Dieser Stick muss zuerst formatiert werden. ALLES AUF {0} WIRD GELÖSCHT.'
        fmt_ask = 'Tippe LÖSCHEN und drücke Enter, um weiterzumachen. Alles andere bricht ab'
        fmt_word = 'LÖSCHEN'
        fmt_run = 'Wird formatiert...'
        stopped = 'Abgebrochen. Es wurde nichts geändert.'
        failed = 'Das hat nicht geklappt: {0}'
        done = 'FERTIG. Dein USB-Stick ist bereit.'
        n1 = '1. Starte den PC neu, und zwar vom Stick.'
        n2 = '2. Drücke im Menü U. Danach startet Windows, und deine Karte ist entsperrt.'
        n3 = '3. Doppelklicke in Windows auf Check-GPU-Unlock.bat. Dort steht, ob es geklappt hat.'
        phone = 'Öffne diese Seite auf dem Handy, dann kannst du mitlesen: brightraider.github.io/universal-gpu-unlock'
        blue = 'Soll ich jetzt neu starten? Es erscheint ein blaues Menü. Wähle "Ein Gerät verwenden" und dann deinen USB-Stick.'
        bootkey = 'Steht der Stick dort nicht: Starte neu und drücke F8 (ASUS), F11 (MSI, ASRock) oder F12 (Gigabyte).'
        restart_ask = 'Speichere vorher deine Arbeit. Jetzt neu starten? (j/N)'
        bye = 'Drücke Enter, um das Fenster zu schließen'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - Setup'
        m1 = 'Unlock einrichten          (hier anfangen)'
        m2 = 'Vorhandenen Stick aktualisieren'
        m3 = 'Platz auf dem PC schaffen  (nur wenn das Boot-Menü danach fragt)'
        m4 = 'Dashboard öffnen'
        m5 = 'Log speichern, um Hilfe zu bekommen'
        mq = 'Beenden'
        menu_ask = 'Drücke eine Nummer und Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - USB-Stick aktualisieren'
        upd_plug = 'Kein Stick mit Universal GPU Unlock gefunden. Stecke ihn ein und drücke Enter (oder tippe Q zum Beenden)'
        upd_copy = 'Dateien werden kopiert. Bitte warten und den Stick stecken lassen...'
        upd_done = 'FERTIG. Dein USB-Stick ist auf dem neuesten Stand.'
        upd_auto = 'Nutzt du die automatische Entsperrung ohne Stick? Dann starte einmal vom Stick, drücke I und tippe INSTALL.'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - Log speichern'
        log_ok = 'FERTIG. Das neueste Log liegt hier:'
        log_next = 'Hänge diese Datei an deine Frage an: github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = 'Kein Log gefunden. Starte den PC einmal mit der Entsperrung und versuche es dann noch einmal.'
        py_need = 'Das Dashboard braucht Python, und das wurde auf diesem PC nicht gefunden.'
        chk_line = 'Die Zeile RESULT oben sagt dir, ob deine Karte entsperrt ist.'
        py_get = 'Hier bekommst du es: https://www.python.org/downloads/ Setze im Installer den Haken bei "Add python.exe to PATH".'
        py_key = 'Für die Entsperrung selbst brauchst du kein Python. Drücke eine Taste, um jetzt zu prüfen, ob deine Karte entsperrt ist.'
        p_title = 'UNIVERSAL GPU UNLOCK - Platz auf dem PC schaffen'
        p_why = 'Die automatische Entsperrung (Taste I) braucht etwa 85 MB. Auf vielen PCs ist die Windows-Startpartition dafür zu klein.'
        p_how = 'Dieser Schritt nimmt 512 MB von einem Laufwerk und legt eine kleine zusätzliche Partition an. Deine Dateien bleiben, wo sie sind.'
        p_exists = 'Dieser PC hat die zusätzliche Partition schon ({0} MB). Hier ist nichts zu tun.'
        p_none = 'Kein passendes Laufwerk gefunden. Es muss mindestens 1 GB frei sein.'
        p_disk_ask = 'Soll ich die Windows-Datenträgerverwaltung öffnen, damit du es selbst machen kannst? (j/N)'
        p_list = 'Welches Laufwerk kann 512 MB abgeben?'
        p_item = '{0}: {1}, {2} GB von {3} GB frei ({4})'
        p_nolabel = 'ohne Namen'
        p_best = '<- empfohlen'
        p_windows = '<- Windows'
        p_disk = 'Windows-Datenträgerverwaltung öffnen'
        p_quit = 'Abbrechen'
        p_ask = 'Gib die Nummer ein'
        p_bad = 'Diese Auswahl gibt es nicht. Es wurde nichts geändert.'
        p_plan = 'Laufwerk {0}: wird 512 MB kleiner. Die neue Partition heißt GPU_UNLOCK.'
        p_go = 'Weitermachen? (j/N)'
        p_hide = 'Die neue Partition im Explorer ausblenden? (J/n)'
        p_look = 'Öffne die Windows-Datenträgerverwaltung und sieh dir das Laufwerk an, bevor du es noch einmal versuchst.'
        p_done = 'FERTIG. Die neue Partition ist bereit.'
        p_next1 = '1. Starte von deinem USB-Stick, drücke I und tippe INSTALL.'
        p_next2 = '2. Der PC startet von selbst neu. Lass ihn an, bis Windows da ist, und zieh dann den Stick ab.'
        sb_guide = 'Secure Boot ist noch an. Schalte es im BIOS aus, oder lass es an und füge einmal meinen Schlüssel hinzu:'
        sb_g1 = '1. Starte neu und öffne das BIOS (meist Entf oder F2). Stelle den Secure-Boot-Modus auf „Custom“ und öffne: {0}'
        sb_g2 = '2. Wähle „Append“, nie „Delete“ oder „Clear“. Nimm dann AdaUnlock_SecureBoot.cer auf dem USB-Stick.'
        sb_g3 = '3. Lass den Modus auf „Custom“ und speichere mit F10. Die Menünamen können auf deinem Board etwas anders sein.'
        space_ask = 'Möchtest du auch das automatische Entsperren (Taste I) nutzen? Dann schaffe ich jetzt Platz dafür. (j/N)'
        m6 = 'Großen USB-Stick wieder zusammenfügen'
        help_nr = 'Hilfe zu {0}: brightraider.github.io/universal-gpu-unlock#{0}'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - 设置解锁'
        admin = 'Windows 会请求权限，请点击“是”。'
        s1 = '第 1 步（共 3 步）：检查电脑'
        how = '你想怎样设置？'
        how1 = '不用 U 盘（新）。文件会放到这台电脑上的一个小型额外分区。'
        how2 = '使用 U 盘。适合为其他电脑设置，或第一种方法不成功时使用。'
        how_ask = '请输入 1 或 2（输入 Q 取消）'
        int_sb = '如果不想用 U 盘，请先关闭安全启动（Secure Boot）或添加我的密钥，然后重新运行设置。'
        int_s2 = '第 2 步（共 3 步）：这台电脑上的额外分区'
        int_have = '额外分区已经存在。'
        int_why = '不需要 U 盘。文件会放到这台电脑上的一个小型额外分区。'
        int_none = '还没有额外分区，因此没有进行设置。你可以重新运行设置，或使用 U 盘。'
        int_s3 = '第 3 步（共 3 步）：正在复制文件，请稍候...'
        int_done = '完成。下次重启时，解锁菜单会自动打开一次。'
        int_n1 = '1. 重启电脑。菜单会在 Windows 启动之前出现。'
        int_n2 = '2. 按 I，输入 INSTALL，然后按 Enter。电脑会自动重启。请保持开机直到进入 Windows。'
        int_back = 'Windows 直接启动，没有出现菜单？请重启并连续按 {0}，选择 "GPU Unlock Setup"。如果没有这一项，请使用 U 盘。'
        int_wait = '如果在菜单中不按任何键，Windows 会照常启动。'
        s2 = '第 2 步（共 3 步）：选择 U 盘'
        s3 = '第 3 步（共 3 步）：正在复制文件，请稍候，不要拔出 U 盘...'
        gpu_ok = '你的显卡支持：{0}'
        gpu_no = '你的显卡不支持：{0}。仍可为其他电脑准备 U 盘。'
        gpu_none = '未找到 NVIDIA 显卡。仍可为其他电脑准备 U 盘。'
        csm_on = 'BIOS 中的 CSM 已开启。从 U 盘启动前请先关闭，否则屏幕可能一直黑屏。'
        sb_on = 'Secure Boot 已开启。请在 BIOS 中关闭，或添加我的密钥 AdaUnlock_SecureBoot.cer。'
        bitlocker = '硬盘已用 BitLocker 加密。请先记下恢复密钥：aka.ms/myrecoverykey'
        s0ix = '此电脑使用现代待机。如果睡眠后显卡变慢，请重启电脑。'
        reinstall = '已安装旧版自动解锁。请在启动菜单中先按 R，重启后再按 I。'
        disabled = '自动解锁已安装但未启用。在启动菜单中按 I 可重新启用。'
        update = '此电脑上的自动解锁版本较旧。在启动菜单中按 I 可更新。'
        esp_small = '内置启动分区仅剩 {0} MB。使用自动解锁 [I] 前请先运行 Setup.bat [3]。'
        dxe_disabled = '自动解锁当前已暂停 (DISABLE.FLG)。请运行 tools\Toggle-DXE-Bypass.bat 重新开启。'
        upd_avail = '有新版本 {0} 可用：github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        bootkey_detected = '你的主板（{0}）：重启后连按 {1} 选择 U 盘。'
        phone_board = '手机扫码或打开（已按主板预填）：{0}'
        stick_upd_auto = '此 U 盘已安装 Universal GPU Unlock，将直接更新。'
        log_zip = '排查压缩包已保存：{0}'
        log_clip = '简短信息已复制到剪贴板（在 GitHub 直接按 Ctrl+V 粘贴）。'
        by_line = 'by BrightRaider  |  github.com/BrightRaider'
        gsp = 'RTX 20 显卡需要额外设置一项 Windows 选项。'
        gsp_ask = '现在设置吗？(Y/n)'
        gsp_ok = '完成。'
        gsp_bad = '设置失败。请稍后运行 tools\Toggle-Turing-GSP.bat。'
        cli_missing = '缺少 bin\gpu-unlock.exe。请打开“Windows 安全中心 -> 保护历史记录”检查是否被误删，或重新解压 ZIP。'
        cli_failed = 'bin\gpu-unlock.exe 无法读取当前电脑状态，请重试或重新解压 ZIP。'
        plug = '未找到 U 盘。请插入后按 Enter（输入 Q 退出）'
        pick = '找到多个 U 盘。请输入编号（输入 Q 退出）'
        use = 'U 盘：{0}'
        keep = '里面的文件会保留。'
        same = '安装程序正在从这个 U 盘运行。请把文件夹复制到电脑上，再运行 Setup.bat。'
        big = 'Windows 无法将大于 32 GB 的 U 盘格式化为单个 FAT32 分区。'
        big_plan = '我可以清空 {0}（磁盘 #{1}：{2}）上的全部数据并拆分为：1 GB FAT32（GPU_UNLOCK，用于启动）+ {3} GB exFAT（USB_DATA，用于日常文件）。'
        big_ext_warn = '警告：磁盘 #{0}（{1} GB，MediaType={2}）看起来像外接 USB 硬盘/SSD 或大容量驱动器，请务必确认里面没有重要数据！'
        big_multi = '为保护数据已拒绝：磁盘 #{0} 包含 {1} 个分区（{2}）。自动拆分仅支持只有一个数据分区的 U 盘。'
        big_undo = '随时可以恢复原状：运行 tools\Restore-USB-Stick.bat 即可还原为单个完整容量的 exFAT 分区。'
        big_ask = '输入 DELETE 开始拆分，或直接按 Enter 取消'
        big_run = '正在创建 1 GB 启动分区和 exFAT 数据分区...'
        big_done_tip = '提示：以后如需将 U 盘恢复为完整单个分区，请运行 tools\Restore-USB-Stick.bat。'
        big_no_disk = '无法读取该 U 盘的物理磁盘信息。'
        fmt = '需要先格式化这个 U 盘。{0} 上的所有内容都会被删除。'
        fmt_ask = '输入 DELETE 并按 Enter 继续，输入其他内容则取消'
        fmt_word = 'DELETE'
        fmt_run = '正在格式化...'
        stopped = '已取消，没有做任何更改。'
        failed = '操作失败：{0}'
        done = '完成。U 盘已准备好。'
        n1 = '1. 重启电脑，并从 U 盘启动。'
        n2 = '2. 在菜单中按 U。之后 Windows 会启动，显卡已解锁。'
        n3 = '3. 在 Windows 中双击 Check-GPU-Unlock.bat，查看是否成功。'
        phone = '用手机打开此页面，方便对照步骤：brightraider.github.io/universal-gpu-unlock'
        blue = '现在重启吗？会出现蓝色菜单，请选择“使用设备”，然后选择你的 U 盘。'
        bootkey = '如果没有列出 U 盘：重启并按 F8（华硕）、F11（微星、华擎）或 F12（技嘉）。'
        restart_ask = '请先保存工作。现在重启吗？(y/N)'
        bye = '按 Enter 关闭窗口'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - 安装程序'
        m1 = '设置解锁（从这里开始）'
        m2 = '更新已有的 U 盘'
        m3 = '在电脑上腾出空间（仅在启动菜单提示时需要）'
        m4 = '打开控制面板'
        m5 = '保存日志以便求助'
        mq = '退出'
        menu_ask = '输入数字并按 Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - 更新 U 盘'
        upd_plug = '未找到装有 Universal GPU Unlock 的 U 盘。请插入后按 Enter（输入 Q 退出）'
        upd_copy = '正在复制文件。请稍候，不要拔出 U 盘...'
        upd_done = '完成。你的 U 盘已是最新版本。'
        upd_auto = '如果你使用免 U 盘自动解锁：请从 U 盘启动一次，按 I 并输入 INSTALL。'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - 保存日志'
        log_ok = '完成。最新的日志保存在：'
        log_next = '提问时请附上这个文件：github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = '未找到日志。请先使用解锁功能启动一次电脑，然后重试。'
        py_need = '控制面板需要 Python，但这台电脑上没有找到。'
        chk_line = '上面的 RESULT 一行会告诉你显卡是否已解锁。'
        py_get = '下载地址：https://www.python.org/downloads/ 安装时请勾选 "Add python.exe to PATH"。'
        py_key = '解锁本身不需要 Python。按任意键即可检查显卡是否已解锁。'
        p_title = 'UNIVERSAL GPU UNLOCK - 在电脑上腾出空间'
        p_why = '自动解锁（按键 I）需要约 85 MB。许多电脑的 Windows 启动分区空间不够。'
        p_how = '这一步会从一个驱动器中划出 512 MB，创建一个小的额外分区。你的文件不受影响。'
        p_exists = '这台电脑已经有这个额外分区（{0} MB），无需任何操作。'
        p_none = '未找到合适的驱动器。至少需要 1 GB 可用空间。'
        p_disk_ask = '是否打开 Windows 磁盘管理，自己创建？(y/N)'
        p_list = '从哪个驱动器划出 512 MB？'
        p_item = '{0}: {1}，可用 {2} GB，共 {3} GB（{4}）'
        p_nolabel = '无名称'
        p_best = '<- 推荐'
        p_windows = '<- Windows'
        p_disk = '打开 Windows 磁盘管理'
        p_quit = '取消'
        p_ask = '输入数字'
        p_bad = '没有这个选项。未做任何更改。'
        p_plan = '驱动器 {0}: 将减少 512 MB。新分区名为 GPU_UNLOCK。'
        p_go = '继续吗？(y/N)'
        p_hide = '在资源管理器中隐藏新分区吗？(Y/n)'
        p_look = '重试之前，请打开 Windows 磁盘管理检查该驱动器。'
        p_done = '完成。新分区已准备好。'
        p_next1 = '1. 从 U 盘启动，按 I 并输入 INSTALL。'
        p_next2 = '2. 电脑会自动重启。请保持开机直到进入 Windows，然后拔出 U 盘。'
        sb_guide = 'Secure Boot 仍处于开启状态。请在 BIOS 中关闭它，或保持开启并添加一次我的密钥：'
        sb_g1 = '1. 重启并进入 BIOS（通常按 Del 或 F2）。将 Secure Boot 模式设为“Custom”，然后打开：{0}'
        sb_g2 = '2. 选择“Append”，不要选“Delete”或“Clear”。然后选择 U 盘上的 AdaUnlock_SecureBoot.cer。'
        sb_g3 = '3. 模式保持为“Custom”，按 F10 保存。不同主板的菜单名称可能略有不同。'
        space_ask = '还想使用自动解锁（按键 I）吗？我可以现在为它腾出空间。(y/N)'
        m6 = '将分区过的大容量 U 盘恢复为一个分区'
        help_nr = '{0} 的帮助：brightraider.github.io/universal-gpu-unlock#{0}'
    }
}

function Get-GuSetupLanguage([string]$Culture) {
    $two = "$Culture".Split('-')[0].ToLowerInvariant()
    if ($GuSetupTexts.ContainsKey($two)) { return $two }
    return 'en'
}

$script:GuLang = Get-GuSetupLanguage ([Globalization.CultureInfo]::CurrentUICulture.Name)

function Get-GuText([string]$Key, [object[]]$Values = @()) {
    $text = $GuSetupTexts[$script:GuLang][$Key]
    if ($Values.Count) { return ($text -f $Values) }
    return $text
}

# What the user should know before starting from the stick. $Preflight is the parsed
# "gpu-unlock.exe preflight --json"; $SupportedIds comes from Get-GuSupportedGpuIds.
function Get-GuSetupFindings($Preflight, [hashtable]$SupportedIds) {
    $cards = @($Preflight.display_adapters | Where-Object { $_ })
    $good = @($cards | Where-Object { $SupportedIds.ContainsKey(('{0:x4}' -f [int]$_.pci_device_id)) })
    if ($good.Count) {
        [pscustomobject]@{ Level = 'ok'; Key = 'gpu_ok'; Value = ($good.driver_desc -join ', ') }
    } elseif ($cards.Count) {
        [pscustomobject]@{ Level = 'warn'; Key = 'gpu_no'; Value = ($cards.driver_desc -join ', ') }
    } else {
        [pscustomobject]@{ Level = 'warn'; Key = 'gpu_none'; Value = $null }
    }
    $installed = [bool]$Preflight.stickless_status.installed_on_disk
    $keys = @(
        if ($Preflight.firmware.is_uefi -eq $false) { 'csm_on' }
        # With my key in the BIOS or an installed automatic unlock, Secure Boot is already sorted out.
        if ($Preflight.secure_boot_enabled -eq $true -and $Preflight.secure_boot_cert_in_db -ne $true -and -not $installed) { 'sb_on' }
        if ($Preflight.bitlocker_c.active -eq $true) { 'bitlocker' }
        if ($Preflight.acpi_s3.s0ix_active -eq $true) { 's0ix' }
        switch ($Preflight.stickless_status.status) {
            'reinstall_via_remove_recommended' { 'reinstall' }
            'installed_not_in_driver_order' { 'disabled' }
            'in_place_ok' { 'update' }
        }
        if (@($good | Where-Object { $_.arch_family -eq 'Turing' -and $_.enable_gpu_firmware -ne 1 }).Count) { 'gsp' }
        if ($Preflight.dxe_safety.disable_flag_present -eq $true) { 'dxe_disabled' }
    )
    foreach ($key in $keys) { [pscustomobject]@{ Level = 'warn'; Key = $key; Value = $null } }
    if ($Preflight.internal_esp.esp_too_small -eq $true) {
        [pscustomobject]@{ Level = 'warn'; Key = 'esp_small'; Value = $Preflight.internal_esp.esp_free_mib }
    }
}

# Setup without a USB stick needs a supported card in this PC and a firmware that may start the
# menu: 'yes', 'secure_boot' (the key is missing) or 'no'.
function Get-GuInternalChoice($Preflight, [hashtable]$SupportedIds) {
    $card = @($Preflight.display_adapters | Where-Object { $_ -and $SupportedIds.ContainsKey(('{0:x4}' -f [int]$_.pci_device_id)) })
    if (-not $card.Count -or $Preflight.firmware.is_uefi -ne $true) { return 'no' }
    if ($Preflight.secure_boot_enabled -eq $true -and $Preflight.secure_boot_cert_in_db -eq $false) { return 'secure_boot' }
    return 'yes'
}

# Where the BIOS keeps the allowed Secure Boot keys. Only the names that the makers document are board-specific.
function Get-GuKeyMenuPath([string]$BoardSlug) {
    switch ($BoardSlug) {
        'asus' { 'Boot > Secure Boot > Key Management > DB Management' }
        'asrock' { 'Security > Secure Boot > Key Management > Authorized Signatures (db)' }
        default { 'Secure Boot > Key Management > Authorized Signatures (db)' }
    }
}

function Test-GuKeyMissing($Preflight) {
    $Preflight.secure_boot_enabled -eq $true -and $Preflight.secure_boot_cert_in_db -eq $false -and
        -not $Preflight.stickless_status.installed_on_disk
}

function Test-GuNewerVersion([string]$Current, [string]$Latest) {
    try {
        $c = [version]($Current.Trim().TrimStart('v', 'V'))
        $l = [version]($Latest.Trim().TrimStart('v', 'V'))
        return ($l -gt $c)
    } catch { return $false }
}

function Get-GuBoardBootHint {
    try {
        $mfg = [string](Get-CimInstance -ClassName Win32_BaseBoard -ErrorAction Stop | Select-Object -First 1 -ExpandProperty Manufacturer)
        $m = $mfg.ToUpperInvariant()
        if ($m -match 'ASUS|ASUSTEK') { return @{ Name = 'ASUS'; Key = 'F8'; Slug = 'asus' } }
        if ($m -match 'MICRO-STAR|\bMSI\b') { return @{ Name = 'MSI'; Key = 'F11'; Slug = 'msi' } }
        if ($m -match 'ASROCK') { return @{ Name = 'ASRock'; Key = 'F11'; Slug = 'asrock' } }
        if ($m -match 'GIGABYTE') { return @{ Name = 'Gigabyte'; Key = 'F12'; Slug = 'gigabyte' } }
        if ($m -match 'LENOVO') { return @{ Name = 'Lenovo'; Key = 'F12'; Slug = 'lenovo' } }
        if ($m -match 'HEWLETT|\bHP\b') { return @{ Name = 'HP'; Key = 'F9'; Slug = 'hp' } }
        if ($m -match 'DELL') { return @{ Name = 'Dell'; Key = 'F12'; Slug = 'dell' } }
    } catch { Write-Verbose "$($_.Exception.Message)" }
    return $null
}

function Get-GuLatestReleaseTag([int]$TimeoutSec = 2) {
    try {
        $req = [Net.WebRequest]::Create('https://api.github.com/repos/BrightRaider/universal-gpu-unlock/releases/latest')
        $req.Timeout = $TimeoutSec * 1000
        $req.ReadWriteTimeout = $TimeoutSec * 1000
        $req.UserAgent = 'UniversalGpuUnlock'
        $req.Accept = 'application/vnd.github+json'
        $resp = $req.GetResponse()
        try {
            $reader = New-Object IO.StreamReader($resp.GetResponseStream())
            try { $json = $reader.ReadToEnd() | ConvertFrom-Json } finally { $reader.Dispose() }
        } finally { $resp.Dispose() }
        if ($json -and $json.tag_name) { return [string]$json.tag_name }
    } catch { Write-Verbose "$($_.Exception.Message)" }
    return $null
}

function Get-GuUsbSticks {
    foreach ($disk in @(Get-Disk -ErrorAction SilentlyContinue | Where-Object BusType -eq 'USB')) {
        foreach ($part in @($disk | Get-Partition -ErrorAction SilentlyContinue | Where-Object DriveLetter)) {
            try { Get-GuUsbTarget ([string]$part.DriveLetter) } catch { Write-Verbose "$($_.Exception.Message)" }
        }
    }
}

# A stick that was prepared by this or an older version.
function Test-GuPreparedStick($Stick) {
    if ($Stick.Volume.FileSystem -ne 'FAT32') { return $false }
    foreach ($file in 'EFI\BOOT\AdaUnlockDxe.efi', 'src\version.h', 'AD102-UNLOCK', 'GPU-UNLOCK') {
        if (Test-Path -LiteralPath ($Stick.Root + $file)) { return $true }
    }
    return $false
}

function Get-GuStickName($Stick) {
    $label = if ($Stick.Volume.FileSystemLabel) { "$($Stick.Volume.FileSystemLabel), " } else { '' }
    '{0} ({1}{2:N0} GB)' -f $Stick.Root.TrimEnd('\'), $label, ($Stick.Volume.Size / 1GB)
}

# What has to happen with the chosen stick: 'copy', 'format', 'same' (setup runs from it) or 'big'.
function Get-GuStickAction($Stick, [string]$RepoRoot) {
    if ($RepoRoot.StartsWith($Stick.Root, [StringComparison]::OrdinalIgnoreCase)) { return 'same' }
    if ($Stick.Volume.FileSystem -eq 'FAT32') { return 'copy' }
    if ($Stick.Partition.Size -gt 32GB) { return 'big' }
    return 'format'
}

if ($LoadOnly) { return }

if ($Say) {
    foreach ($key in ($Say -split ',')) { Write-Host "  $(Get-GuText $key)" }
    exit 0
}

# $Number is explained on the project page, see error_number() in src/win/src/logs.rs.
function Stop-GuSetup([string]$Message, [int]$Code = 1, [string]$Number = '') {
    Write-Host ''
    Write-Host "  $Message" -ForegroundColor $(if ($Code) { 'Red' } else { 'Yellow' })
    if ($Number) { Write-Host "  $(Get-GuText 'help_nr' $Number)" -ForegroundColor Cyan }
    Write-Host ''
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit $Code
}

function Write-GuTitle([string]$Key) {
    Clear-Host
    Write-Host ('=' * 74) -ForegroundColor DarkGray
    Write-Host "  $(Get-GuText $Key (Get-GuVersion $repoRoot))" -ForegroundColor White
    Write-Host ('=' * 74) -ForegroundColor DarkGray
    Write-Host ''
}

$toolsDir = Split-Path -Parent $PSCommandPath
$repoRoot = if ((Split-Path -Leaf $toolsDir) -eq 'tools') { Split-Path -Parent $toolsDir } else { $toolsDir }
$deployModule = @((Join-Path $toolsDir 'Deploy-UsbCommon.ps1'), (Join-Path $repoRoot 'tools\Deploy-UsbCommon.ps1')) |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
. $deployModule
$cli = Join-Path $repoRoot 'bin\gpu-unlock.exe'

if ($Menu) {
    $currentVer = Get-GuVersion $repoRoot
    $latestTag = Get-GuLatestReleaseTag
    $updateNotice = if ($latestTag -and (Test-GuNewerVersion $currentVer $latestTag)) { Get-GuText 'upd_avail' $latestTag } else { $null }
    while ($true) {
        Write-GuTitle 'menu_title'
        if ($updateNotice) {
            Write-Host "  [!] $updateNotice" -ForegroundColor Cyan
            Write-Host ''
        }
        foreach ($n in 1..6) { Write-Host "  [$n] $(Get-GuText "m$n")" }
        Write-Host "  [Q] $(Get-GuText 'mq')"
        Write-Host ''
        Write-Host "  $(Get-GuText 'by_line')" -ForegroundColor DarkGray
        Write-Host ''
        $answer = Read-Host "  $(Get-GuText 'menu_ask')"
        if ($null -eq $answer -or $answer -match '^\s*[qQ]') { exit 10 }
        if ($answer -match '^\s*([1-6])\s*$') { exit (10 + [int]$Matches[1]) }
    }
}

# Only formatting and the RTX 20 setting need administrator rights; updating a stick does not.
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
function Start-GuElevated([string]$Arguments = '') {
    Write-Host "  $(Get-GuText 'admin')" -ForegroundColor Cyan
    try { Start-Process powershell.exe -Verb RunAs -ErrorAction Stop -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" $Arguments" }
    catch { Stop-GuSetup (Get-GuText 'stopped') 0 }
    exit 0
}

if ($SaveLog) {
    Write-GuTitle 'log_title'
    if (-not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') 1 'E15' }
    $folder = Join-Path $repoRoot 'Boot-Logs'
    $arguments = @('logs', 'export', '--dest', $folder)
    if ($isAdmin) { $arguments += '--include-esp' }
    $null = & $cli @arguments 2>&1
    if ($LASTEXITCODE -ne 0) {
        # The logs may be on the Windows boot partition, which only an administrator can read.
        if (-not $isAdmin) { Start-GuElevated '-SaveLog' }
        Stop-GuSetup (Get-GuText 'log_none')
    }
    $info = Get-Content -LiteralPath (Join-Path $folder 'BOOT_LOG_INFO.txt') -ErrorAction SilentlyContinue
    $name = ($info | Where-Object { $_ -match '^LatestFile:\s*(.+)$' } | ForEach-Object { $Matches[1].Trim() } | Select-Object -First 1)
    $path = if ($name) { Join-Path $folder $name } else { $folder }
    Write-Host "  $(Get-GuText 'log_ok')" -ForegroundColor Green
    Write-Host "  $path"
    try {
        $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
        $bundlePath = Join-Path $folder "Support_Bundle_$stamp.zip"
        $filesToZip = @(Get-ChildItem -LiteralPath $folder -File | Where-Object { $_.Extension -in '.TXT', '.txt' } | Select-Object -ExpandProperty FullName)
        if ($filesToZip.Count) {
            Compress-Archive -LiteralPath $filesToZip -DestinationPath $bundlePath -CompressionLevel Optimal -Force -ErrorAction Stop
            Write-Host "  $(Get-GuText 'log_zip' $bundlePath)" -ForegroundColor Green
            $path = $bundlePath
        }
        $ver = Get-GuVersion $repoRoot
        $clipLines = @(
            "Universal GPU Unlock $ver"
            "Latest log: $name"
            "Log bundle: $(Split-Path -Leaf $path)"
        ) -join "`r`n"
        Set-Clipboard -Value $clipLines -ErrorAction Stop
        Write-Host "  $(Get-GuText 'log_clip')" -ForegroundColor Cyan
    } catch { Write-Verbose "$($_.Exception.Message)" }
    Write-Host ''
    Write-Host "  $(Get-GuText 'log_next')" -ForegroundColor Cyan
    if (-not $isAdmin) {
        Start-Process explorer.exe -ArgumentList $(if ($name) { "/select,`"$path`"" } else { "`"$path`"" })
    }
    Write-Host ''
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit 0
}

if ($Update) {
    Write-GuTitle 'upd_title'
} else {
    if (-not $isAdmin) { Start-GuElevated }
    Write-GuTitle 'title'
}
if (-not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') 1 'E15' }

if (-not $Update) {
    # --- Step 1: this PC ---------------------------------------------------------
    Write-Host (Get-GuText 's1') -ForegroundColor Cyan
    $preflight = $null
    try { $preflight = ((& $cli preflight --json) -join "`n") | ConvertFrom-Json } catch { Write-Verbose "$($_.Exception.Message)" }
    if (-not $preflight) { Stop-GuSetup (Get-GuText 'cli_failed') }
    foreach ($finding in @(Get-GuSetupFindings $preflight (Get-GuSupportedGpuIds $repoRoot))) {
        $text = if ($finding.Value) { Get-GuText $finding.Key $finding.Value } else { Get-GuText $finding.Key }
        if ($finding.Level -eq 'ok') { Write-Host "  [OK] $text" -ForegroundColor Green }
        elseif ($finding.Key -eq 'csm_on') { Write-Host "  [X]  $text" -ForegroundColor Red }
        else { Write-Host "  [!]  $text" -ForegroundColor Yellow }
        if ($finding.Key -eq 'gsp' -and (Read-Host "       $(Get-GuText 'gsp_ask')") -notmatch '^\s*[nN]') {
            $null = & $cli tweak gsp enable
            if ($LASTEXITCODE -eq 0) { Write-Host "       $(Get-GuText 'gsp_ok')" -ForegroundColor Green }
            else { Write-Host "       $(Get-GuText 'gsp_bad')" -ForegroundColor Yellow }
        }
    }
}

# --- Without a USB stick: files on the internal partition, menu starts once ---
# Returns the error text, or nothing if it worked.
function Invoke-GuInternalInstall([string]$Mode) {
    $output = @(& $cli install internal $Mode --repo $repoRoot 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -ne 0) { "$(($output | Where-Object { $_ -and $_ -ne 'System.Management.Automation.RemoteException' }) -join ' ') ($LASTEXITCODE)" }
}
if (-not $Update) {
    $internal = Get-GuInternalChoice $preflight (Get-GuSupportedGpuIds $repoRoot)
    if ($internal -eq 'secure_boot') {
        Write-Host "  [!]  $(Get-GuText 'int_sb')" -ForegroundColor Yellow
    } elseif ($internal -eq 'yes') {
        Write-Host ''
        Write-Host (Get-GuText 'how') -ForegroundColor Cyan
        foreach ($n in 1..2) { Write-Host "  [$n] $(Get-GuText "how$n")" }
        do {
            $answer = Read-Host "  $(Get-GuText 'how_ask')"
            if ($null -eq $answer -or $answer -match '^\s*[qQ]') { Stop-GuSetup (Get-GuText 'stopped') 0 }
        } until ($answer -match '^\s*([12])\s*$')
        if ($Matches[1] -eq '1') {
            Write-Host ''
            Write-Host (Get-GuText 'int_s2') -ForegroundColor Cyan
            $problem = Invoke-GuInternalInstall '--dry-run'
            if ($problem -match 'No internal GPU_UNLOCK partition') {
                & (Join-Path $toolsDir 'Create-Unlock-Partition.ps1') -Hidden -FromSetup
                $problem = Invoke-GuInternalInstall '--dry-run'
                if ($problem -match 'No internal GPU_UNLOCK partition') { Stop-GuSetup (Get-GuText 'int_none') 0 }
            } elseif (-not $problem) {
                Write-Host "  $(Get-GuText 'int_have')" -ForegroundColor Green
            }
            if ($problem) { Stop-GuSetup (Get-GuText 'failed' $problem) 1 'E14' }
            Write-Host ''
            Write-Host (Get-GuText 'int_s3') -ForegroundColor Cyan
            $problem = Invoke-GuInternalInstall '--yes'
            if ($problem) { Stop-GuSetup (Get-GuText 'failed' $problem) 1 'E14' }
            Write-Host ''
            Write-Host "  $(Get-GuText 'int_done')" -ForegroundColor Green
            Write-Host ''
            foreach ($key in 'int_n1', 'int_n2', 'n3') { Write-Host "  $(Get-GuText $key)" }
            Write-Host ''
            Write-Host "  $(Get-GuText 'int_wait')"
            $boardHint = Get-GuBoardBootHint
            $bootKey = if ($boardHint) { $boardHint.Key } else { 'F8 / F11 / F12' }
            Write-Host "  $(Get-GuText 'int_back' $bootKey)" -ForegroundColor Yellow
            Write-Host ''
            if ((Read-Host "  $(Get-GuText 'restart_ask')") -match '^\s*[yYjJ]') {
                & "$env:SystemRoot\System32\shutdown.exe" /r /t 3
            }
            exit 0
        }
    }
}

# --- Step 2: the stick -------------------------------------------------------
if (-not $Update) {
    Write-Host ''
    Write-Host (Get-GuText 's2') -ForegroundColor Cyan
}
function Get-GuChoices { @(Get-GuUsbSticks | Where-Object { -not $Update -or (Test-GuPreparedStick $_) }) }
$sticks = @(Get-GuChoices)
while (-not $sticks.Count) {
    $answer = Read-Host "  $(if ($Update) { Get-GuText 'upd_plug' } else { Get-GuText 'plug' })"
    if ($null -eq $answer -or $answer -match '^\s*[qQ]') { Stop-GuSetup (Get-GuText 'stopped') 0 }
    Start-Sleep -Seconds 2
    $sticks = @(Get-GuChoices)
}
$stick = $sticks[0]
if ($sticks.Count -gt 1) {
    for ($i = 0; $i -lt $sticks.Count; $i++) { Write-Host "    [$($i + 1)] $(Get-GuStickName $sticks[$i])" }
    do {
        $answer = (Read-Host "  $(Get-GuText 'pick')").Trim()
        if ($answer -match '^[qQ]') { Stop-GuSetup (Get-GuText 'stopped') 0 }
    } until ($answer -match '^\d{1,2}$' -and [int]$answer -ge 1 -and [int]$answer -le $sticks.Count)
    $stick = $sticks[[int]$answer - 1]
}
$drive = $stick.Root.TrimEnd('\')
Write-Host "  $(Get-GuText 'use' (Get-GuStickName $stick))"
$stickAction = Get-GuStickAction $stick $repoRoot
$selfUpdateStick = ($Update -and $stickAction -eq 'same')
$autoSmartUpdate = ((-not $Update) -and $stickAction -eq 'copy' -and (Test-GuPreparedStick $stick))
if ($autoSmartUpdate) {
    Write-Host "  $(Get-GuText 'stick_upd_auto')" -ForegroundColor Cyan
}
switch ($stickAction) {
    'same' {
        if (-not $selfUpdateStick) { Stop-GuSetup (Get-GuText 'same') }
        Write-Host "  $(Get-GuText 'keep')" -ForegroundColor Green
    }
    'big' {
        if (-not $isAdmin) { Start-GuElevated '' }
        $disk = $null
        $diskParts = @()
        try {
            $disk = Get-Disk -Number $stick.Partition.DiskNumber -ErrorAction Stop
            $diskParts = @(Get-Partition -DiskNumber $disk.Number -ErrorAction Stop | Sort-Object PartitionNumber | ForEach-Object {
                $vol = if ($_.DriveLetter) { Get-Volume -Partition $_ -ErrorAction SilentlyContinue } else { $null }
                [pscustomobject]@{
                    PartitionNumber = $_.PartitionNumber
                    DriveLetter     = $_.DriveLetter
                    Type            = $_.Type
                    Size            = $_.Size
                    FileSystem      = if ($vol) { $vol.FileSystem } else { '' }
                    FileSystemLabel = if ($vol) { $vol.FileSystemLabel } else { '' }
                }
            })
        } catch {
            Stop-GuSetup (Get-GuText 'big_no_disk')
        }
        $partSummary = Get-GuUsbDiskPartitionsSummary $diskParts
        if ($partSummary.DataCount -gt 1) {
            Stop-GuSetup (Get-GuText 'big_multi' @($disk.Number, $partSummary.DataCount, $partSummary.PartitionListText))
        }
        try {
            $plan = Get-GuUsbSplitPlan -Disk $disk -BootSizeMB 1024 -Partitions $diskParts
        } catch {
            Stop-GuSetup (Get-GuText 'failed' $_.Exception.Message) 1 'E14'
        }
        Write-Host "  $(Get-GuText 'big')" -ForegroundColor Yellow
        if ($plan.LooksLikeExternalDrive) {
            Write-Host "  $(Get-GuText 'big_ext_warn' @($plan.DiskNumber, $plan.TotalGB, $plan.MediaType))" -ForegroundColor Red
        }
        Write-Host "  $(Get-GuText 'big_plan' @((Get-GuStickName $stick), $plan.DiskNumber, $plan.PartitionListText, $plan.ApproxDataGB))" -ForegroundColor Red
        Write-Host "  $(Get-GuText 'big_undo')" -ForegroundColor Cyan
        Write-Host ''
        if ((Read-Host "  $(Get-GuText 'big_ask')").Trim() -ne (Get-GuText 'fmt_word')) { Stop-GuSetup (Get-GuText 'stopped') 0 }
        Write-Host "  $(Get-GuText 'big_run')"
        try {
            $freshDisk = Get-Disk -Number $plan.DiskNumber -ErrorAction Stop
            $freshId = if ($freshDisk.UniqueId) { [string]$freshDisk.UniqueId } else { [string]$freshDisk.Path }
            if ($freshId -ne $plan.DiskIdentity -or -not (Test-GuSafeRemovableDisk $freshDisk)) {
                throw 'The USB stick changed.'
            }
            $freshParts = @(Get-Partition -DiskNumber $plan.DiskNumber -ErrorAction Stop)
            $freshSummary = Get-GuUsbDiskPartitionsSummary $freshParts
            if ($freshSummary.DataCount -gt 1) {
                throw "Disk #$($plan.DiskNumber) now has $($freshSummary.DataCount) data partitions ($($freshSummary.PartitionListText))."
            }
            Clear-Disk -Number $plan.DiskNumber -RemoveData -RemoveOEM -Confirm:$false -ErrorAction Stop
            Initialize-Disk -Number $plan.DiskNumber -PartitionStyle $plan.PartitionStyle -ErrorAction Stop
            $bootPart = New-Partition -DiskNumber $plan.DiskNumber -Size ($plan.BootSizeMB * 1MB) -AssignDriveLetter -GptType '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -ErrorAction Stop
            $null = Format-Volume -Partition $bootPart -FileSystem $plan.BootFileSystem -NewFileSystemLabel $plan.BootLabel -Confirm:$false -ErrorAction Stop
            $dataPart = New-Partition -DiskNumber $plan.DiskNumber -UseMaximumSize -AssignDriveLetter -GptType '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -ErrorAction Stop
            $null = Format-Volume -Partition $dataPart -FileSystem $plan.DataFileSystem -NewFileSystemLabel $plan.DataLabel -Confirm:$false -ErrorAction Stop
            $bootLetter = $bootPart.DriveLetter
            if (-not $bootLetter) {
                $bootPart = Get-Partition -DiskNumber $plan.DiskNumber | Where-Object { $_.PartitionNumber -eq $bootPart.PartitionNumber } | Select-Object -First 1
                $bootLetter = $bootPart.DriveLetter
            }
            if (-not $bootLetter) { throw 'Windows did not assign a drive letter to the new boot partition.' }
            $drive = "${bootLetter}:"
            $script:GuSplitCreated = $true
        } catch { Stop-GuSetup (Get-GuText 'failed' $_.Exception.Message) 1 'E14' }
    }
    'copy' { Write-Host "  $(Get-GuText 'keep')" -ForegroundColor Green }
    'format' {
        Write-Host "  $(Get-GuText 'fmt' (Get-GuStickName $stick))" -ForegroundColor Red
        if ((Read-Host "  $(Get-GuText 'fmt_ask')").Trim() -ne (Get-GuText 'fmt_word')) { Stop-GuSetup (Get-GuText 'stopped') 0 }
        Write-Host "  $(Get-GuText 'fmt_run')"
        try {
            $now = Get-GuUsbTarget $drive
            if ($now.Identity -ne $stick.Identity) { throw 'The USB stick changed.' }
            $null = Format-Volume -Partition $now.Partition -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop
        } catch { Stop-GuSetup (Get-GuText 'failed' $_.Exception.Message) 1 'E14' }
    }
}

# --- Step 3: copy ------------------------------------------------------------
Write-Host ''
Write-Host $(if ($Update) { "  $(Get-GuText 'upd_copy')" } else { Get-GuText 's3' }) -ForegroundColor Cyan
$runCli = $cli
$tempCli = $null
try {
    if ($selfUpdateStick) {
        $tempCli = Join-Path $env:TEMP ("gpu-unlock-updater-" + [Guid]::NewGuid().ToString('N') + '.exe')
        Copy-Item -LiteralPath $cli -Destination $tempCli -Force -ErrorAction Stop
        $runCli = $tempCli
    }
    $output = @(& $runCli install usb --drive $drive --repo $repoRoot 2>&1 | ForEach-Object { "$_" })
    $cliExit = $LASTEXITCODE
} catch {
    Stop-GuSetup (Get-GuText 'failed' $_.Exception.Message) 1 'E14'
} finally {
    if ($tempCli -and (Test-Path -LiteralPath $tempCli)) {
        Remove-Item -LiteralPath $tempCli -Force -ErrorAction SilentlyContinue
    }
}
if ($cliExit -ne 0) { Stop-GuSetup (Get-GuText 'failed' (($output | Where-Object { $_ } | Select-Object -Last 3) -join ' ')) 1 'E14' }

Write-Host ''
if ($Update) {
    Write-Host "  $(Get-GuText 'upd_done')" -ForegroundColor Green
    Write-Host ''
    Write-Host "  $(Get-GuText 'upd_auto')" -ForegroundColor Cyan
    Write-Host ''
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit 0
}
Write-Host "  $(Get-GuText 'done')" -ForegroundColor Green
if ($script:GuSplitCreated) {
    Write-Host "  $(Get-GuText 'big_done_tip')" -ForegroundColor Cyan
}
Write-Host ''
$boardHint = Get-GuBoardBootHint
if (Test-GuKeyMissing $preflight) {
    Write-Host "  $(Get-GuText 'sb_guide')" -ForegroundColor Yellow
    Write-Host "  $(Get-GuText 'sb_g1' (Get-GuKeyMenuPath $(if ($boardHint) { $boardHint.Slug })))"
    foreach ($key in 'sb_g2', 'sb_g3') { Write-Host "  $(Get-GuText $key)" }
    Write-Host ''
}
foreach ($key in 'n1', 'n2', 'n3') { Write-Host "  $(Get-GuText $key)" }
Write-Host ''
if ($boardHint) {
    $phoneUrl = "https://brightraider.github.io/universal-gpu-unlock/?lang=$script:GuLang&board=$($boardHint.Slug)"
    Write-Host "  $(Get-GuText 'phone_board' $phoneUrl)" -ForegroundColor Cyan
    Write-Host ''
    Write-Host "  $(Get-GuText 'blue')"
    Write-Host "  $(Get-GuText 'bootkey_detected' @($boardHint.Name, $boardHint.Key))" -ForegroundColor Yellow
} else {
    Write-Host "  $(Get-GuText 'phone')" -ForegroundColor Cyan
    Write-Host ''
    Write-Host "  $(Get-GuText 'blue')"
    Write-Host "  $(Get-GuText 'bootkey')" -ForegroundColor DarkGray
}
if ($preflight.internal_esp.esp_too_small -eq $true -and (Read-Host "  $(Get-GuText 'space_ask')") -match '^\s*[yYjJ]') {
    & (Join-Path $toolsDir 'Create-Unlock-Partition.ps1') -Hidden -FromSetup
    Write-Host ''
}
if ((Read-Host "  $(Get-GuText 'restart_ask')") -match '^\s*[yYjJ]') {
    # /o opens the Windows start menu that can boot from a USB device.
    & "$env:SystemRoot\System32\shutdown.exe" /r /o /t 3
}
exit 0
