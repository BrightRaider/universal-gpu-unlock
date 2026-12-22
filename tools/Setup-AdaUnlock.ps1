<#
.SYNOPSIS
    Sets up Universal GPU Unlock, with or without a USB stick.
.DESCRIPTION
    The start screen of Setup.bat checks this PC and offers one thing to do. Enter sets the unlock
    up without a USB stick: the files go to the small internal GPU_UNLOCK partition, and the boot
    menu installs the automatic unlock once by itself at the next restart. Everything else is
    under M (More). Without a switch, this script prepares a USB stick.
    Texts: English, German and Chinese, chosen by the Windows display language. This file holds
    all setup texts; the other scripts load them from here.
.PARAMETER Menu
    Show the start screen of Setup.bat. The exit code is 10 + the chosen number (10 = quit).
.PARAMETER Go
    Set the unlock up without a USB stick. The start screen has already asked the user.
.PARAMETER Drive
    The drive that gives up 512 MB if the internal partition does not exist yet.
.PARAMETER Bios
    Show how to restart into the BIOS and do it if the user agrees.
.PARAMETER Update
    Update a stick that already contains Universal GPU Unlock.
.PARAMETER Settings
    The page with all switches: pause, hibernate, idle guard, sleep button, RTX 20.
.PARAMETER Check
    Test the speed of the card. Exit code 0 = unlocked, 2 = not sure.
.PARAMETER Dashboard
    Open the Dashboard.
.PARAMETER SaveLog
    Save the boot logs to the folder Boot-Logs and show the newest one.
.PARAMETER Say
    Print these texts and exit.
.PARAMETER LoadOnly
    Load the functions without running the setup.
#>
param([switch]$LoadOnly, [switch]$Menu, [switch]$Go, [ValidatePattern('^([A-Za-z]:?)?$')][string]$Drive = '',
    [switch]$Bios, [switch]$Settings, [switch]$Check, [switch]$Dashboard, [switch]$Update, [switch]$SaveLog, [string[]]$Say)

