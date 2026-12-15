<#
.SYNOPSIS
    Prepares a USB stick for Universal GPU Unlock.
.DESCRIPTION
    Checks this PC and shows only what needs attention, then copies the files to a FAT32 stick.
    Texts: English, German and Chinese, chosen by the Windows display language.
.PARAMETER LoadOnly
    Load the functions without running the setup (used by the tests).
#>
param([switch]$LoadOnly)

$GuSetupTexts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - Prepare a USB stick'
        admin = 'Windows will ask for permission. Please click Yes.'
        s1 = 'Step 1 of 3: Checking your PC'
        s2 = 'Step 2 of 3: Your USB stick'
        s3 = 'Step 3 of 3: Copying the files. Please wait and leave the stick plugged in...'
        gpu_ok = 'Your card works: {0}'
        gpu_no = 'Your card is not supported: {0}. You can still prepare the stick for another PC.'
        gpu_none = 'No NVIDIA card found. You can still prepare the stick for another PC.'
        csm_on = 'CSM is on in the BIOS. Switch it off before you start from the stick, or the screen may stay black.'
        sb_on = 'Secure Boot is on. Switch it off in the BIOS, or add our key AdaUnlock_SecureBoot.cer there.'
        bitlocker = 'Your drive is encrypted with BitLocker. Write down your recovery key first: aka.ms/myrecoverykey'
        s0ix = 'This PC uses Modern Standby. If the card is slow after sleep mode, restart the PC.'
        reinstall = 'An older automatic unlock is installed. In the boot menu press R first, restart, then press I.'
        disabled = 'The automatic unlock is installed but switched off. Press I in the boot menu to switch it on again.'
        update = 'The automatic unlock on this PC is older than this version. Press I in the boot menu to update it.'
        gsp = 'RTX 20 cards need one extra Windows setting.'
        gsp_ask = 'Set it now? (Y/n)'
        gsp_ok = 'Done.'
        gsp_bad = 'That did not work. Please run tools\Toggle-Turing-GSP.bat later.'
        cli_missing = 'bin\gpu-unlock.exe is missing. Your antivirus may have removed it. Please extract the ZIP again.'
        plug = 'No USB stick found. Plug one in and press Enter (or type Q to stop)'
        pick = 'More than one stick found. Which one? Enter the number (or Q to stop)'
        use = 'Stick: {0}'
        keep = 'Your files on it will be kept.'
        same = 'Setup is running from this stick. Please copy the folder to your PC and start Setup.bat there.'
        big = 'Windows cannot format a stick larger than 32 GB for this. Please use a smaller stick.'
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
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - USB-Stick vorbereiten'
        admin = 'Windows fragt gleich nach einer Erlaubnis. Klicke bitte auf Ja.'
        s1 = 'Schritt 1 von 3: Dein PC wird geprüft'
        s2 = 'Schritt 2 von 3: Dein USB-Stick'
        s3 = 'Schritt 3 von 3: Dateien werden kopiert. Bitte warten und den Stick stecken lassen...'
        gpu_ok = 'Mit deiner Karte klappt es: {0}'
        gpu_no = 'Deine Karte wird nicht unterstützt: {0}. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        gpu_none = 'Keine NVIDIA-Karte gefunden. Du kannst den Stick trotzdem für einen anderen PC vorbereiten.'
        csm_on = 'CSM ist im BIOS an. Schalte es aus, bevor du vom Stick startest. Sonst kann der Bildschirm schwarz bleiben.'
        sb_on = 'Secure Boot ist an. Schalte es im BIOS aus oder füge dort unseren Schlüssel AdaUnlock_SecureBoot.cer hinzu.'
        bitlocker = 'Deine Festplatte ist mit BitLocker verschlüsselt. Schreib dir vorher den Schlüssel auf: aka.ms/myrecoverykey'
        s0ix = 'Dieser PC nutzt Modern Standby. Ist die Karte nach dem Standby langsam, starte den PC neu.'
        reinstall = 'Eine ältere automatische Entsperrung ist installiert. Drücke im Boot-Menü erst R, starte neu und drücke dann I.'
        disabled = 'Die automatische Entsperrung ist installiert, aber ausgeschaltet. Mit I im Boot-Menü schaltest du sie wieder ein.'
        update = 'Die automatische Entsperrung auf diesem PC ist älter als diese Version. Mit I im Boot-Menü aktualisierst du sie.'
        gsp = 'RTX-20-Karten brauchen eine zusätzliche Windows-Einstellung.'
        gsp_ask = 'Jetzt einstellen? (J/n)'
        gsp_ok = 'Erledigt.'
        gsp_bad = 'Das hat nicht geklappt. Starte später bitte tools\Toggle-Turing-GSP.bat.'
        cli_missing = 'bin\gpu-unlock.exe fehlt. Vielleicht hat dein Virenscanner sie entfernt. Bitte entpacke das ZIP noch einmal.'
        plug = 'Kein USB-Stick gefunden. Stecke einen ein und drücke Enter (oder tippe Q zum Beenden)'
        pick = 'Mehrere Sticks gefunden. Welcher soll es sein? Gib die Nummer ein (oder Q zum Beenden)'
        use = 'Stick: {0}'
        keep = 'Deine Dateien darauf bleiben erhalten.'
        same = 'Das Setup läuft gerade von diesem Stick. Kopiere den Ordner bitte auf deinen PC und starte Setup.bat dort.'
        big = 'Windows kann Sticks über 32 GB dafür nicht formatieren. Nimm bitte einen kleineren Stick.'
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
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK {0} - 准备 U 盘'
        admin = 'Windows 会请求权限，请点击“是”。'
        s1 = '第 1 步（共 3 步）：检查电脑'
        s2 = '第 2 步（共 3 步）：选择 U 盘'
        s3 = '第 3 步（共 3 步）：正在复制文件，请稍候，不要拔出 U 盘...'
        gpu_ok = '你的显卡支持：{0}'
        gpu_no = '你的显卡不支持：{0}。仍可为其他电脑准备 U 盘。'
        gpu_none = '未找到 NVIDIA 显卡。仍可为其他电脑准备 U 盘。'
        csm_on = 'BIOS 中的 CSM 已开启。从 U 盘启动前请先关闭，否则屏幕可能一直黑屏。'
        sb_on = 'Secure Boot 已开启。请在 BIOS 中关闭，或添加我们的密钥 AdaUnlock_SecureBoot.cer。'
        bitlocker = '硬盘已用 BitLocker 加密。请先记下恢复密钥：aka.ms/myrecoverykey'
        s0ix = '此电脑使用现代待机。如果睡眠后显卡变慢，请重启电脑。'
        reinstall = '已安装旧版自动解锁。请在启动菜单中先按 R，重启后再按 I。'
        disabled = '自动解锁已安装但未启用。在启动菜单中按 I 可重新启用。'
        update = '此电脑上的自动解锁版本较旧。在启动菜单中按 I 可更新。'
        gsp = 'RTX 20 显卡需要额外设置一项 Windows 选项。'
        gsp_ask = '现在设置吗？(Y/n)'
        gsp_ok = '完成。'
        gsp_bad = '设置失败。请稍后运行 tools\Toggle-Turing-GSP.bat。'
        cli_missing = '缺少 bin\gpu-unlock.exe，可能被杀毒软件删除。请重新解压 ZIP。'
        plug = '未找到 U 盘。请插入后按 Enter（输入 Q 退出）'
        pick = '找到多个 U 盘。请输入编号（输入 Q 退出）'
        use = 'U 盘：{0}'
        keep = '里面的文件会保留。'
        same = '安装程序正在从这个 U 盘运行。请把文件夹复制到电脑上，再运行 Setup.bat。'
        big = 'Windows 无法为此格式化大于 32 GB 的 U 盘。请使用较小的 U 盘。'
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
        # With an installed automatic unlock, Secure Boot is already sorted out.
        if ($Preflight.secure_boot_enabled -eq $true -and -not $installed) { 'sb_on' }
        if ($Preflight.bitlocker_c.active -eq $true) { 'bitlocker' }
        if ($Preflight.acpi_s3.s0ix_active -eq $true) { 's0ix' }
        switch ($Preflight.stickless_status.status) {
            'reinstall_via_remove_recommended' { 'reinstall' }
            'installed_not_in_driver_order' { 'disabled' }
            'in_place_ok' { 'update' }
        }
        if (@($good | Where-Object { $_.arch_family -eq 'Turing' -and $_.enable_gpu_firmware -ne 1 }).Count) { 'gsp' }
    )
    foreach ($key in $keys) { [pscustomobject]@{ Level = 'warn'; Key = $key; Value = $null } }
}