$GuSetupTexts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - Set up the unlock'
        admin = 'Windows will ask for permission. Please click Yes.'
        s1 = 'Step 1 of 3: Checking your PC'
        int_why = 'You do not need a USB stick. The files go to a small extra partition on this PC.'
        int_n2 = '2. Press I, type INSTALL and press Enter. The PC restarts by itself. Keep it switched on until Windows is up.'
        int_back = 'Does Windows start without the menu? Restart, tap {0} and choose "GPU Unlock Setup". If it is not listed, use a USB stick.'
        s2 = 'Step 2 of 3: Your USB stick'
        s3 = 'Step 3 of 3: Copying the files. Please wait and leave the stick plugged in...'
        gpu_ok = 'Your card works: {0}'
        gpu_no = 'Your card is not supported: {0}. You can still prepare the stick for another PC.'
        gpu_none = 'No NVIDIA card found. You can still prepare the stick for another PC.'
        csm_on = 'Windows runs in the old BIOS mode (CSM). The unlock needs UEFI. Do not simply switch CSM off, because Windows would not start then.'
        sb_on = 'Secure Boot is on. Switch it off in the BIOS, or add my key AdaUnlock_SecureBoot.cer there.'
        bitlocker = 'Your drive is encrypted with BitLocker. Write down your recovery key first: aka.ms/myrecoverykey'
        s0ix = 'This PC uses Modern Standby. If the card is slow after sleep mode, restart the PC.'
        reinstall = 'An older automatic unlock is installed. In the boot menu press R first, restart, then press I.'
        disabled = 'The automatic unlock is installed but switched off. Press I in the boot menu to switch it on again.'
        update = 'The automatic unlock on this PC is older than this version. Press I in the boot menu to update it.'
        esp_small = 'Your built-in boot partition only has {0} MB free. Run Setup.bat [3] before you use automatic unlock [I].'
        dxe_disabled = 'The automatic unlock is paused. Start Setup.bat and press Enter to switch it on again.'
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
        gsp_bad = 'That did not work. Try again later: Setup.bat, then M and 4.'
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
        big_undo = 'You can undo this anytime: Setup.bat, then M and 6. That makes it one full-size exFAT drive again.'
        big_ask = 'Type DELETE to split this stick, or press Enter to cancel'
        big_run = 'Creating 1 GB boot partition and exFAT data partition...'
        big_done_tip = 'Tip: To make this stick one full-size drive again later, start Setup.bat and press M and then 6.'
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
        n3 = '3. In Windows, start Setup.bat. It says if your card is unlocked.'
        phone = 'Open this page on your phone, so you can read along: brightraider.github.io/universal-gpu-unlock'
        blue = 'Shall I restart now? A blue menu appears. Choose "Use a device" and then your USB stick.'
        bootkey = 'If the stick is not listed there: restart and press F8 (ASUS), F11 (MSI, ASRock) or F12 (Gigabyte).'
        restart_ask = 'Save your work first. Restart now? (y/N)'
        bye = 'Press Enter to close this window'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - Setup'
        m1 = 'Set up with a USB stick (also for another PC)'
        m2 = 'Update a stick you already use'
        m3 = 'Make room on this PC  (only if the boot menu asks for it)'
        m4 = 'Settings (pause, hibernate, sleep button)'
        m5 = 'Save a log to ask for help'
        mq = 'Quit'
        menu_ask = 'Press a number and Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - Update your USB stick'
        upd_plug = 'No stick with Universal GPU Unlock found. Plug it in and press Enter (or type Q to stop)'
        upd_copy = 'Copying the files. Please wait and leave the stick plugged in...'
        upd_done = 'DONE. Your USB stick is up to date.'
        upd_auto = 'Do you use the automatic unlock without the stick? Then start Setup again and press Enter.'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - Save a log'
        log_ok = 'DONE. The newest log is saved here:'
        log_next = 'Attach this file to your question: github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = 'No log found. Start the PC once with the unlock and then try again.'
        py_need = 'The Dashboard needs Python, and it was not found on this PC.'
        chk_line = 'The line RESULT above tells you if your card is unlocked.'
        py_get = 'Get it here: https://www.python.org/downloads/ In the installer, tick "Add python.exe to PATH".'
        py_key = 'The unlock itself does not need Python. You can also test the speed without it: press T in the setup.'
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
        p_next1 = '1. Start Setup again and press Enter.'
        p_next2 = '2. Do you use a USB stick? Then start from it, press I and type INSTALL.'
        sb_guide = 'Secure Boot is still on. Switch it off in the BIOS, or keep it on and add my key once:'
        sb_g1 = '1. Restart and open the BIOS (usually Del or F2). Set the Secure Boot mode to "Custom" and open: {0}'
        sb_g2 = '2. Choose "Append", never "Delete" or "Clear". Then pick AdaUnlock_SecureBoot.cer on the USB stick.'
        sb_g3 = '3. Leave the mode on "Custom" and save with F10. Menu names can differ a little on your board.'
        space_ask = 'Do you also want to use the automatic unlock (key I)? Then I can make room for it now. (y/N)'
        m6 = 'Undo the split of a big USB stick'
        help_nr = 'Help for {0}: brightraider.github.io/universal-gpu-unlock#{0}'
        st_title = 'UNIVERSAL GPU UNLOCK {0}'
        st_wait = 'Checking your PC...'
        st_ready = 'ALL READY. Press Enter to set it up. You do not need a USB stick.'
        st_drive = 'Drive {0}: gives up 512 MB for a small extra partition. Your files stay where they are.'
        st_drive_other = 'Rather use another drive? Press M and then 3.'
        st_done = 'ALL DONE. This version is set up.'
        st_on = 'Your card is unlocked at this start.'
        st_check = 'Your card was not unlocked at this start. Restart the PC. If that does not help, press 5 and send me the log.'
        st_update = 'An older version is set up on this PC. Press Enter to change to this version.'
        st_paused = 'The automatic unlock is paused. Press Enter to switch it on again.'
        st_off = 'The automatic unlock is set up, but switched off. Press Enter to switch it on again.'
        st_old = 'This PC has an older unlock that must go first. Press Enter: I remove it and set up the new one.'
        st_problem = 'ONE THING IS STILL MISSING:'
        st_key = 'Secure Boot is on and does not know my key. Switch it off in the BIOS, then start Setup again.'
        st_fast = 'Fast Boot is on in the BIOS and probably skipped the unlock. Switch it off there.'
        st_space = 'No drive in this PC has room for the small extra partition. It needs 1 GB of free space. You can use a USB stick instead.'
        st_other_pc = 'Press Enter to prepare a USB stick for another PC.'
        st_use_stick = 'Press Enter to use a USB stick.'
        st_show = 'Press Enter and I show you how.'
        st_help = 'Press Enter to open the help page.'
        st_close = 'Press Enter to close this window.'
        st_note_fast = 'Fast Boot seems to be on in the BIOS. If the unlock is skipped later, switch it off there.'
        st_keys = '[T] Test the speed   [D] Dashboard   [M] More   [Q] Quit'
        st_keys_upd = '[U] Get the new version {0}'
        st_ask = 'Your choice'
        more_title = 'UNIVERSAL GPU UNLOCK {0} - More'
        more_back = 'Back'
        go_s1 = 'Step 1 of 2: The extra partition on this PC'
        go_s2 = 'Step 2 of 2: Copying the files. Please wait...'
        go_gsp = 'RTX 20 cards need one extra Windows setting. I have set it.'
        go_removed = 'The older unlock is removed.'
        go_unpaused = 'DONE. The automatic unlock is on again from the next start.'
        go_changed = 'The drives of this PC have changed. Please start Setup again.'
        go_no_shrink = 'Drive {0} cannot give up 512 MB. Start Setup again, press M and then 3 to choose another drive, or use a USB stick.'
        go_done = 'DONE. The rest happens by itself at the next restart.'
        go_n1 = '1. The PC restarts and shows the unlock menu for 10 seconds. You do not have to press anything.'
        go_n2 = '2. It sets itself up and restarts once more. Keep the PC switched on until Windows is up.'
        go_n3 = '3. After you sign in, a window tells you whether your card is unlocked.'
        go_window = 'After the next start a window tells you whether your card is unlocked.'
        bios_title = 'UNIVERSAL GPU UNLOCK {0} - Into the BIOS'
        bios_key1 = '1. In the BIOS, look for: {0}'
        bios_key2 = '2. Set Secure Boot to "Disabled". Some ASUS boards call it "OS Type" and "Other OS".'
        bios_key3 = 'Do you need Secure Boot, for example for a game? Then press M and 1 in Setup. There I show you how to add my key.'
        bios_fast1 = '1. In the BIOS, look for "Fast Boot". It is usually on the page "Boot".'
        bios_fast2 = '2. Set it to "Disabled".'
        bios_save = '3. Press F10 to save. The PC then starts Windows.'
        bios_again = '4. Start Setup.bat again.'
        bios_any = 'The PC restarts straight into the BIOS. With F10 you save and leave it, with Esc you leave it without changes.'
        bios_phone = 'Scan this with your phone, so you can read along:'
        bios_ask = 'Save your work first. Restart into the BIOS now? (y/N)'
        bios_bad = 'This PC cannot open the BIOS by itself. Restart it and tap Del or F2.'
        m7 = 'Undo everything'
        m8 = 'Restart into the BIOS'
        new_title = 'UNIVERSAL GPU UNLOCK {0} - Get the new version'
        new_none = 'You already have the newest version.'
        new_load = 'Downloading version {0} from GitHub ({1} MB). Please wait...'
        new_check = 'Checking the download...'
        new_self = 'Nothing was changed. You can also download it yourself: github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        new_done = 'DONE. The new version is in {0}. Its setup opens now.'
        undo_title = 'UNIVERSAL GPU UNLOCK - Undo everything'
        undo_what = 'This is what I will do:'
        undo_unlock = 'Remove the automatic unlock from this PC.'
        undo_windows = 'Reset the Windows settings that this tool has changed.'
        undo_part = 'Delete the extra partition GPU_UNLOCK ({0} MB) with its logs.'
        undo_grow = 'Give its space back to drive {0}:'
        undo_free = 'Its space stays free. You can use it in Windows Disk Management.'
        undo_many = 'There is more than one extra partition, so I delete none of them. You can do that in Windows Disk Management.'
        undo_strange = 'The extra partition looks different than expected, so I do not delete it.'
        undo_foreign = 'There are other files on the extra partition, so I do not delete it.'
        undo_files = 'Your own files stay. USB sticks stay as they are.'
        undo_ask = 'Type DELETE and press Enter to continue. Anything else stops'
        undo_ok1 = 'The automatic unlock is removed.'
        undo_ok2 = 'The extra partition is deleted.'
        undo_ok3 = 'Drive {0}: has its space back.'
        undo_done = 'DONE. After the next restart your card is as it was before.'
        undo_key = 'Did you add my key in the BIOS or change Secure Boot or Fast Boot there? Only you can change that back.'
        chk_title = 'UNIVERSAL GPU UNLOCK {0} - Speed test'
        chk_wait = 'This takes a few seconds. Please close games and AI programs first.'
        back = 'Press Enter to go back'
        set_title = 'UNIVERSAL GPU UNLOCK {0} - Settings'
        set_ask = 'Press a number to switch, or Enter to close'
        set_on = 'ON'
        set_off = 'OFF'
        set_paused = 'PAUSED'
        set_none = 'NOT SET UP'
        set_unlock = 'Automatic unlock'
        set_unlock_d = 'Paused, your card starts as from the factory. Everything stays installed.'
        set_hib = 'Hibernate button on the desktop'
        set_hib_d = 'Hibernation needs no power, and your card stays unlocked.'
        set_guard = 'Keep the card awake'
        set_guard_d = 'For laptops, if the unlock is lost while the card is idle. On battery this costs runtime.'
        set_sleep = 'Hide Sleep in the Start menu'
        set_sleep_d = 'So that you do not lose the unlock by accident if you start with U.'
        set_gsp = 'Setting for RTX 20 cards (GSP)'
        set_gsp_d = 'RTX 20 cards need it for the unlock.'
        set_restart = 'DONE. This counts from the next start.'
        set_signout = 'DONE. You see it after you sign out and in again.'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - Unlock einrichten'
        admin = 'Windows fragt gleich nach einer Erlaubnis. Klicke bitte auf Ja.'
        s1 = 'Schritt 1 von 3: Dein PC wird geprüft'
        int_why = 'Du brauchst keinen USB-Stick. Die Dateien kommen auf eine kleine Extra-Partition auf diesem PC.'
        int_n2 = '2. Drücke I, tippe INSTALL und drücke Enter. Der PC startet von selbst neu. Lass ihn an, bis Windows da ist.'
        int_back = 'Windows startet ohne das Menü? Starte neu, drücke mehrmals {0} und wähle "GPU Unlock Setup". Steht es dort nicht, nimm einen USB-Stick.'
        s2 = 'Schritt 2 von 3: Dein USB-Stick'
        s3 = 'Schritt 3 von 3: Dateien werden kopiert. Bitte warten und den Stick stecken lassen...'
        gpu_ok = 'Mit deiner Karte klappt es: {0}'
        gpu_no = 'Deine Karte wird nicht unterstützt: {0}. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        gpu_none = 'Keine NVIDIA-Karte gefunden. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        csm_on = 'Windows läuft im alten BIOS-Modus (CSM). Die Entsperrung braucht UEFI. Schalte CSM nicht einfach aus, denn dann startet Windows nicht mehr.'
        sb_on = 'Secure Boot ist an. Schalte es im BIOS aus oder füge dort meinen Schlüssel AdaUnlock_SecureBoot.cer hinzu.'
        bitlocker = 'Deine Festplatte ist mit BitLocker verschlüsselt. Schreib dir vorher den Schlüssel auf: aka.ms/myrecoverykey'
        s0ix = 'Dieser PC nutzt Modern Standby. Ist die Karte nach dem Standby langsam, starte den PC neu.'
        reinstall = 'Eine ältere automatische Entsperrung ist installiert. Drücke im Boot-Menü erst R, starte neu und drücke dann I.'
        disabled = 'Die automatische Entsperrung ist installiert, aber ausgeschaltet. Mit I im Boot-Menü schaltest du sie wieder ein.'
        update = 'Die automatische Entsperrung auf diesem PC ist älter als diese Version. Mit I im Boot-Menü aktualisierst du sie.'
        esp_small = 'Deine interne Startpartition hat nur {0} MB frei. Starte erst Setup.bat [3], bevor du [I] nutzt.'
        dxe_disabled = 'Die automatische Entsperrung macht Pause. Starte Setup.bat und drücke Enter, um sie wieder einzuschalten.'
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
        gsp_bad = 'Das hat nicht geklappt. Versuche es später noch einmal: Setup.bat, dann M und 4.'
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
        big_undo = 'Du kannst das jederzeit wieder rückgängig machen: Setup.bat, dann M und 6. Dann ist es wieder ein einziges volles exFAT-Laufwerk.'
        big_ask = 'Tippe LÖSCHEN zum Aufteilen oder drücke Enter zum Abbrechen'
        big_run = 'Erstelle 1-GB-Boot-Partition und exFAT-Datenpartition...'
        big_done_tip = 'Tipp: Soll der Stick später wieder ein einziges volles Laufwerk sein, starte Setup.bat und drücke M und dann 6.'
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
        n3 = '3. Starte in Windows Setup.bat. Dort steht, ob deine Karte entsperrt ist.'
        phone = 'Öffne diese Seite auf dem Handy, dann kannst du mitlesen: brightraider.github.io/universal-gpu-unlock'
        blue = 'Soll ich jetzt neu starten? Es erscheint ein blaues Menü. Wähle "Ein Gerät verwenden" und dann deinen USB-Stick.'
        bootkey = 'Steht der Stick dort nicht: Starte neu und drücke F8 (ASUS), F11 (MSI, ASRock) oder F12 (Gigabyte).'
        restart_ask = 'Speichere vorher deine Arbeit. Jetzt neu starten? (j/N)'
        bye = 'Drücke Enter, um das Fenster zu schließen'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - Setup'
        m1 = 'Mit einem USB-Stick einrichten (auch für einen anderen PC)'
        m2 = 'Vorhandenen Stick aktualisieren'
        m3 = 'Platz auf dem PC schaffen  (nur wenn das Boot-Menü danach fragt)'
        m4 = 'Einstellungen (Pause, Ruhezustand, Standby-Knopf)'
        m5 = 'Log speichern, um Hilfe zu bekommen'
        mq = 'Beenden'
        menu_ask = 'Drücke eine Nummer und Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - USB-Stick aktualisieren'
        upd_plug = 'Kein Stick mit Universal GPU Unlock gefunden. Stecke ihn ein und drücke Enter (oder tippe Q zum Beenden)'
        upd_copy = 'Dateien werden kopiert. Bitte warten und den Stick stecken lassen...'
        upd_done = 'FERTIG. Dein USB-Stick ist auf dem neuesten Stand.'
        upd_auto = 'Nutzt du die automatische Entsperrung ohne Stick? Dann starte das Setup noch einmal und drücke Enter.'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - Log speichern'
        log_ok = 'FERTIG. Das neueste Log liegt hier:'
        log_next = 'Hänge diese Datei an deine Frage an: github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = 'Kein Log gefunden. Starte den PC einmal mit der Entsperrung und versuche es dann noch einmal.'
        py_need = 'Das Dashboard braucht Python, und das wurde auf diesem PC nicht gefunden.'
        chk_line = 'Die Zeile RESULT oben sagt dir, ob deine Karte entsperrt ist.'
        py_get = 'Hier bekommst du es: https://www.python.org/downloads/ Setze im Installer den Haken bei "Add python.exe to PATH".'
        py_key = 'Für die Entsperrung selbst brauchst du kein Python. Auch das Tempo kannst du ohne messen: Drücke im Setup T.'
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
        p_next1 = '1. Starte das Setup noch einmal und drücke Enter.'
        p_next2 = '2. Nutzt du einen USB-Stick? Dann starte von ihm, drücke I und tippe INSTALL.'
        sb_guide = 'Secure Boot ist noch an. Schalte es im BIOS aus, oder lass es an und füge einmal meinen Schlüssel hinzu:'
        sb_g1 = '1. Starte neu und öffne das BIOS (meist Entf oder F2). Stelle den Secure-Boot-Modus auf „Custom“ und öffne: {0}'
        sb_g2 = '2. Wähle „Append“, nie „Delete“ oder „Clear“. Nimm dann AdaUnlock_SecureBoot.cer auf dem USB-Stick.'
        sb_g3 = '3. Lass den Modus auf „Custom“ und speichere mit F10. Die Menünamen können auf deinem Board etwas anders sein.'
        space_ask = 'Möchtest du auch das automatische Entsperren (Taste I) nutzen? Dann schaffe ich jetzt Platz dafür. (j/N)'
        m6 = 'Großen USB-Stick wieder zusammenfügen'
        help_nr = 'Hilfe zu {0}: brightraider.github.io/universal-gpu-unlock#{0}'
        st_title = 'UNIVERSAL GPU UNLOCK {0}'
        st_wait = 'Ich prüfe kurz deinen PC...'
        st_ready = 'ALLES BEREIT. Drücke Enter zum Einrichten. Du brauchst keinen USB-Stick.'
        st_drive = 'Laufwerk {0}: gibt 512 MB für eine kleine Extra-Partition ab. Deine Dateien bleiben, wo sie sind.'
        st_drive_other = 'Lieber ein anderes Laufwerk? Drücke M und dann 3.'
        st_done = 'ALLES FERTIG. Diese Version ist eingerichtet.'
        st_on = 'Deine Karte ist bei diesem Start entsperrt.'
        st_check = 'Deine Karte wurde bei diesem Start nicht entsperrt. Starte den PC neu. Hilft das nicht, drücke 5 und schick mir das Log.'
        st_update = 'Auf diesem PC ist eine ältere Version eingerichtet. Drücke Enter, um auf diese Version zu wechseln.'
        st_paused = 'Die automatische Entsperrung ist pausiert. Drücke Enter, um sie wieder einzuschalten.'
        st_off = 'Die automatische Entsperrung ist eingerichtet, aber ausgeschaltet. Drücke Enter, um sie wieder einzuschalten.'
        st_old = 'Auf diesem PC ist eine ältere Entsperrung, die zuerst weg muss. Drücke Enter: Ich entferne sie und richte die neue ein.'
        st_problem = 'EINE SACHE FEHLT NOCH:'
        st_key = 'Secure Boot ist an und kennt meinen Schlüssel nicht. Schalte es im BIOS aus und starte dann das Setup noch einmal.'
        st_fast = 'Fast Boot ist im BIOS an und hat die Entsperrung vermutlich übersprungen. Schalte es dort aus.'
        st_space = 'Auf keinem Laufwerk ist Platz für die kleine Extra-Partition. Sie braucht 1 GB freien Platz. Du kannst stattdessen einen USB-Stick nehmen.'
        st_other_pc = 'Drücke Enter, um einen USB-Stick für einen anderen PC vorzubereiten.'
        st_use_stick = 'Drücke Enter, um einen USB-Stick zu nehmen.'
        st_show = 'Drücke Enter, dann zeige ich dir, wie es geht.'
        st_help = 'Drücke Enter, um die Hilfeseite zu öffnen.'
        st_close = 'Drücke Enter, um das Fenster zu schließen.'
        st_note_fast = 'Fast Boot ist im BIOS anscheinend an. Wird die Entsperrung später übersprungen, schalte es dort aus.'
        st_keys = '[T] Tempo messen   [D] Dashboard   [M] Mehr   [Q] Beenden'
        st_keys_upd = '[U] Neue Version {0} holen'
        st_ask = 'Deine Wahl'
        more_title = 'UNIVERSAL GPU UNLOCK {0} - Mehr'
        more_back = 'Zurück'
        go_s1 = 'Schritt 1 von 2: Die Extra-Partition auf diesem PC'
        go_s2 = 'Schritt 2 von 2: Dateien werden kopiert. Bitte warten...'
        go_gsp = 'RTX-20-Karten brauchen eine zusätzliche Windows-Einstellung. Ich habe sie gesetzt.'
        go_removed = 'Die ältere Entsperrung ist entfernt.'
        go_unpaused = 'FERTIG. Die automatische Entsperrung ist ab dem nächsten Start wieder an.'
        go_changed = 'Die Laufwerke dieses PCs haben sich geändert. Bitte starte das Setup noch einmal.'
        go_no_shrink = 'Laufwerk {0} kann keine 512 MB abgeben. Starte das Setup noch einmal, drücke M und dann 3 für ein anderes Laufwerk, oder nimm einen USB-Stick.'
        go_done = 'FERTIG. Der Rest passiert beim nächsten Neustart von selbst.'
        go_n1 = '1. Der PC startet neu und zeigt 10 Sekunden lang das Unlock-Menü. Du musst nichts drücken.'
        go_n2 = '2. Es richtet sich ein und startet noch einmal neu. Lass den PC an, bis Windows da ist.'
        go_n3 = '3. Nach dem Anmelden sagt dir ein Fenster, ob deine Karte entsperrt ist.'
        go_window = 'Nach dem nächsten Start sagt dir ein Fenster, ob deine Karte entsperrt ist.'
        bios_title = 'UNIVERSAL GPU UNLOCK {0} - Ins BIOS'
        bios_key1 = '1. Suche im BIOS nach: {0}'
        bios_key2 = '2. Stelle Secure Boot auf "Disabled". Bei manchen ASUS-Boards heißt es "OS Type" und "Other OS".'
        bios_key3 = 'Brauchst du Secure Boot, zum Beispiel für ein Spiel? Dann drücke im Setup M und 1. Dort zeige ich dir, wie du meinen Schlüssel hinzufügst.'
        bios_fast1 = '1. Suche im BIOS nach "Fast Boot". Meistens steht es auf der Seite "Boot".'
        bios_fast2 = '2. Stelle es auf "Disabled".'
        bios_save = '3. Speichere mit F10. Danach startet Windows.'
        bios_again = '4. Starte Setup.bat noch einmal.'
        bios_any = 'Der PC startet direkt ins BIOS. Mit F10 speicherst du und verlässt es, mit Esc verlässt du es ohne Änderung.'
        bios_phone = 'Scanne das mit dem Handy, dann kannst du mitlesen:'
        bios_ask = 'Speichere zuerst deine Arbeit. Jetzt ins BIOS neu starten? (j/N)'
        bios_bad = 'Dieser PC kann das BIOS nicht von selbst öffnen. Starte ihn neu und drücke mehrmals Entf oder F2.'
        m7 = 'Alles rückgängig machen'
        m8 = 'Ins BIOS neu starten'
        new_title = 'UNIVERSAL GPU UNLOCK {0} - Neue Version holen'
        new_none = 'Du hast schon die neueste Version.'
        new_load = 'Version {0} wird von GitHub geladen ({1} MB). Bitte warten...'
        new_check = 'Ich prüfe den Download...'
        new_self = 'Es wurde nichts verändert. Du kannst sie auch selbst laden: github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        new_done = 'FERTIG. Die neue Version liegt in {0}. Ihr Setup öffnet sich jetzt.'
        undo_title = 'UNIVERSAL GPU UNLOCK - Alles rückgängig machen'
        undo_what = 'Das mache ich:'
        undo_unlock = 'Die automatische Entsperrung von diesem PC entfernen.'
        undo_windows = 'Die Windows-Einstellungen zurücksetzen, die dieses Programm geändert hat.'
        undo_part = 'Die Extra-Partition GPU_UNLOCK ({0} MB) mit ihren Logs löschen.'
        undo_grow = 'Ihren Platz an Laufwerk {0}: zurückgeben.'
        undo_free = 'Ihr Platz bleibt frei. Du kannst ihn in der Windows-Datenträgerverwaltung nutzen.'
        undo_many = 'Es gibt mehr als eine Extra-Partition, deshalb lösche ich keine. Das geht in der Windows-Datenträgerverwaltung.'
        undo_strange = 'Die Extra-Partition sieht anders aus als erwartet, deshalb lösche ich sie nicht.'
        undo_foreign = 'Auf der Extra-Partition liegen noch andere Dateien, deshalb lösche ich sie nicht.'
        undo_files = 'Deine eigenen Dateien bleiben. USB-Sticks bleiben, wie sie sind.'
        undo_ask = 'Tippe LÖSCHEN und drücke Enter, um weiterzumachen. Alles andere bricht ab'
        undo_ok1 = 'Die automatische Entsperrung ist entfernt.'
        undo_ok2 = 'Die Extra-Partition ist gelöscht.'
        undo_ok3 = 'Laufwerk {0}: hat seinen Platz zurück.'
        undo_done = 'FERTIG. Nach dem nächsten Neustart ist deine Karte wieder wie vorher.'
        undo_key = 'Hast du im BIOS meinen Schlüssel hinzugefügt oder Secure Boot oder Fast Boot geändert? Das kannst nur du dort zurückstellen.'
        chk_title = 'UNIVERSAL GPU UNLOCK {0} - Tempo messen'
        chk_wait = 'Das dauert ein paar Sekunden. Schließe bitte vorher Spiele und KI-Programme.'
        back = 'Drücke Enter, um zurückzugehen'
        set_title = 'UNIVERSAL GPU UNLOCK {0} - Einstellungen'
        set_ask = 'Drücke eine Nummer zum Umschalten oder Enter zum Schließen'
        set_on = 'AN'
        set_off = 'AUS'
        set_paused = 'PAUSE'
        set_none = 'NICHT EINGERICHTET'
        set_unlock = 'Automatische Entsperrung'
        set_unlock_d = 'In der Pause startet deine Karte wie ab Werk. Eingerichtet bleibt alles.'
        set_hib = 'Knopf für den Ruhezustand auf dem Desktop'
        set_hib_d = 'Der Ruhezustand braucht keinen Strom, und deine Karte bleibt entsperrt.'
        set_guard = 'Karte wach halten'
        set_guard_d = 'Für Laptops, wenn die Entsperrung im Leerlauf verloren geht. Im Akkubetrieb kostet das Laufzeit.'
        set_sleep = 'Standby im Startmenü verstecken'
        set_sleep_d = 'Damit du die Entsperrung nicht aus Versehen verlierst, wenn du mit U startest.'
        set_gsp = 'Einstellung für RTX-20-Karten (GSP)'
        set_gsp_d = 'RTX-20-Karten brauchen sie für die Entsperrung.'
        set_restart = 'FERTIG. Das gilt ab dem nächsten Start.'
        set_signout = 'FERTIG. Du siehst es, wenn du dich ab- und wieder anmeldest.'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - 设置解锁'
        admin = 'Windows 会请求权限，请点击“是”。'
        s1 = '第 1 步（共 3 步）：检查电脑'
        int_why = '不需要 U 盘。文件会放到这台电脑上的一个小型额外分区。'
        int_n2 = '2. 按 I，输入 INSTALL，然后按 Enter。电脑会自动重启。请保持开机直到进入 Windows。'
        int_back = 'Windows 直接启动，没有出现菜单？请重启并连续按 {0}，选择 "GPU Unlock Setup"。如果没有这一项，请使用 U 盘。'
        s2 = '第 2 步（共 3 步）：选择 U 盘'
        s3 = '第 3 步（共 3 步）：正在复制文件，请稍候，不要拔出 U 盘...'
        gpu_ok = '你的显卡支持：{0}'
        gpu_no = '你的显卡不支持：{0}。仍可为其他电脑准备 U 盘。'
        gpu_none = '未找到 NVIDIA 显卡。仍可为其他电脑准备 U 盘。'
        csm_on = 'Windows 正在旧的 BIOS 模式（CSM）下运行，而解锁需要 UEFI。请不要直接关闭 CSM，否则 Windows 将无法启动。'
        sb_on = 'Secure Boot 已开启。请在 BIOS 中关闭，或添加我的密钥 AdaUnlock_SecureBoot.cer。'
        bitlocker = '硬盘已用 BitLocker 加密。请先记下恢复密钥：aka.ms/myrecoverykey'
        s0ix = '此电脑使用现代待机。如果睡眠后显卡变慢，请重启电脑。'
        reinstall = '已安装旧版自动解锁。请在启动菜单中先按 R，重启后再按 I。'
        disabled = '自动解锁已安装但未启用。在启动菜单中按 I 可重新启用。'
        update = '此电脑上的自动解锁版本较旧。在启动菜单中按 I 可更新。'
        esp_small = '内置启动分区仅剩 {0} MB。使用自动解锁 [I] 前请先运行 Setup.bat [3]。'
        dxe_disabled = '自动解锁已暂停。请运行 Setup.bat 并按 Enter 重新开启。'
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
        gsp_bad = '没有成功。请稍后再试：运行 Setup.bat，按 M，再按 4。'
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
        big_undo = '随时可以恢复原状：运行 Setup.bat，按 M，再按 6，即可还原为单个完整容量的 exFAT 分区。'
        big_ask = '输入 DELETE 开始拆分，或直接按 Enter 取消'
        big_run = '正在创建 1 GB 启动分区和 exFAT 数据分区...'
        big_done_tip = '提示：以后如需将 U 盘恢复为完整单个分区，请运行 Setup.bat，按 M，再按 6。'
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
        n3 = '3. 在 Windows 中运行 Setup.bat，它会告诉你显卡是否已解锁。'
        phone = '用手机打开此页面，方便对照步骤：brightraider.github.io/universal-gpu-unlock'
        blue = '现在重启吗？会出现蓝色菜单，请选择“使用设备”，然后选择你的 U 盘。'
        bootkey = '如果没有列出 U 盘：重启并按 F8（华硕）、F11（微星、华擎）或 F12（技嘉）。'
        restart_ask = '请先保存工作。现在重启吗？(y/N)'
        bye = '按 Enter 关闭窗口'
        menu_title = 'UNIVERSAL GPU UNLOCK {0} - 安装程序'
        m1 = '使用 U 盘设置（也适用于其他电脑）'
        m2 = '更新已有的 U 盘'
        m3 = '在电脑上腾出空间（仅在启动菜单提示时需要）'
        m4 = '设置（暂停、休眠、睡眠按钮）'
        m5 = '保存日志以便求助'
        mq = '退出'
        menu_ask = '输入数字并按 Enter'
        upd_title = 'UNIVERSAL GPU UNLOCK {0} - 更新 U 盘'
        upd_plug = '未找到装有 Universal GPU Unlock 的 U 盘。请插入后按 Enter（输入 Q 退出）'
        upd_copy = '正在复制文件。请稍候，不要拔出 U 盘...'
        upd_done = '完成。你的 U 盘已是最新版本。'
        upd_auto = '如果你使用免 U 盘自动解锁：请重新运行设置并按 Enter。'
        log_title = 'UNIVERSAL GPU UNLOCK {0} - 保存日志'
        log_ok = '完成。最新的日志保存在：'
        log_next = '提问时请附上这个文件：github.com/BrightRaider/universal-gpu-unlock/issues'
        log_none = '未找到日志。请先使用解锁功能启动一次电脑，然后重试。'
        py_need = '控制面板需要 Python，但这台电脑上没有找到。'
        chk_line = '上面的 RESULT 一行会告诉你显卡是否已解锁。'
        py_get = '下载地址：https://www.python.org/downloads/ 安装时请勾选 "Add python.exe to PATH"。'
        py_key = '解锁本身不需要 Python。没有它也可以测速：在 Setup 中按 T。'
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
        p_next1 = '1. 重新运行设置并按 Enter。'
        p_next2 = '2. 使用 U 盘？请从 U 盘启动，按 I 并输入 INSTALL。'
        sb_guide = 'Secure Boot 仍处于开启状态。请在 BIOS 中关闭它，或保持开启并添加一次我的密钥：'
        sb_g1 = '1. 重启并进入 BIOS（通常按 Del 或 F2）。将 Secure Boot 模式设为“Custom”，然后打开：{0}'
        sb_g2 = '2. 选择“Append”，不要选“Delete”或“Clear”。然后选择 U 盘上的 AdaUnlock_SecureBoot.cer。'
        sb_g3 = '3. 模式保持为“Custom”，按 F10 保存。不同主板的菜单名称可能略有不同。'
        space_ask = '还想使用自动解锁（按键 I）吗？我可以现在为它腾出空间。(y/N)'
        m6 = '将分区过的大容量 U 盘恢复为一个分区'
        help_nr = '{0} 的帮助：brightraider.github.io/universal-gpu-unlock#{0}'
        st_title = 'UNIVERSAL GPU UNLOCK {0}'
        st_wait = '正在检查你的电脑...'
        st_ready = '一切就绪。按 Enter 开始设置，不需要 U 盘。'
        st_drive = '驱动器 {0}: 会让出 512 MB，用于一个小型额外分区。你的文件不受影响。'
        st_drive_other = '想用其他驱动器？先按 M，再按 3。'
        st_done = '全部完成。此版本已设置好。'
        st_on = '这次启动时你的显卡已解锁。'
        st_check = '这次启动时你的显卡没有解锁。请重启电脑。如果仍然不行，请按 5 并把日志发给我。'
        st_update = '这台电脑上设置的是旧版本。按 Enter 换成此版本。'
        st_paused = '自动解锁已暂停。按 Enter 重新开启。'
        st_off = '自动解锁已设置，但处于关闭状态。按 Enter 重新开启。'
        st_old = '这台电脑上有旧版解锁，需要先移除。按 Enter，我会移除它并设置新版本。'
        st_problem = '还差一件事：'
        st_key = '安全启动（Secure Boot）已开启，但不认识我的密钥。请在 BIOS 中关闭它，然后重新运行设置。'
        st_fast = 'BIOS 中的 Fast Boot 已开启，可能跳过了解锁。请在 BIOS 中关闭它。'
        st_space = '没有驱动器能容纳这个小型额外分区，它需要 1 GB 可用空间。你可以改用 U 盘。'
        st_other_pc = '按 Enter 为其他电脑制作 U 盘。'
        st_use_stick = '按 Enter 使用 U 盘。'
        st_show = '按 Enter，我会告诉你怎么做。'
        st_help = '按 Enter 打开帮助页面。'
        st_close = '按 Enter 关闭此窗口。'
        st_note_fast = 'BIOS 中的 Fast Boot 似乎已开启。如果以后解锁被跳过，请在 BIOS 中关闭它。'
        st_keys = '[T] 测速   [D] 仪表板   [M] 更多   [Q] 退出'
        st_keys_upd = '[U] 获取新版本 {0}'
        st_ask = '你的选择'
        more_title = 'UNIVERSAL GPU UNLOCK {0} - 更多'
        more_back = '返回'
        go_s1 = '第 1 步（共 2 步）：这台电脑上的额外分区'
        go_s2 = '第 2 步（共 2 步）：正在复制文件，请稍候...'
        go_gsp = 'RTX 20 显卡需要一项额外的 Windows 设置，我已经设置好了。'
        go_removed = '旧版解锁已移除。'
        go_unpaused = '完成。从下次启动起，自动解锁会重新开启。'
        go_changed = '这台电脑的驱动器发生了变化，请重新运行设置。'
        go_no_shrink = '驱动器 {0} 无法让出 512 MB。请重新运行设置，先按 M 再按 3 选择其他驱动器，或使用 U 盘。'
        go_done = '完成。其余步骤会在下次重启时自动进行。'
        go_n1 = '1. 电脑重启后会显示解锁菜单 10 秒，你不需要按任何键。'
        go_n2 = '2. 它会自动完成设置并再重启一次。请保持开机直到进入 Windows。'
        go_n3 = '3. 登录后会有一个窗口告诉你显卡是否已解锁。'
        go_window = '下次启动后，会有一个窗口告诉你显卡是否已解锁。'
        bios_title = 'UNIVERSAL GPU UNLOCK {0} - 进入 BIOS'
        bios_key1 = '1. 在 BIOS 中找到：{0}'
        bios_key2 = '2. 将 Secure Boot 设为 "Disabled"。部分华硕主板上叫 "OS Type"，请选 "Other OS"。'
        bios_key3 = '需要保留安全启动（例如玩某些游戏）？请在设置中先按 M，再按 1，我会告诉你如何添加我的密钥。'
        bios_fast1 = '1. 在 BIOS 中找到 "Fast Boot"，通常在 "Boot" 页面。'
        bios_fast2 = '2. 将它设为 "Disabled"。'
        bios_save = '3. 按 F10 保存，之后会启动 Windows。'
        bios_again = '4. 重新运行 Setup.bat。'
        bios_any = '电脑会直接重启进入 BIOS。按 F10 保存并退出，按 Esc 不保存退出。'
        bios_phone = '用手机扫描二维码，可以边看边操作：'
        bios_ask = '请先保存你的工作。现在重启进入 BIOS 吗？(y/N)'
        bios_bad = '这台电脑无法自动打开 BIOS。请重启并连续按 Del 或 F2。'
        m7 = '全部撤销'
        m8 = '重启进入 BIOS'
        new_title = 'UNIVERSAL GPU UNLOCK {0} - 获取新版本'
        new_none = '你已经是最新版本。'
        new_load = '正在从 GitHub 下载版本 {0}（{1} MB），请稍候...'
        new_check = '正在检查下载的文件...'
        new_self = '没有任何改变。你也可以自己下载：github.com/BrightRaider/universal-gpu-unlock/releases/latest'
        new_done = '完成。新版本位于 {0}，它的设置程序现在会打开。'
        undo_title = 'UNIVERSAL GPU UNLOCK - 全部撤销'
        undo_what = '我会这样做：'
        undo_unlock = '从这台电脑移除自动解锁。'
        undo_windows = '恢复此工具更改过的 Windows 设置。'
        undo_part = '删除额外分区 GPU_UNLOCK（{0} MB）及其中的日志。'
        undo_grow = '把空间还给驱动器 {0}:'
        undo_free = '这部分空间会保持空闲，你可以在 Windows 磁盘管理中使用它。'
        undo_many = '额外分区不止一个，因此我一个也不删除。你可以在 Windows 磁盘管理中处理。'
        undo_strange = '额外分区与预期不符，因此我不会删除它。'
        undo_foreign = '额外分区上还有其他文件，因此我不会删除它。'
        undo_files = '你自己的文件会保留，U 盘也保持不变。'
        undo_ask = '输入 DELETE 并按 Enter 继续，输入其他内容则取消'
        undo_ok1 = '自动解锁已移除。'
        undo_ok2 = '额外分区已删除。'
        undo_ok3 = '驱动器 {0}: 已收回空间。'
        undo_done = '完成。下次重启后，你的显卡会恢复原状。'
        undo_key = '你是否在 BIOS 中添加过我的密钥，或更改过安全启动或 Fast Boot？这些只能由你在 BIOS 中改回。'
        chk_title = 'UNIVERSAL GPU UNLOCK {0} - 测速'
        chk_wait = '需要几秒钟。请先关闭游戏和 AI 程序。'
        back = '按 Enter 返回'
        set_title = 'UNIVERSAL GPU UNLOCK {0} - 设置'
        set_ask = '按数字切换，按 Enter 关闭'
        set_on = '开'
        set_off = '关'
        set_paused = '已暂停'
        set_none = '未安装'
        set_unlock = '自动解锁'
        set_unlock_d = '暂停时，显卡启动后与出厂状态相同。已安装的内容不变。'
        set_hib = '桌面休眠按钮'
        set_hib_d = '休眠不耗电，显卡也会保持解锁。'
        set_guard = '保持显卡唤醒'
        set_guard_d = '适用于笔记本：显卡空闲时解锁失效的情况。使用电池时会缩短续航。'
        set_sleep = '在开始菜单中隐藏睡眠'
        set_sleep_d = '如果你用 U 启动，可避免误点睡眠而失去解锁。'
        set_gsp = 'RTX 20 显卡设置 (GSP)'
        set_gsp_d = 'RTX 20 显卡解锁需要此设置。'
        set_restart = '完成。从下次启动起生效。'
        set_signout = '完成。注销并重新登录后即可看到。'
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
        # No warning if the key is in the BIOS, or if this PC starts my files without it.
        if ($Preflight.secure_boot_enabled -eq $true -and -not $installed -and
            ($Preflight.secure_boot_blocks -eq $true -or $null -eq $Preflight.secure_boot_cert_in_db)) { 'sb_on' }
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

# The internal disks that may hold the extra partition.
function Get-GuInternalDisks {
    @(Get-Disk -ErrorAction SilentlyContinue | Where-Object {
        $_.PartitionStyle -eq 'GPT' -and $_.BusType -in 'ATA', 'SATA', 'SAS', 'NVMe', 'RAID', 'SCSI', 'SCM', 'UFS', 'MMC'
    })
}

# The extra partition of this PC with its volume, or nothing. gpu-unlock.exe looks for the same names.
function Get-GuUnlockPartition {
    foreach ($part in @(Get-GuInternalDisks | Get-Partition -ErrorAction SilentlyContinue | Where-Object {
        -not $_.IsBoot -and -not $_.IsSystem -and $_.GptType -eq '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -and $_.Size -le 2GB })) {
        $volume = $part | Get-Volume -ErrorAction SilentlyContinue
        if ($volume.FileSystemLabel -in 'GPU_UNLOCK', 'UNLOCK_ESP' -and $volume.FileSystem -eq 'FAT32') {
            [pscustomobject]@{ Partition = $part; Volume = $volume }
        }
    }
}

# Drives that can give up 512 MB, the best one first: other drives before Windows, then by free space.
function Get-GuShrinkCandidates {
    $disks = @(Get-GuInternalDisks)
    $candidates = foreach ($v in @(Get-Volume -ErrorAction SilentlyContinue | Where-Object {
        $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and $_.FileSystem -eq 'NTFS' -and $_.SizeRemaining -ge 1GB })) {
        $part = Get-Partition -DriveLetter $v.DriveLetter -ErrorAction SilentlyContinue
        $disk = $disks | Where-Object { $part -and $_.Number -eq $part.DiskNumber } | Select-Object -First 1
        if ($disk -and $disk.UniqueId -and $part.Guid) {
            [pscustomobject]@{
                DriveLetter     = [string]$v.DriveLetter
                Label           = if ($v.FileSystemLabel) { $v.FileSystemLabel } else { Get-GuText 'p_nolabel' }
                DiskNumber      = $part.DiskNumber
                DiskName        = $disk.FriendlyName
                PartitionNumber = $part.PartitionNumber
                PartitionGuid   = $part.Guid
                DiskId          = $disk.UniqueId
                TotalGb         = [math]::Round($v.Size / 1GB, 1)
                FreeGb          = [math]::Round($v.SizeRemaining / 1GB, 1)
                CurrentPartSize = $part.Size
                IsSystemDrive   = ("$($v.DriveLetter):" -eq $env:SystemDrive)
            }
        }
    }
    @($candidates | Sort-Object @{ Expression = 'IsSystemDrive' }, @{ Expression = 'FreeGb'; Descending = $true })
}

# The one thing the start screen offers. Action: 'go' (set up without a stick), 'done', 'bios',
# 'help' or 'stick'. Text, Number and Enter say it to the user, Steps say it to the setup.
# $PartitionExists and $Drives come from the two functions above.
function Get-GuStartPlan($Preflight, [hashtable]$SupportedIds, [bool]$PartitionExists, [string[]]$Drives) {
    function New-Plan([string]$Action, [string]$Text, [string]$Enter, [string]$Number = '', [string]$Topic = '', [string[]]$Steps = @()) {
        $drive = if ($Steps -contains 'partition') { $Drives[0] } else { '' }
        [pscustomobject]@{ Action = $Action; Text = $Text; Enter = $Enter; Number = $Number; Topic = $Topic; Steps = $Steps; Drive = $drive }
    }
    $cards = @($Preflight.display_adapters | Where-Object { $_ })
    $good = @($cards | Where-Object { $SupportedIds.ContainsKey(('{0:x4}' -f [int]$_.pci_device_id)) })
    if (-not $good.Count) { return New-Plan 'stick' $(if ($cards.Count) { 'gpu_no' } else { 'gpu_none' }) 'st_other_pc' }
    if ($Preflight.firmware.is_uefi -ne $true) { return New-Plan 'help' 'csm_on' 'st_help' 'E18' }

    $status = [string]$Preflight.stickless_status.status
    $paused = $Preflight.dxe_safety.disable_flag_present -eq $true
    if ($status -eq 'up_to_date') {
        if ($paused) { return New-Plan 'go' 'st_paused' '' '' '' 'unpause' }
        if ($Preflight.has_current_boot_log_proof -ne $true -and $Preflight.fast_boot_suspected -eq $true) {
            return New-Plan 'bios' 'st_fast' 'st_show' 'E10' 'fast'
        }
        return New-Plan 'done' 'st_done' 'st_close'
    }
    if (Test-GuKeyMissing $Preflight) { return New-Plan 'bios' 'st_key' 'st_show' 'E19' 'key' }
    if (-not $PartitionExists -and -not $Drives.Count) { return New-Plan 'stick' 'st_space' 'st_use_stick' 'E20' }

    $steps = @(
        if (@($good | Where-Object { $_.arch_family -eq 'Turing' -and $_.enable_gpu_firmware -ne 1 }).Count) { 'gsp' }
        if ($paused) { 'unpause' }
        if (-not $PartitionExists) { 'partition' }
        if ($status -eq 'reinstall_via_remove_recommended') { 'remove' }
        'install'
    )
    $text = switch ($status) {
        'reinstall_via_remove_recommended' { 'st_old' }
        'installed_not_in_driver_order' { 'st_off' }
        'in_place_ok' { 'st_update' }
        default { 'st_ready' }
    }
    New-Plan 'go' $text '' '' '' $steps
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
    # Decided in one place, secure_boot_blocks() in src/win/src/install.rs. "install internal" uses it too.
    $Preflight.secure_boot_blocks -eq $true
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
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

function Start-GuElevated([string]$Arguments = '') {
    Write-Host "  $(Get-GuText 'admin')" -ForegroundColor Cyan
    try { Start-Process powershell.exe -Verb RunAs -ErrorAction Stop -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" $Arguments" }
    catch { Stop-GuSetup (Get-GuText 'stopped') 0 }
    exit 0
}

function Get-GuPreflight {
    try { ((& $cli preflight --json) -join "`n") | ConvertFrom-Json } catch { Write-Verbose "$($_.Exception.Message)" }
}

# The address of the project page in the language of the user.
function Get-GuPageUrl([string]$Number = '') {
    $board = Get-GuBoardBootHint
    "https://brightraider.github.io/universal-gpu-unlock/?lang=$script:GuLang$(if ($board) { "&board=$($board.Slug)" })$(if ($Number) { "#$Number" })"
}

# East Asian consoles draw the blocks twice as wide, so no phone could read the code there.
function Write-GuQrCode([string]$Text) {
    if ([Console]::OutputEncoding.CodePage -notin 932, 936, 949, 950 -and (Test-Path -LiteralPath $cli)) {
        # Its own process, because PowerShell would change the characters.
        Start-Process -FilePath $cli -ArgumentList "qr `"$Text`"" -NoNewWindow -Wait
    }
    Write-Host "  $Text"
}

# $Topic: 'key' (Secure Boot), 'fast' (Fast Boot) or nothing.
function Show-GuBiosGuide([string]$Topic, [string]$Number) {
    Write-GuTitle 'bios_title'
    if ($Topic) {
        if ($Topic -eq 'key') {
            Write-Host "  $(Get-GuText 'bios_key1' 'Secure Boot')"
            Write-Host "  $(Get-GuText 'bios_key2')"
        } else {
            foreach ($key in 'bios_fast1', 'bios_fast2') { Write-Host "  $(Get-GuText $key)" }
        }
        foreach ($key in 'bios_save', 'bios_again') { Write-Host "  $(Get-GuText $key)" }
        if ($Topic -eq 'key') { Write-Host "  $(Get-GuText 'bios_key3')" -ForegroundColor DarkGray }
        Write-Host ''
        Write-Host "  $(Get-GuText 'bios_phone')" -ForegroundColor Cyan
        Write-GuQrCode (Get-GuPageUrl $Number)
    } else {
        Write-Host "  $(Get-GuText 'bios_any')"
    }
    Write-Host ''
    if ((Read-Host "  $(Get-GuText 'bios_ask')") -notmatch '^\s*[yYjJ]') { return }
    if (-not $isAdmin) { Write-Host "  $(Get-GuText 'admin')" -ForegroundColor Cyan }
    # Some PCs refuse the first request and accept the second one.
    foreach ($try in 1..2) {
        try {
            $process = Start-Process -FilePath "$env:SystemRoot\System32\shutdown.exe" -ArgumentList '/r /fw /t 3' -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop
            if ($process.ExitCode -eq 0) { exit 0 }
        } catch { Stop-GuSetup (Get-GuText 'stopped') 0 }
    }
    Stop-GuSetup (Get-GuText 'bios_bad')
}

# A Python that really runs and has the module. A new Windows has a python.exe that only opens the Microsoft Store.
function Find-GuPython([string[]]$Names, [string]$Test) {
    $folders = @("$env:USERPROFILE\.unsloth\studio\unsloth_studio\Scripts", $env:CONDA_PREFIX) | Where-Object { $_ }
    $candidates = @(foreach ($folder in $folders) { foreach ($name in $Names) { Join-Path $folder $name } }) + $Names
    foreach ($candidate in $candidates) {
        $exe = (Get-Command $candidate -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1).Source
        if (-not $exe) { continue }
        try {
            $process = Start-Process -FilePath $exe -ArgumentList "-c `"$Test`"" -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop
            if ($process.ExitCode -eq 0) { return $exe }
        } catch { Write-Verbose "$($_.Exception.Message)" }
    }
}

# With PyTorch the check measures more values. Without it, gpu-unlock.exe has its own speed test.
function Invoke-GuCheck {
    Write-GuTitle 'chk_title'
    Write-Host "  $(Get-GuText 'chk_wait')" -ForegroundColor DarkGray
    Write-Host ''
    $script = Join-Path $toolsDir 'quick_check.py'
    $python = if (Test-Path -LiteralPath $script) { Find-GuPython 'python.exe', 'py.exe' "import sys,importlib.util as u;sys.exit(u.find_spec('torch') is None)" }
    if (-not $python -and -not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') 1 'E15' }
    $exe, $arguments = if ($python) { $python, "`"$script`"" } else { $cli, 'verify --builtin' }
    $script:GuCheckCode = (Start-Process -FilePath $exe -ArgumentList $arguments -NoNewWindow -Wait -PassThru).ExitCode
    if (-not $python) { Write-Host ''; Write-Host "  $(Get-GuText 'chk_line')" }
    Write-Host ''
}

# Returns $false if there is no Python for it.
function Start-GuDashboard {
    $python = Find-GuPython 'pythonw.exe', 'pyw.exe', 'python.exe' 'import tkinter'
    if ($python) {
        Start-Process -FilePath $python -ArgumentList "`"$(Join-Path $toolsDir 'gpu_dashboard.py')`""
        return $true
    }
    Write-Host ''
    foreach ($key in 'py_need', 'py_get', 'py_key') { Write-Host "  $(Get-GuText $key)" }
    Write-Host ''
    return $false
}

# All switches of this tool. gpu-unlock.exe knows the state and does the work.
function Get-GuSwitches($Preflight) {
    $turing = @($Preflight.display_adapters | Where-Object { $_.arch_family -eq 'Turing' }).Count
    foreach ($item in @(
        @{ Key = 'unlock'; Target = 'auto-unlock'; On = 'resume'; Off = 'pause'; After = 'restart' }
        @{ Key = 'hib'; Target = 'hibernate'; On = 'enable', '--shortcut'; Off = 'disable' }
        @{ Key = 'guard'; Target = 'idle-guard'; On = 'enable'; Off = 'disable' }
        @{ Key = 'sleep'; Target = 'sleep-button'; On = 'hide'; Off = 'show'; After = 'signout' }
        if ($turing) { @{ Key = 'gsp'; Target = 'gsp'; On = 'enable'; Off = 'disable'; After = 'restart' } }
    )) {
        $report = try { ((& $cli tweak $item.Target status --json 2>$null) -join "`n") | ConvertFrom-Json } catch { $null }
        # Hibernation itself may be on for other reasons, so the button on the desktop counts.
        $item.Active = if ($item.Key -eq 'hib') { [bool]@($report.affected | Where-Object { $_ -and (Test-Path -LiteralPath $_) }).Count } else { $report.active }
        $item.State = if ($item.Key -ne 'unlock') { if ($item.Active) { 'set_on' } else { 'set_off' } }
            elseif ($null -eq $item.Active) { 'set_none' } elseif ($item.Active) { 'set_on' } else { 'set_paused' }
        [pscustomobject]$item
    }
}

function Show-GuSettings {
    $preflight = Get-GuPreflight
    while ($true) {
        $items = @(Get-GuSwitches $preflight)
        Write-GuTitle 'set_title'
        for ($i = 0; $i -lt $items.Count; $i++) {
            $item = $items[$i]
            Write-Host "  [$($i + 1)] $(Get-GuText "set_$($item.Key)"): " -NoNewline
            Write-Host (Get-GuText $item.State) -ForegroundColor $(switch ($item.State) { 'set_on' { 'Green' } 'set_paused' { 'Yellow' } default { 'DarkGray' } })
            Write-Host "      $(Get-GuText "set_$($item.Key)_d")" -ForegroundColor DarkGray
        }
        Write-Host ''
        $answer = "$(Read-Host "  $(Get-GuText 'set_ask')")".Trim()
        if (-not $answer -or $answer -match '^[qQ]') { return }
        if ($answer -notmatch '^\d$' -or [int]$answer -lt 1 -or [int]$answer -gt $items.Count) { continue }
        $item = $items[[int]$answer - 1]
        if ($item.State -eq 'set_none') { continue }
        $action = @(if ($item.Active) { $item.Off } else { $item.On })
        $output = @(& $cli tweak $item.Target @action 2>&1 | ForEach-Object { "$_" })
        Write-Host ''
        if ($LASTEXITCODE -ne 0) {
            Write-Host "  $(Get-GuText 'failed' ($output -join ' '))" -ForegroundColor Red
            $null = Read-Host "  $(Get-GuText 'back')"
        } elseif ($item.After) {
            Write-Host "  $(Get-GuText "set_$($item.After)")" -ForegroundColor Green
            if ($item.After -eq 'signout') { $null = Read-Host "  $(Get-GuText 'back')" }
            elseif ((Read-Host "  $(Get-GuText 'restart_ask')") -match '^\s*[yYjJ]') {
                & "$env:SystemRoot\System32\shutdown.exe" /r /t 3
                return
            }
        }
    }
}

# What the start screen shows, from this PC. Null if gpu-unlock.exe does not answer.
function Get-GuPcState {
    $preflight = Get-GuPreflight
    if (-not $preflight) { return $null }
    $partitions = @(Get-GuUnlockPartition)
    $drives = if ($partitions.Count) { @() } else { @((Get-GuShrinkCandidates).DriveLetter | Where-Object { $_ }) }
    $plan = Get-GuStartPlan $preflight (Get-GuSupportedGpuIds $repoRoot) ($partitions.Count -gt 0) $drives
    [pscustomobject]@{ Preflight = $preflight; Plan = $plan; Drives = $drives }
}

function Write-GuPlan($State) {
    $preflight = $State.Preflight
    $plan = $State.Plan
    $names = @($preflight.display_adapters | Where-Object { $_ }).driver_desc -join ', '
    if ($plan.Text -notin 'gpu_no', 'gpu_none') { Write-Host "  [OK] $(Get-GuText 'gpu_ok' $names)" -ForegroundColor Green }
    if ($plan.Action -eq 'go') {
        if ($preflight.bitlocker_c.active -eq $true) { Write-Host "  [!]  $(Get-GuText 'bitlocker')" -ForegroundColor Yellow }
        if ($preflight.acpi_s3.s0ix_active -eq $true) { Write-Host "  [!]  $(Get-GuText 's0ix')" -ForegroundColor Yellow }
        if ($preflight.fast_boot_suspected -eq $true) { Write-Host "  [!]  $(Get-GuText 'st_note_fast')" -ForegroundColor Yellow }
    }
    Write-Host ''
    if ($plan.Action -in 'go', 'done') {
        Write-Host "  $(Get-GuText $plan.Text)" -ForegroundColor Green
        if ($plan.Drive) {
            Write-Host "  $(Get-GuText 'st_drive' $plan.Drive)"
            if ($State.Drives.Count -gt 1) { Write-Host "  $(Get-GuText 'st_drive_other')" -ForegroundColor DarkGray }
        }
        # A stick can have unlocked the card before anything is set up on this PC.
        if ($preflight.has_current_boot_log_proof -eq $true) { Write-Host "  $(Get-GuText 'st_on')" }
        elseif ($plan.Action -eq 'done') { Write-Host "  $(Get-GuText 'st_check')" }
    } else {
        Write-Host "  $(Get-GuText 'st_problem')" -ForegroundColor Yellow
        Write-Host "  $(Get-GuText $plan.Text $names)"
        if ($plan.Number) { Write-Host "  $(Get-GuText 'help_nr' $plan.Number)" -ForegroundColor Cyan }
    }
    if ($plan.Enter) {
        Write-Host ''
        Write-Host "  $(Get-GuText $plan.Enter)" -ForegroundColor Green
    }
}

if ($Menu) {
    Write-GuTitle 'st_title'
    Write-Host "  $(Get-GuText 'st_wait')" -ForegroundColor DarkGray
    $state = if (Test-Path -LiteralPath $cli) { Get-GuPcState }
    $latestTag = Get-GuLatestReleaseTag
    if (-not (Test-GuNewerVersion (Get-GuVersion $repoRoot) "$latestTag")) { $latestTag = $null }
    $more = $false
    while ($true) {
        if ($more) {
            Write-GuTitle 'more_title'
            foreach ($n in 1..8) { Write-Host "  [$n] $(Get-GuText "m$n")" }
            Write-Host "  [Enter] $(Get-GuText 'more_back')   [Q] $(Get-GuText 'mq')"
        } else {
            Write-GuTitle 'st_title'
            if ($state) {
                Write-GuPlan $state
            } elseif (Test-Path -LiteralPath $cli) {
                Write-Host "  $(Get-GuText 'cli_failed')" -ForegroundColor Red
            } else {
                Write-Host "  $(Get-GuText 'cli_missing')" -ForegroundColor Red
                Write-Host "  $(Get-GuText 'help_nr' 'E15')" -ForegroundColor Cyan
            }
            Write-Host ''
            Write-Host "  $(Get-GuText 'st_keys')"
            if ($latestTag) { Write-Host "  $(Get-GuText 'st_keys_upd' $latestTag)" -ForegroundColor Cyan }
        }
        Write-Host ''
        Write-Host "  $(Get-GuText 'by_line')" -ForegroundColor DarkGray
        Write-Host ''
        $answer = Read-Host "  $(Get-GuText 'st_ask')"
        # Without a keyboard nothing may start by itself.
        if ($null -eq $answer -or $answer -match '^\s*[qQ]') { exit 10 }
        if ($answer -match '^\s*([1-8])\s*$') { exit (10 + [int]$Matches[1]) }
        if ($latestTag -and $answer -match '^\s*[uU]\s*$') { exit 19 }
        if ($answer -match '^\s*[mM]\s*$') { $more = $true; continue }
        if ($answer -match '^\s*[tT]\s*$') { Invoke-GuCheck; $null = Read-Host "  $(Get-GuText 'back')"; continue }
        if ($answer -match '^\s*[dD]\s*$') {
            if (Start-GuDashboard) { exit 10 }
            $null = Read-Host "  $(Get-GuText 'back')"
            continue
        }
        if ($answer.Trim()) { continue }
        if ($more) { $more = $false; continue }
        if ([Console]::IsInputRedirected) { exit 10 }
        switch ($state.Plan.Action) {
            'go' { Start-GuElevated "-Go$(if ($state.Plan.Drive) { " -Drive $($state.Plan.Drive)" })" }
            'bios' { Show-GuBiosGuide $state.Plan.Topic $state.Plan.Number }
            'help' { Start-Process (Get-GuPageUrl $state.Plan.Number) }
            'stick' { exit 11 }
            default { exit 10 }
        }
    }
}

if ($Bios) {
    Show-GuBiosGuide '' ''
    exit 0
}

if ($Check) {
    Invoke-GuCheck
    exit $script:GuCheckCode
}

if ($Dashboard) {
    if (Start-GuDashboard) { exit 0 }
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit 1
}

if ($Settings) {
    if (-not $isAdmin) { Start-GuElevated '-Settings' }
    if (-not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') 1 'E15' }
    Show-GuSettings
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

# --- Without a USB stick: files on the internal partition, the menu starts and installs once ---
function Invoke-GuInternalInstall([string]$Mode) {
    $output = (@(& $cli install internal $Mode --json --repo $repoRoot 2>$null) -join "`n")
    $code = $LASTEXITCODE
    $report = try { $output | ConvertFrom-Json } catch { $null }
    if ($code -ne 0 -or -not $report) { Stop-GuSetup (Get-GuText 'failed' "$($report.error) ($code)") 1 'E14' }
    $report
}

# The result window is a help, so the setup still counts as done without it.
function Enable-GuResultWindow([string]$Way) {
    $null = & $cli tweak result-window enable $Way 2>&1
    $LASTEXITCODE -eq 0
}

if ($Go) {
    if (-not $isAdmin) { Start-GuElevated "-Go$(if ($Drive) { " -Drive $Drive" })" }
    Write-GuTitle 'st_title'
    if (-not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') 1 'E15' }
    # With administrator rights the check sees more, for example the keys of Secure Boot.
    $state = Get-GuPcState
    if (-not $state) { Stop-GuSetup (Get-GuText 'cli_failed') }
    $plan = $state.Plan
    if ($plan.Action -eq 'bios') {
        Write-GuPlan $state
        $null = Read-Host ' '
        Show-GuBiosGuide $plan.Topic $plan.Number
        exit 0
    }
    if ($plan.Action -ne 'go') {
        Write-GuPlan $state
        Write-Host ''
        $null = Read-Host "  $(Get-GuText 'bye')"
        exit 0
    }
    # Only the drive that the user has seen on the start screen may be changed.
    if ($plan.Steps -contains 'partition' -and $state.Drives -notcontains $Drive.TrimEnd(':')) { Stop-GuSetup (Get-GuText 'go_changed') }
    if ($plan.Steps -contains 'gsp') {
        $null = & $cli tweak gsp enable
        if ($LASTEXITCODE -eq 0) { Write-Host "  [OK] $(Get-GuText 'go_gsp')" -ForegroundColor Green }
        else { Write-Host "  [!]  $(Get-GuText 'gsp_bad')" -ForegroundColor Yellow }
    }
    if ($plan.Steps -contains 'unpause') {
        $output = @(& $cli tweak auto-unlock resume 2>&1 | ForEach-Object { "$_" })
        if ($LASTEXITCODE -ne 0) { Stop-GuSetup (Get-GuText 'failed' ($output -join ' ')) 1 'E14' }
    }
    if ($plan.Steps -contains 'install') {
        Write-Host (Get-GuText 'go_s1') -ForegroundColor Cyan
        if ($plan.Steps -contains 'partition') {
            & (Join-Path $toolsDir 'Create-Unlock-Partition.ps1') -TargetDrive $Drive -NonInteractive -Hidden -FromSetup
            if (-not @(Get-GuUnlockPartition).Count) { Stop-GuSetup (Get-GuText 'go_no_shrink' $Drive.TrimEnd(':')) 1 'E20' }
        }
        $null = Invoke-GuInternalInstall '--dry-run'
        Write-Host "  [OK]" -ForegroundColor Green
        Write-Host ''
        Write-Host (Get-GuText 'go_s2') -ForegroundColor Cyan
        if ($plan.Steps -contains 'remove') {
            $output = @(& $cli uninstall --include-esp 2>&1 | ForEach-Object { "$_" })
            if ($LASTEXITCODE -ne 0) { Stop-GuSetup (Get-GuText 'failed' ($output -join ' ')) 1 'E14' }
            Write-Host "  $(Get-GuText 'go_removed')"
        }
        $report = Invoke-GuInternalInstall '--yes'
        $window = Enable-GuResultWindow '--auto'
        Write-Host ''
        Write-Host "  $(Get-GuText 'go_done')" -ForegroundColor Green
        Write-Host ''
        foreach ($key in 'go_n1', $(if ($report.auto_install) { 'go_n2' } else { 'int_n2' }), $(if ($window) { 'go_n3' } else { 'n3' })) {
            Write-Host "  $(Get-GuText $key)"
        }
        Write-Host ''
        $boardHint = Get-GuBoardBootHint
        Write-Host "  $(Get-GuText 'int_back' $(if ($boardHint) { $boardHint.Key } else { 'F8 / F11 / F12' }))" -ForegroundColor Yellow
    } else {
        Write-Host "  $(Get-GuText 'go_unpaused')" -ForegroundColor Green
    }
    Write-Host ''
    if ((Read-Host "  $(Get-GuText 'restart_ask')") -match '^\s*[yYjJ]') {
        & "$env:SystemRoot\System32\shutdown.exe" /r /t 3
    }
    exit 0
}

# --- With a USB stick ---------------------------------------------------------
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
    $preflight = Get-GuPreflight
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
$supported = Get-GuSupportedGpuIds $repoRoot
if (@($preflight.display_adapters | Where-Object { $_ -and $supported.ContainsKey(('{0:x4}' -f [int]$_.pci_device_id)) }).Count -and
    -not $preflight.stickless_status.installed_on_disk -and (Enable-GuResultWindow '--stick')) {
    Write-Host "  $(Get-GuText 'go_window')"
}
Write-Host ''
if ($boardHint) {
    Write-Host "  $(Get-GuText 'phone_board' (Get-GuPageUrl))" -ForegroundColor Cyan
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