function Get-GuUsbSticks {
    foreach ($disk in @(Get-Disk -ErrorAction SilentlyContinue | Where-Object BusType -eq 'USB')) {
        foreach ($part in @($disk | Get-Partition -ErrorAction SilentlyContinue | Where-Object DriveLetter)) {
            try { Get-GuUsbTarget ([string]$part.DriveLetter) } catch { Write-Verbose "$($_.Exception.Message)" }
        }
    }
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

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host (Get-GuText 'admin') -ForegroundColor Cyan
    Start-Process powershell.exe -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit
}

function Stop-GuSetup([string]$Message, [int]$Code = 1) {
    Write-Host ''
    Write-Host "  $Message" -ForegroundColor $(if ($Code) { 'Red' } else { 'Yellow' })
    Write-Host ''
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit $Code
}

$toolsDir = Split-Path -Parent $PSCommandPath
$repoRoot = if ((Split-Path -Leaf $toolsDir) -eq 'tools') { Split-Path -Parent $toolsDir } else { $toolsDir }
$deployModule = @((Join-Path $toolsDir 'Deploy-UsbCommon.ps1'), (Join-Path $repoRoot 'tools\Deploy-UsbCommon.ps1')) |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
. $deployModule
$cli = Join-Path $repoRoot 'bin\gpu-unlock.exe'

Clear-Host
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host "  $(Get-GuText 'title' (Get-GuVersion $repoRoot))" -ForegroundColor White
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host ''
if (-not (Test-Path -LiteralPath $cli)) { Stop-GuSetup (Get-GuText 'cli_missing') }

# --- Step 1: this PC ---------------------------------------------------------
Write-Host (Get-GuText 's1') -ForegroundColor Cyan
$preflight = $null
try { $preflight = ((& $cli preflight --json) -join "`n") | ConvertFrom-Json } catch { Write-Verbose "$($_.Exception.Message)" }
if (-not $preflight) { Stop-GuSetup (Get-GuText 'cli_missing') }
foreach ($finding in @(Get-GuSetupFindings $preflight (Get-GuSupportedGpuIds $repoRoot))) {
    $text = if ($finding.Value) { Get-GuText $finding.Key $finding.Value } else { Get-GuText $finding.Key }
    if ($finding.Level -eq 'ok') { Write-Host "  [OK] $text" -ForegroundColor Green } else { Write-Host "  [!]  $text" -ForegroundColor Yellow }
    if ($finding.Key -eq 'gsp' -and (Read-Host "       $(Get-GuText 'gsp_ask')") -notmatch '^\s*[nN]') {
        $null = & $cli tweak gsp enable
        if ($LASTEXITCODE -eq 0) { Write-Host "       $(Get-GuText 'gsp_ok')" -ForegroundColor Green }
        else { Write-Host "       $(Get-GuText 'gsp_bad')" -ForegroundColor Yellow }
    }
}

# --- Step 2: the stick -------------------------------------------------------
Write-Host ''
Write-Host (Get-GuText 's2') -ForegroundColor Cyan
$sticks = @(Get-GuUsbSticks)
while (-not $sticks.Count) {
    if ((Read-Host "  $(Get-GuText 'plug')") -match '^\s*[qQ]') { Stop-GuSetup (Get-GuText 'stopped') 0 }
    Start-Sleep -Seconds 2
    $sticks = @(Get-GuUsbSticks)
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
switch (Get-GuStickAction $stick $repoRoot) {
    'same' { Stop-GuSetup (Get-GuText 'same') }
    'big' { Stop-GuSetup (Get-GuText 'big') }
    'copy' { Write-Host "  $(Get-GuText 'keep')" -ForegroundColor Green }
    'format' {
        Write-Host "  $(Get-GuText 'fmt' (Get-GuStickName $stick))" -ForegroundColor Red
        if ((Read-Host "  $(Get-GuText 'fmt_ask')").Trim() -ne (Get-GuText 'fmt_word')) { Stop-GuSetup (Get-GuText 'stopped') 0 }
        Write-Host "  $(Get-GuText 'fmt_run')"
        try {
            $now = Get-GuUsbTarget $drive
            if ($now.Identity -ne $stick.Identity) { throw 'The USB stick changed.' }
            $null = Format-Volume -Partition $now.Partition -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop
        } catch { Stop-GuSetup (Get-GuText 'failed' $_.Exception.Message) }
    }
}

# --- Step 3: copy ------------------------------------------------------------
Write-Host ''
Write-Host (Get-GuText 's3') -ForegroundColor Cyan
$output = @(& $cli install usb --drive $drive --repo $repoRoot 2>&1 | ForEach-Object { "$_" })
if ($LASTEXITCODE -ne 0) { Stop-GuSetup (Get-GuText 'failed' (($output | Where-Object { $_ } | Select-Object -Last 3) -join ' ')) }

Write-Host ''
Write-Host "  $(Get-GuText 'done')" -ForegroundColor Green
Write-Host ''
foreach ($key in 'n1', 'n2', 'n3') { Write-Host "  $(Get-GuText $key)" }
Write-Host ''
Write-Host "  $(Get-GuText 'phone')" -ForegroundColor Cyan
Write-Host ''
Write-Host "  $(Get-GuText 'blue')"
Write-Host "  $(Get-GuText 'bootkey')" -ForegroundColor DarkGray
if ((Read-Host "  $(Get-GuText 'restart_ask')") -match '^\s*[yYjJ]') {
    # /o opens the Windows start menu that can boot from a USB device.
    & "$env:SystemRoot\System32\shutdown.exe" /r /o /t 3
}
exit 0
