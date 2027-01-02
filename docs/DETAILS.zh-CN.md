# 测试数据与技术细节

[English](DETAILS.md) | **简体中文** | [Deutsch](DETAILS.de.md)

第一次使用？请先看**[项目主页](https://brightraider.github.io/universal-gpu-unlock/)**或 **[README](README.zh-CN.md)**。本页收录全部选项、测试数据和技术说明，供查阅。

Windows 应用 3.1.1 和两个已签名的启动文件版本均为 3.1.1。更新程序会在新文件夹中启动新版应用，以后请使用该副本。

---

我是一名 PC 玩家，同时也在同一台主力机上跑本地 AI 任务。NVIDIA 在消费级 GeForce 固件中限制了 AI 矩阵计算性能（`FP16/BF16 -> FP32`），但游戏相关的性能完全保持原样。通过这个 UEFI 预引导解锁工具，你可以恢复完整的 AI 算力——而且**不刷写 VBIOS**、**安装后无需插 U 盘开机（`[I]`）**、**支持 Windows 睡眠保持（`[P]` / `[I]`）**，并兼容 **Secure Boot 与 Riot Vanguard**（零永久写入、游戏性能 `0%` 变化）。

- **端到端实际 AI 提速（不止 TFLOPS）：** 已实测 **FLUX.1-dev 生图提速 +64.2%**（RTX 4090 `25.0s -> 15.2s`）、**MiniMax-H3 视频 DiT +36.3%**（`304s -> 223s`）、**ComfyUI 提速约 45%**（RTX 3060 [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)）、**SDXL `42s -> 33s`**（RTX 2080 Ti [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)），以及 **Strata LLM Prefill 高达 `1,376.5 tok/s`**（RTX 3070 [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)）——同时游戏（`FP32`）保持原厂水平。
- **专为 Windows 打造与交互主页：** 解锁在 UEFI 中、Windows 启动之前完成。程序、控制面板和 `gpu-unlock.exe` 均专为 **Windows** 打造。交互式跑分对比与安装向导见 **[GitHub Pages](https://brightraider.github.io/universal-gpu-unlock/technical.html)** 或下方 **[画面预览与演示锚点](#demo--画面预览)**。

## 60 秒快速上手

1. **设置（`Universal-GPU-Unlock.exe`，`v3.0.0`）：** **[下载程序](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**（约 1 MB）并打开。它会检查你的电脑，并把两种方式并排显示：**解锁显卡**用于这台电脑，**制作 U 盘**用来试用或给其他电脑使用。在你点击之前，不会更改任何内容。ZIP 中的程序与其他文件放在一起，因此不需要再下载：
   - **解锁显卡：** 下载同一版本的文件（约 90 MB）并检查，从一个驱动器划出 512 MB 作为小型隐藏分区，然后把文件复制进去。RTX 20 通常不需要额外分区，Windows 启动分区就够用。点击**立即重启**：黑色画面会倒数 10 秒，设置自动解锁，并在同一次启动中解锁显卡。屏幕中间会依次显示四个步骤。成功时边框变绿，失败时变红。如果稍后再重启，打开程序时会再次显示这个按钮，不需要重新设置。程序也在同一位置更新旧版本、结束暂停，或替换造成冲突的旧版解锁。
   - **制作 U 盘（FAT32）：** U 盘里的文件会保留。大于 32 GB 的 U 盘需要清空并分成两部分；程序会先用红字提示，以后也可以恢复为一个完整的驱动器。U 盘上始终放入最新版本。
   - **旧版本：** 顶部版本号旁边的小链接。`v2.6.0` 可以装到这台电脑或 U 盘，`v2.5.0` 和 `v2.4.1` 只能装到 U 盘。这三个版本都已包含在内。之后同一位置会显示**换回最新版本**。
   - **测速：** 以 TFLOPS 测量你的显卡。之后点击**分享结果**，会生成一篇写好的 GitHub Discussions 帖子。使用 RTX 20 显卡且不用 U 盘时，Windows 会先请求管理员权限，因为只有这样程序才能读取日志。
   - **没有成功？** 程序会显示错误编号。**反馈问题**会打开 GitHub 页面，并已填好显卡、主板、BIOS 版本、Windows 版本、驱动和错误信息。你只需在那里粘贴日志并提交。提交之前没有人能看到。不要运行陌生人在你的报告下面发布的命令，我只用 BrightRaider 这个账号回复。如果日志显示 `v2.6.0` 在你的电脑上成功过，点一下按钮就能换回去。
   - **保存日志：** 把最新的启动日志打包成 `Boot-Logs\` 中的一个 ZIP 文件。
   - **BIOS：** 如果需要更改设置，程序会显示你主板的菜单路径，并自动打开 BIOS，还有二维码方便用手机查看。重启时会暂停 BitLocker，因此 Windows 不会要求输入密钥。
   - **移除解锁：** 删除本程序设置的所有内容：解锁、相关的 Windows 设置和小型分区，并把空间还给驱动器。
   - **新版本：** 有新版本时，**测速**旁边会出现绿色按钮**更新到 …**。如果显卡还没有解锁，顶部会有一个链接。不会自动更新。
2. **开机引导与解锁（`F8` / `F11` / `F12`）：** 大字版 UEFI 菜单在启动时实时检测 **CSM 与 Resizable BAR**（按 **`[L]`** 切换 `EN` / `简体中文` / `DE`，按 **`[Space]`** 暂停倒计时）：
   - `[U]` **单次解锁：** 仅在本次开机期间有效 *（完全关机断电后自动恢复原厂状态）*。
   - `[P]` **解锁 + Windows 睡眠：** 在 Windows 睡眠唤醒（`ACPI S3`）后保持解锁 *（支持全系 RTX 30/40 单卡与多卡；RTX 20 请改用 `[U]` 或 `[I]`，睡眠后重启，也可选用休眠）*。
   - `[I]` **免 U 盘自动解锁（`Stickless`）：** 安装一个小巧的 UEFI 引导驱动，之后每次开机无需插 U 盘即可自动解锁，并在 **RTX 30/40** 上同步启用睡眠保持 *（输入 `INSTALL` + Enter 确认）*。
   - `[R]` **卸载驱动**（输入 `REMOVE` + Enter） / `[S]` **原厂模式启动 Windows**。
   - *升级现有免 U 盘 `[I]`？* 打开新版程序，点击绿色的**更新**按钮。使用 U 盘：从新版 U 盘启动并选择 `[I]` 即可。如果菜单因旧版本而拒绝（`E16`），请先执行 `[R]` -> 重启 -> `[I]`。

   <a id="demo--画面预览"></a>
   <details>
   <summary><b>预览：放大版 UEFI 启动菜单与演示锚点（支持 <code>[L]</code> 中/英/德切换、CSM 与 ReBAR 实时检测）</b></summary>
   <br>
   <img src="images/uefi-boot-menu-zh.png" alt="Universal GPU Unlock 中文 UEFI 预引导菜单预览（含 CSM、Resizable BAR 状态与语言切换）" width="760" />
   <br>
   <sub><i>演示与视频锚点（<code>#demo--画面预览</code>）：完整交互式对比与安装向导见 <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages 展示页</a>。</i></sub>
   </details>

3. **在 Windows 中验证与调优：** 再次打开程序，它会告诉你显卡是否已解锁。点击**测速**可以测量速度，点击 **Dashboard** 打开控制面板（实时算力测速、睡眠状态、1 W 功耗上限与锁频节能）。
   - *可选 AI 跑分环境准备：* 程序不需要 Python 也能测速。如需在控制面板中查看更多数值（BF16、TF32），请安装 **64 位 Python（`3.10–3.13`）** + CUDA 版 PyTorch（`pip install torch --index-url https://download.pytorch.org/whl/cu128`，避开旧版 `cu121`）。控制面板使用自己的测速方法，请只比较同一种测试的数值。
   - **比较速度。** 安装前和重启后各点击一次**测速**。每次对每张显卡测量三次，应用通过 PCI 总线区分显卡，并比较相同测试的稳定结果。

> [!IMPORTANT]
> **首次启动 BIOS 与 RTX 20（Turing）检查项：**
> - 务必在 BIOS 中设置 **CSM = Disabled（纯 UEFI）**，否则可能黑屏或报 Error Code 43。**Above 4G Decoding** 与 **Resizable BAR** 属于可选加速项（+10–15% 带宽），关闭也不会阻止解锁。
> - **RTX 20 / `CMP 40HX`（Turing）：** **解锁显卡**会自动开启 RTX 20 所需的设置。使用 U 盘时，请先在程序中开启它并重启，否则 Windows 驱动会报 **Error Code 43**（见 [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)、[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)）。
> - **RTX 20 / Turing 睡眠：** 传统 Windows 睡眠会重置 RTX 20 显卡寄存器（仅含 RTX 20 的机器会在菜单中自动隐藏 `[P]`）。睡眠后请**重启电脑**（程序中的休眠开关也可按需启用休眠）（见 [#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)）。

---

## 支持的硬件

| 世代 | 架构 | 支持显卡型号 | 免 U 盘 `[I]` ESP / 备注 |
| :--- | :--- | :--- | :--- |
| **RTX 40 系列** | **Ada Lovelace** | RTX 4090 / 4090D、RTX 4080 / SUPER、RTX 4070 Ti SUPER / Ti / SUPER / 4070、RTX 4060 Ti (8GB/16GB) / 4060、RTX 4090–4050 笔记本 | 约 85 MB ESP *（`100 MB` ESP 由设置程序腾出空间；支持单卡与多卡 ACPI S3 睡眠）* |
| **RTX 30 系列** | **Ampere** | RTX 3090 Ti / 3090、RTX 3080 Ti / Laptop、RTX 3080 / Laptop、RTX 3070 Ti / 3070 / Laptop、RTX 3060 Ti / 3060、RTX 3050 Ti / 3050 / Laptop、RTX 2050 Mobile、CMP 90HX | 约 85 MB ESP *（`100 MB` ESP 由设置程序腾出空间；支持单卡与多卡 ACPI S3 睡眠）* |
| **RTX 20 系列** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti、TITAN RTX、RTX 2080 / SUPER、RTX 2070 / SUPER、RTX 2060 / SUPER / Mobile & Max-Q、CMP 50HX / 40HX、Quadro RTX | 约 28 MB ESP *（可放入 `100 MB` ESP；需开启 GSP；不支持 ACPI S3 睡眠——睡眠后重启，可选休眠）* |

- **平台与多卡支持：** 适配 Founders Edition 与非公卡、Intel (`Z390`–`Z890`) 与 AMD (`AM4`/`AM5`)、多硬盘 / VeraCrypt 系统，以及**无头计算与多 GPU 混插**（核显输出画面，独显专注 AI 计算，支持全系 RTX 30/40 单卡与多卡 S3 睡眠保持）。
- **硬件限制。** 不支持 RTX 50（Blackwell）、GTX 16 系列和 USB4 / 雷电外置显卡。
- **笔记本恢复出厂速度（E11）。** 接通电源，在 Windows 应用中测速，然后点击**保持唤醒并重启**，重启后再次测速。如果切换电源计划后保护仅部分生效，应用会再次显示该按钮。也可以单独使用开关**保持显卡唤醒**，控制面板中对应的功能是 **Idle Guard**。Windows 应用中的开关无需 Python。从 3.1.1 开始，应用在设置完成后就会提供同一个按钮，避免解锁丢失。

<details>
<summary><b>完整 PCI 设备 ID 列表与技术限制说明</b></summary>
<br>

完整设备 ID 定义见 [src/gpu_device_ids.h](../src/gpu_device_ids.h)：

| 世代 | 支持的 PCI 设备 ID（`10DE`） |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2709`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2822`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2203`, `0x2204`, `0x2205`, `0x2206`, `0x2207`, `0x2208`, `0x220a`, `0x220b`, `0x220d`, `0x2216`, `0x2414`, `0x2420`, `0x2460`, `0x2482`, `0x2484`, `0x2486`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24a0`, `0x24c9`, `0x24dc`, `0x24dd`, `0x24e0`, `0x2501`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2520`, `0x2544`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25a9`, `0x25ac`, `0x25ad`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E90`, `0x1E91`, `0x1ED0`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F10`, `0x1F11`, `0x1F12`, `0x1F14`, `0x1F15`, `0x1F36`, `0x1F50`, `0x1F51`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

**尚未在真实硬件上确认：** CMP 90HX（`0x220D` [#163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163)，目前仅在用户自行修改的版本上成功）、RTX 3050 6GB Laptop（`0x25AC` [#151](https://github.com/BrightRaider/universal-gpu-unlock/issues/151)、[#158](https://github.com/BrightRaider/universal-gpu-unlock/issues/158)）、RTX 2050 Laptop（`0x25A9` [#156](https://github.com/BrightRaider/universal-gpu-unlock/issues/156)）、RTX 3060 Ti GDDR6X（`0x24C9` [#139](https://github.com/BrightRaider/universal-gpu-unlock/issues/139)）、RTX 3070 Ti Laptop（`0x24E0` [#67](https://github.com/BrightRaider/universal-gpu-unlock/issues/67)）、RTX 2080 Laptop（`0x1E90`、`0x1ED0`）、RTX 2070 Laptop（`0x1F10`、`0x1F14` [#65](https://github.com/BrightRaider/universal-gpu-unlock/issues/65)、`0x1F50`）和 RTX 2060 Laptop（`0x1F51`）。欢迎在 Issue 或讨论中告诉我是否成功。

- **RTX 50（Blackwell，如 `GB202`/`GB206` `0x2d04`）：** 虽存在类似 `FUSE_SS_FMLA32` 限速（`FEAT_OVR_PLM = 0xfffffb8f`，仅限 PL3），但无已知 SEC2 Falcon 访问路径（`0xbadf5720`），当前无法解锁。
- **GTX 16xx（`TU116`/`TU117`）：** 硬件无 Tensor Core，即使预引导寄存器写入成功，Windows `nvlddmkm` 仍会在 `RmInitAdapter` 报错 **Error Code 43**。
- **USB4 / 雷电外置显卡坞（如 `ASM2464PD`）：** 面向直连主板 PCIe 插槽，隧道显卡坞存在 `ExitBootServices` 前 `ConnectController` / ACPI（`_PR0`/D3Cold）卡死风险，以及系统连接管理器（`Usb4DeviceRouter` / Linux `thunderbolt`）隧道重建重置寄存器的情况。
- **笔记本电源设置（#115）。** 应用先备份每张 NVIDIA 显卡的原始设置，再设置 `RMDisableRtd3=1` 和 `EnableRuntimePowerManagement=0`。在笔记本上还会检查上级 PCIe 根端口，并为当前电源计划的接通电源模式设置 `ASPM=0`。保护全部或部分生效时，应用在窗口重新获得焦点时检查一次，并在主页可见时每 15 秒检查一次。如果厂商工具切换了电源计划，应用会提示保护不完整。请为当前计划重新开启开关。关闭时只恢复有备份且之后未被改动的值。
- **本次启动没有日志（E12）。** 若 `DriverOrder` 中有条目，请在任意品牌主板上检查 **BIOS → Boot → Fast Boot / Ultra Fast → Disabled**，即使 Windows 没有检测到快速启动。仅凭缺少日志无法判断解锁是否成功。
- **显卡检查（refs #121）。** 仅当没有任何屏幕属于 NVIDIA 显卡、画面由另一张显卡输出、不存在传统 BIOS 且目标显卡未启用 VGA 显存及 I/O 解码时，自动安装才可继续。证据不足时仍会停止，日志会列出每个屏幕（refs #144）。如果固件没有显示任何受支持的显卡，安装同样会停止，日志中会写明 `no supported GPU found`。请保存日志。倒计时结束后会重新检查所有目标显卡。此例外仅适用于单张目标显卡。宏碁 Nitro AN515-58（#144）和 AN515-45（#135）已确认。联想 82S9（#121）使用 `v3.1.1` 可以完成安装并在启动时解锁，但进入 Windows 后显卡会恢复出厂速度。联想 82JU 的 `Dynamic` 模式仍待实测。
- **更新（#117）。** 更新时，旧版本只在这一次启动中暂停，让新版本独占屏幕。如果按 Esc 取消，显卡在下次重启之前不会解锁。如果旧版本无法暂停，或上次尝试卡住，菜单会使用 BIOS 的简单英文文本。仍待 Z790 实机验证。
- **联想拯救者（Lenovo Legion）** 笔记本若在 FLR 后卡死在开机 Logo 且风扇满转，但 CapsLock、`Ctrl+Alt+Del` 与电源键仍有响应，多属于 EC/FLR 软锁死。
- **魔改桌面 PCB 移动核心 ReBAR 上限与 `bcdedit /application BOOTAPP`：** 搭载 `GA106M`（`0x2520` / `0x2560`）移动芯片的魔改桌面显卡在 `2 GiB` / `16 GiB` ReBAR 下通常可正常启动，而开启 `32 GiB` 可能在系统内核加载前卡死。`BOOTX64.EFI` 属于 `Subsystem = 10`（`EFI_APPLICATION`），不能通过 `bcdedit /application BOOTAPP`（`Subsystem = 16`）添加引导（会报 `0xc000007b`），请改用 UEFI 启动项或免 U 盘 `[I]`。
- **MSI Z390 / Z790 与 DXE 诊断：** 详见 [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27)（包含固件跳过 `DriverOrder` 时经硬件验证的内建 ESP UEFI Shell `startup.nsh` 链式引导方案）。

</details>

<details>
<summary><b>社区实测硬件与算力记录</b></summary>
<br>

| 已验证显卡 | 架构 | 主板与平台 | 实测吞吐量 | 参考链接 |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | ASUS TUF GAMING X570-PLUS Wi-Fi（`5950X`，`v2.3.4` + GSP 模式，`172 W`，`[U]` 与 `[I]`） | **40.01 TFLOPS FP16**（对比 `26.4` 基准 `+51.6%`，`FMLA32 40.42`，`FP32 6.25`） | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 (`10DE:1E89`)** | Turing (TU104) | Gigabyte Z490 VISION D（BIOS `F21`，`v3.1.0` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭） | **31 TFLOPS**（未提供默认基准） | [@mven45-oss in #183](https://github.com/BrightRaider/universal-gpu-unlock/discussions/183) |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | MSI MEG Z490 ACE（U 盘启动 `v3.1.1`，Windows 11，驱动 `610.88`，`ReBAR OFF`，GSP 设置已开启；附程序与 GPU-Z 截图，无日志） | **29 TFLOPS**（未提供默认基准） | [@Kazanyan1999 in #193](https://github.com/BrightRaider/universal-gpu-unlock/discussions/193) |
| **RTX 2060 SUPER** | Turing (TU106) | ASRock H510M-HDV/M.2 SE（未提供版本、U 盘、驱动、S3 与日志信息；正文为空） | **33 TFLOPS**（未提供默认基准） | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |
| **RTX 2070 SUPER (`10DE:1E84`)** | Turing (TU104) | BIOSTAR Group H310MHP 3.0（BIOS `5.13`，`Windows 11 Pro 26H2` `26300`，驱动 `621.47`，Secure Boot 关闭，免 U 盘，未找到日志） | **47 TFLOPS**（未提供默认基准） | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2080 SUPER (`10DE:1E81`)** | Turing (TU104) | ASUS PRIME Z390-P（BIOS `2606`，Windows 10 Education `22H2 (19045)`，驱动 `591.86`，Secure Boot 关闭，免 U 盘，未检测到版本，无日志） | **52 TFLOPS**（未提供默认基准） | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Turing | Gigabyte X470 AORUS ULTRA GAMING-CF（未提供版本、PCI ID、S3 与默认基准细节） | **51 TFLOPS**（未提供默认基准） | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | 纯 UEFI（`v2.1.5+` + GSP 模式） | **84.82–96.0 TFLOPS FP16**（`FMLA32 81.28`，FP32 `6.73x`，SDXL `42s -> 33s`） | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB（`10DE:1E07`，改装）** | Turing (TU102) | HP Z6 G4（无核显，`250 W`，两种插槽顺序均已测试，NVLink 开启 `25.781 GB/s`，`p2p: true`） | 每张 **73.67–80.45 TFLOPS FP16**（NVLink 开启时 `75.80` / `80.30`） | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS TUF A15（`R5 7535HS`，混合输出，`ReBAR 4GB`，`-lgc 405–1785`） | **26.65–26.81 TFLOPS BF16**（对比 `15.44` `+72.6%`）、**12.27 TFLOPS TF32**（对比 `7.72` `+58.9%`），`14.99 FP16` | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS FA506NF（`v3.0.2`，免 U 盘 / `AdaUnlockDxe.efi`，混合输出，`ReBAR 4096 MiB`，`S0ix` / 休眠开启） | **25.46 TFLOPS BF16**、**11.4 TFLOPS TF32**、`13.8 FP16`（`12.4 -> 13.8`，`+11.1%`），内置 `19 TFLOPS`（`FMLA32/16: 0.98x`，`3.38x`） | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16**（ComfyUI 提速约 `45%`） | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H（`ReBAR 16GB`） | **47.0 TFLOPS FP16**（`24.2 -> 47.0`，`+94.2%`，USB 与免 U 盘 `[I]`） | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 (`10DE:2504`)** | Ampere (GA106) | ASUS ROG STRIX X570-E GAMING（BIOS `5031`，`v3.0.2`，Windows 10 Pro `22H2 (19045)`，驱动 `621.14`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪） | **40 TFLOPS**（未提供默认基准；`RUN0001.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`，尚未测试 S3 唤醒） | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte Z490 VISION G（BIOS `F24a`，`v3.0.1`，Windows 11 Pro `26H2`，驱动 `621.47`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪） | **39 TFLOPS**（尚未测试 S3 唤醒） | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 (`10DE:2487`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS (WI-FI)（BIOS `3631`，`v3.1.1` 免 U 盘，Windows 10 Pro `22H2 (19045)`，驱动 `621.24`，Secure Boot 关闭，`ReBAR OFF`，`RUN0001.TXT`；Plan C S3 已就绪，唤醒未测） | **39 TFLOPS**（`25 -> 39`，`+56.0%`） | [@maicolstaip in #184](https://github.com/BrightRaider/universal-gpu-unlock/discussions/184) |
| **RTX 3060 12GB** | Ampere (GA106) | ASRock B450M-HDV R4.0（未提供版本、S3 或日志信息） | **38 TFLOPS**（未提供默认基准） | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **2x RTX 3060 (`10DE:2504`)** | Ampere (GA106) | ASUS ProArt Z690-CREATOR WIFI（BIOS `4701`，`v3.1.1` 免 U 盘，`AUTOINST.FLG` 同次启动安装解锁，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭，`ReBAR 16384 MiB`，链式多卡 S3，`RUN0009.TXT`，唤醒未测） | **41 + 42 TFLOPS**（未提供默认基准） | [@kgalilio in #189](https://github.com/BrightRaider/universal-gpu-unlock/discussions/189) |
| **RTX 3050** | Ampere (GA106/GA107) | MSI A520M-A PRO（未提供版本、S3 或日志信息） | **20 TFLOPS**（`11 -> 20`，`+81.8%`；仓库首台验证桌面 RTX 3050） | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | Ampere (GA107) | MSI PRO A620M-E（`MS-7E28`，BIOS `1.K5`，`v3.0.2`，Windows 11 Pro `26H1 (28000)`，驱动 `621.47`，纯 UEFI，`ReBAR 8192 MB`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，虽缺失 `EFI_ACPI_S3_SAVE_PROTOCOL` 仍已启用 Plan C S3，唤醒未测） | **21 TFLOPS**（`14 -> 21`，`+50.0%`；`RUN0001.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`，`flrs=1`） | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | Ampere (GA106) | ASUS H110M-PLUS（BIOS `4205`，`v3.0.2`，Windows 10 Pro `22H2`，驱动 `621.47`，纯 UEFI，`ReBAR N/A`，`BAR1=256 MB`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪） | **29 TFLOPS**（`18 -> 29`，`+61.1%`；`RUN0003.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`，尚未测试 S3 唤醒） | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3060 Laptop GPU** | Ampere (GA106) | ASUS ROG G513QM（版本/U 盘/驱动/S3 未报告） | **26 -> 40 TFLOPS**（`+53.8%`） | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3060 Laptop GPU (`10DE:2520`)** | Ampere (GA106) | ASUS FA507RM（BIOS `FA507RM.315`，`v3.1.1` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，**Secure Boot 开启**，`ReBAR 8192 MiB`，`RUN0004.TXT`；Plan C S3 已就绪，唤醒未测） | **40 TFLOPS**（`26 -> 40`，`+53.8%`） | [@ernesto707 in #188](https://github.com/BrightRaider/universal-gpu-unlock/discussions/188) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | MSI Katana GF76 11UD / MS-17L2（`subsys 1462:12EB`，BIOS `E17L2IMS.319`，`i7-11800H`，`v3.0.4` 免 U 盘，Windows 11 Home `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭，无独显直连混合模式/iGPU GOP，`RUN0003.TXT`，`EnableRuntimePowerManagement=0`，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`，`flrs=1`） | **25 TFLOPS**（`15.5 -> 25`，**+61.3%**） | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | Acer Nitro AN515-58 / ADL Jimny_ADH（BIOS `V2.21`，`v3.1.1-test.1` 免 U 盘，Windows 11 Home `25H2 (26200)`，驱动 `621.40`，Secure Boot 关闭，无独显直连混合模式/iGPU GOP，`RUN0001.TXT`，已修复 `v3.1.0` 的 CSM 误报，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`，`flrs=1`） | **26 TFLOPS**（未提供默认基准） | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Ampere (GA107) | Dell 07KT7V（未提供版本、U 盘、驱动、S3 与日志信息） | **25 TFLOPS**（`16 -> 25`，`+56.3%`） | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4（`i5-14600KF`） | **61.23 TFLOPS FP16 (`+104.4%`) / 61.97 TFLOPS BF16**（74% 负载保持 `60.19 BF16`） | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + 双卡（跳过 `GTX 1660 SUPER`，`ReBAR 8GB`，`S3`） | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16**（`S3 ARMED`） | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | Ampere (GA104) | ASUS ROG STRIX Z490-H GAMING（版本/U 盘/驱动/S3 未报告） | **33 -> 53 TFLOPS**（`+60.6%`） | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | Ampere (GA104) | ASUS ROG CROSSHAIR VII HERO（`v3.1.0` U 盘，截图；未提供 PCI ID、S3 与日志） | **59 TFLOPS**（`37 -> 59`，`+59.5%`；Fooocus `1.81 -> 2.57–2.59 it/s`，`16 -> 11 s`） | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | Ampere (GA104) | HP 8A98（U 盘，Windows 11 Pro `26H2`，Studio 驱动 `621.47`，64 GB 内存；未提供版本、S3 与日志） | **53 TFLOPS**（`33 -> 53`，`+60.6%`） | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **RTX 3070 Ti (`10DE:2482`)** | Ampere (GA104) | ASUS PRIME B840M-A（BIOS `1670`，`v3.1.1` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，**Secure Boot 开启**，`ReBAR 8192 MiB`，`RUN0004.TXT`；Plan C S3 已就绪，唤醒未测） | **70 TFLOPS**（`44 -> 70`，`+59.1%`） | [@ernesto707 in #187](https://github.com/BrightRaider/universal-gpu-unlock/discussions/187) |
| **RTX 3070 8GB (`10DE:2484`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS（`5600G` 核显，`ReBAR 8GB`，`GPU_UNLOCK`，关闭 Fast Boot） | **71.92 TFLOPS FP16 / 72.11 TFLOPS BF16**（对比 `36.9` `+94.6%`，`35.63 TF32`，`S3 ARMED`） | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | Ampere (GA104) | MSI MPG B550 GAMING PLUS（未报告版本、S3 或日志详情） | **65 TFLOPS**（未报告基准值） | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | Ampere (GA104) | MSI MAG X570 TOMAHAWK WIFI（`MS-7C84`，BIOS `1.K1`，`v3.0.4` -> `v3.1.0` 免 U 盘，`AUTOINST.FLG`，Windows 11 Pro for Workstations `26H2 (26300)`，驱动 `621.47`，**Secure Boot 开启**，纯 UEFI，`ReBAR 8192 MiB`，`RUN0001.TXT`/`RUN0005.TXT`，Plan C S3 已就绪，唤醒未测） | **55–56 TFLOPS**（`v3.0.4` 为 `56`，`v3.1.0` 为 `55`；未报告默认基准） | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | Ampere (GA104) | MSI MS-1544（`subsys 1462:1320`，BIOS `E1544IMS.208`，`v3.0.4` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `591.74`，纯 UEFI，`ReBAR 8192 MiB`，`150 W`，混合模式/iGPU GOP，`RUN0001.TXT`，`S0ix` FADT `0x23c4f5`） | **53 TFLOPS**（`35.6 -> 53`，**+48.9%**） | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | Ampere (GA104) | MECHREVO GM7TG7M（`i7-11800H`，`32 GB DDR4-3200`，`subsys 1D05:1147`，VBIOS `94.04.48.00.06`，BIOS `AMI N.1.07MRO06`，`v3.0.3` 免 U 盘，Windows 11 Pro `26H1 (28000.3784)`，驱动 `617.42`，`ReBAR 8192 MiB`，`125 W / 140 W`，`dGPU/MUX`，Secure Boot 关闭，Fast Boot 关闭，S3 未测） | **48 TFLOPS**（`28–31 -> 48`，未提供 `RUN*.TXT` 日志） | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Ampere (GA104) | Lenovo Legion 5 15ACH6H（`82JU`，BIOS `GKCN65WW`，`v3.0.4` 免 U 盘，驱动 `621.47`，显卡模式 `Discrete`，Secure Boot 关闭，`RUN0003.TXT`，S3 未报告） | **48.5 TFLOPS**（`30.7 -> 48.5`，`+58.0%`，7 次测试的中位数；在 `Dynamic` 模式下，`v3.0.4` 的自动安装会停止） | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS（`AM4`） | **106.05 TFLOPS FP16**（`54.76 -> 106.05`，`+93.7%`） | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | Ampere (GA102) | MSI MAG B550 TOMAHAWK MAX WIFI（`MS-7C91`，BIOS `2.C2`，`v3.0.4` 免 U 盘，**Windows Server 2022 Standard `21H2 (20348)`**，驱动 `616.92`，纯 UEFI，`ReBAR 16384 MB`，Secure Boot 关闭，`RUN0001.TXT`，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`，Plan C S3 已就绪，唤醒未测） | **100 TFLOPS**（首个确认的 Windows Server 2022 运行记录） | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | Ampere (GA102) | ASRock Z390 Taichi Ultimate（BIOS `L4.34H`，`v3.0.1`，Windows 11 23H2，驱动 `621.47`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，`Driver0000` 部署于 `GPU_UNLOCK`，S3 已就绪） | **87 TFLOPS**（自动忽略 GT 710；S3 唤醒未测） | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | 笔记本 UEFI（混合输出，`ReBAR 16GB`，`155 W` TGP） | **73.72 TFLOPS FP16**（`7.00x` CUDA，`0%` 预负载；CLI `70.70` / `76.34` BF16） | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Ampere (GA104) | Alienware m15 R6（`v3.1.0` 免 U 盘，`AUTOINST.FLG` 同次启动安装解锁，Windows 11 Home `25H2 (26200.10253)`，Studio 驱动 `621.47 WHQL`，关闭混合输出，`ReBAR 16384 MB`，Secure Boot 关闭，`RUN0001.TXT`，Plan C S3 已就绪，唤醒未测） | **52 TFLOPS**（`32 -> 52`，**+62.5%**） | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **RTX 3080 Laptop GPU (`10DE:249C`)** | Ampere (GA104) | Acer Nitro AN515-45（`CZ Scala_CAS`，BIOS `V1.14`，`v3.1.1-test.1`，Windows 10 IoT Enterprise LTSC 2021，驱动 `596.49`，Secure Boot 关闭，无 MUX） | **42 TFLOPS**（未提供默认基准） | [@NhatHuyNguyen in #135](https://github.com/BrightRaider/universal-gpu-unlock/issues/135) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS**（`64.5 -> 119.0`，`+84.5%`） | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS TUF GAMING Z490-PLUS（未提供版本、S3 与日志细节） | **65 -> 99 TFLOPS**（`+52.3%`，内置测速；后续复测 `98 TFLOPS`）· 14 秒视频 `14 -> 11 分钟`（快约 `21%` / `1.27×`） | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **RTX 3090 24GB** | Ampere (GA102) | MSI PRO Z790-P WIFI（`v3.1.0`，用 U 盘安装，运行时免 U 盘） | **122.6 TFLOPS**（未提供默认基准） | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER（`3960X`） | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | Ampere (GA102) | ASUS TUF GAMING B850-PLUS WIFI（未提供版本、S3 或日志细节） | **108 TFLOPS**（未提供默认基准） | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING（`5800X3D`） | **105.10 TFLOPS** | 社区实测验证 |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | Ampere (GA102) | ASRock B650E Phantom Gaming WiFi（`v3.0.1` U 盘，Windows 11，驱动 `621.47`，纯 UEFI，`ReBAR 关闭 (256 MB)`，缺少 `EFI_ACPI_S3_SAVE_PROTOCOL` 下 Plan C S3 仍已就绪） | **104.0 TFLOPS**（`96%`；`RUN0001/2/4` 通过） | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MEG X399 CREATION（MS-7B92，BIOS `1.46`，`v3.0.4` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，纯 UEFI，`ReBAR 32768 MiB`，Secure Boot 开启，`RUN0001.TXT`，S3 未报告） | **104 TFLOPS**（未提供默认基准） | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MPG X570 GAMING PRO CARBON WIFI（`MS-7B93`，BIOS `1.P0`，`v3.1.0` 免 U 盘，`AUTOINST.FLG` 同次启动安装解锁，Windows 10 Pro `22H2 (19045)`，驱动 `581.15`，**Secure Boot 开启**，`ReBAR 关闭 (256 MB)`，链式多卡 S3 `0x9e000`+`0x9d000`，`RUN0001.TXT`，唤醒未测） | **107 + 103 TFLOPS**（未提供默认基准） | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P（`i7-10700`） | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16**（`+102%`） | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | Ampere (GA102) | MSI MPG Z790 CARBON WIFI（`MS-7D89`，BIOS `1.90`，`v3.0.3`，Windows 11 Pro `26H2`，驱动 `621.40`，Secure Boot 开启，免 U 盘，`RUN0003.TXT`，S3 Plan C 已就绪） | **124 TFLOPS**（未报告默认值，S3 唤醒未测） | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **双卡：HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | Ampere (GA102 + GA104) | HUANANZHI X99-QD4 rev.1.0（BIOS `5.11`，**自行修改** `v2.6.0`/`v3.1.0` U 盘，*官方版本从 `v3.1.1` 起收录 `0x220D`；本地修改了 `gpu_device_ids.h` 与 `multi_gpu.c`，Windows 11 Pro `25H2 (26200)`，驱动 `621.40`，Secure Boot 关闭，`ReBAR N/A`，跳过 `CMP 30HX 0x2189`，`RUN0001.TXT`） | **71.92 TFLOPS FP16**（`CMP 90HX`，`69.1` BF16，`34.6` TF32，`12.5` FP32，`5.74x`） / **37.92 TFLOPS FP16**（`3060`，`39.4` BF16，`18.8` TF32，`6.0` FP32，`6.28x`）——来自 `v2.6.0` 控制面板截图；正文另记 `33 TFLOPS` | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 4060 8GB** | Ada (AD107) | 台式机（`v2.3.2`） | ComfyUI 与 Topaz 实测提速 **+30%+**（受 8 GB 显存限制，无 OOM） | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B550M Pro4（BIOS `P4.00`，`v3.0.1` 日志 / `v3.0.2` 更新，Windows 11 Pro `26H2`，驱动 `621.24`，纯 UEFI，`ReBAR 8192 MiB`，Secure Boot 开启并导入 `AdaUnlock_SecureBoot.cer`，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪；`manage-bde -off` 解密加密分区后恢复正常） | **48 TFLOPS**（`30 -> 48`，`+60.0%`；S3 唤醒未测） | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | MSI PRO B650M-P（`MS-7E27`，BIOS `1.J3`，`v3.0.1`，Windows 11 26H2，驱动 `621.40`，纯 UEFI，`ReBAR 8192 MiB`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`） | **46 TFLOPS**（`29 -> 46`，`+58.6%`；`RUN0002.TXT` 未启用 S3） | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | Gigabyte Z790 GAMING X AX（BIOS `F18b`，`v3.0.1` -> `v3.0.2`，Windows 11 Pro Dev `29728`，驱动 `621.47`，纯 UEFI，`ReBAR 关闭` -> `ReBAR 开启`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，缺少 `EFI_ACPI_S3_SAVE_PROTOCOL` 下 Plan C S3 仍已就绪） | **45 TFLOPS**（`v3.0.1` 下 `28 -> 45`；开启 `ReBAR` 并在 `v3.0.2` 下实测睡眠唤醒后 `29 -> 45`，`RUN0011.TXT`） | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B760M PG Lightning/D4（BIOS `12.02`，`v3.0.2`，Windows 11 Pro `26H2`，驱动 `621.47`，Secure Boot 开启，免 U 盘 / `GPU_UNLOCK`，BIOS `Fast Boot` 必须关闭——`Ultra Fast Boot` 会触发 `Alive() graph=0` / `SS0=0x0` 时序竞争；Plan C S3 已就绪） | **~46 TFLOPS**（`~28 -> ~46`，`~+64%`；尚未测试 S3 唤醒） | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | Ada (AD104) + Turing (TU106) | ASUS ROG Strix B550（`5900X`，`v2.5.0`，混插双卡，`GPU_UNLOCK`，冷/热启动正常） | **64.9 -> 88.6 TFLOPS**（`90.7` BF16，`+36.5%`） / **23.2–24.5 -> 37.8 TFLOPS**（`+54–63%`） | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070** | Ada (AD104) | Gigabyte B650 EAGLE（未提供版本、U 盘、驱动、S3 与日志信息） | **91 TFLOPS**（未提供默认基准） | [@danieldanutz64-afk in #194](https://github.com/BrightRaider/universal-gpu-unlock/discussions/194) |
| **RTX 4070 12GB** | Ada (AD104) | 未提供（无主板、版本、S3 或日志信息） | **89 TFLOPS**（`58 -> 89`，`+53.4%`；Unsloth 提示词读取体感更快） | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | Ada (AD104) | 未提供主板（`v3.0.4` 免 U 盘，Windows 10 Home `22H2 (19045)`，驱动 `616.64`，Secure Boot 关闭，`RUN0002.TXT`，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`，虽缺失 `EFI_ACPI_S3_SAVE_PROTOCOL` 仍已启用 Plan C S3，唤醒未测） | **84 TFLOPS**（未报告默认基准） | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | Ada (AD104/AD106) | MSI B650（纯 UEFI，`ReBAR 8192 MiB`，`PCIe Gen4 x8`） | **76.0 TFLOPS**（用户反馈几乎翻倍；`0x2788` 于 `v2.3.1` 后补充） | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Ada (AD106) | Gigabyte Z790 EAGLE AX（BIOS `F9b`，`v3.0.2`，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，纯 UEFI，`ReBAR 关闭 (256 MB)`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪） | **65 TFLOPS**（未提供默认基准；`RUN0001.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`，尚未测试 S3 唤醒） | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 16GB (`10DE:2803`)** | Ada (AD106) | MSI B450 GAMING PRO CARBON MAX WIFI（显卡：技嘉 WINDFORCE OC，`MS-7B85`，BIOS `2.20`，`v3.1.0` U 盘，Windows 10 Enterprise `22H2 (19045)`，驱动 `610.74`，`ReBAR 关闭 (256 MB)`，Secure Boot 关闭，`RUN0002.TXT`，`PLM=OPEN`，`SS0=8/8`，`SS1=ovr:1x`） | **67 TFLOPS**（`44 -> 67`，**+52.3%**） | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **2x RTX 4060 Ti (`10DE:2803`)** | Ada (AD106) | Gigabyte Z490 AORUS ULTRA-GU（BIOS `F24c`，`v3.1.1` 免 U 盘，`AUTOINST.FLG` 同次启动安装解锁，Windows 11 Pro `26H2 (26300)`，驱动 `621.24`，Secure Boot 关闭，`ReBAR 16384 MiB`，链式多卡 S3，`RUN0001.TXT`，唤醒未测，见 [#177](https://github.com/BrightRaider/universal-gpu-unlock/issues/177)） | **68 + 68 TFLOPS**（每张 `44 -> 68`，`+54.5%`） | [@DanMike in #191](https://github.com/BrightRaider/universal-gpu-unlock/discussions/191) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | Ada (AD104) | HP 8C76（BIOS `F.20`，`v3.0.2`，Windows 11 Pro `26H2 (26300)`，驱动 `621.01`，纯 UEFI，`ReBAR 开启 (16384 MB)`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪；FADT 声明 Modern Standby `S0ix` `0x20c4e5`） | **85 TFLOPS**（未提供默认基准；`RUN0001.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`） | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | Ada (AD104) | ASUS GU605MZ（BIOS `GU605MZ.329`，`v3.1.1` 免 U 盘，Windows 11 Home SL `25H2 (26200)`，驱动 `621.47`，Secure Boot 关闭，`ReBAR 16384 MiB`，显卡模式 `Standard`，不是 `Ultimate`，`RUN0001.TXT`；Plan C S3 已就绪，唤醒未测） | **67 TFLOPS**（`44 -> 67`，`+52.3%`） | [@Sciberrasluke in #182](https://github.com/BrightRaider/universal-gpu-unlock/discussions/182) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | Ada (AD103) | ASUS GX650PY（BIOS `GX650PY.324`，`v3.1.0` 免 U 盘 `AdaUnlockDxe.efi`，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭，开启**保持显卡唤醒**：`RMDisableRtd3=1`，`EnableRuntimePowerManagement=0`，`root_port_d3cold_protected=true`，`AC ASPM=0`，已转换非恒等 IOVA，`S0ix` FADT `0x23c5b5`，`RUN0002.TXT`，`TRANSACTION OK`） | **96 TFLOPS**（`63 -> 96`，**+52.4%**；首次在真实硬件上确认 `v3.1.0` 的“保持唤醒并重启”，解决 [#104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104) 的 `E11`） | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | Ada (AD106) | ASUS G614JI（BIOS `G614JI.334`，`v3.0.2`，Windows 11 Home `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭，免 U 盘 / `GPU_UNLOCK`，Plan C S3 已就绪；FADT 声明 Modern Standby `S0ix` `0x23c4f5`） | **65.8–66.1 TFLOPS**（未提供默认基准；`RUN0010.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`；误报 `E17` 已在 `v3.0.3` 中修复） | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Ada (AD106) | Dell 0PHRDD（BIOS `1.35.0`，`v3.0.4` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，Secure Boot 关闭，混合模式/iGPU GOP，[#111](https://github.com/BrightRaider/universal-gpu-unlock/issues/111) 中附 `RUN0012.TXT`，`S0ix` FADT `0x20c4f5`） | **31 TFLOPS**（`25 -> 31`，**+24.0%**；`v3.0.4` 解决了 `E11` 回退） | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB (`10DE:28A0`)** | Ada (AD107) | Monster Tulpar T5 v23.1.2（InsydeH2O BIOS，`ReBAR 8GB`，`115 W`） | **53.93 TFLOPS FP16 / 51.0 TFLOPS BF16**（CUDA `6.56x`，`D3cold: PROTECTED`） | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB (`10DE:28E0`)** | Ada (AD107) | ASUS ROG Zephyrus G16 GU605MV（`MSHybrid`，`ReBAR 8GB`） | **53.79 TFLOPS FP16 (`+66.7%`) / 54.38 TFLOPS BF16 (`+68.8%`)**（对比 `32.27` / `32.21` 基准） | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | Ada (AD107) | ASUS FA607NUQ（BIOS `FA607NUQ.300`，`v3.0.2`，Windows 11 Home Single Language `26H2 (26300)`，驱动 `621.47`，移除 BitLocker 加密的 `GPU_UNLOCK` 并关闭 Secure Boot 后解锁） | **41 TFLOPS**（未提供默认基准或日志） | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | Ada (AD107) | RPL Sportage_RTH（应用截图显示 `Update to 3.0.3`，即 `≤ v3.0.2`；未提供 PCI ID、S3 与日志） | **43 TFLOPS**（`21 -> 43`，`+104.8%`） | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | Ada (AD106M) | HP 8DCD（`subsys 8DCD103C`，BIOS `F.08`，`v3.1.0` 免 U 盘，Windows 11 Home Single Language `26H2 (26300)`，驱动 `621.47`，`30 W`，Secure Boot 关闭，混合模式/iGPU GOP，[#149](https://github.com/BrightRaider/universal-gpu-unlock/issues/149) 中附 `RUN0001.TXT`，`TRANSACTION OK`） | **21 TFLOPS**（`16.5 -> 21`，**+27.3%**；此前一次启动出现 `E11` 回退，21 TFLOPS 那次启动没有日志） | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7（`9800X3D`） | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | ASUS ROG STRIX X670E-A GAMING WIFI（BIOS `4104`，`v3.0.4`，Windows 11 Pro `26H2 / 26320`，驱动 `621.47`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，`Driver0000` 部署于 `GPU_UNLOCK`，`RUN0001.TXT`，S3 Plan C 已就绪） | **146 TFLOPS**（未报告默认值，S3 唤醒未测） | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | Gigabyte X870E AORUS ELITE WIFI7（BIOS `F4a`，`v3.1.1`，Windows 11 Pro `26H2 / 26300`，驱动 `621.14`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，`Driver0000` 部署于 `GPU_UNLOCK`，`RUN0001.TXT`，S3 Plan C 已就绪） | **95 -> 138 TFLOPS**（`+45.3%`，S3 唤醒未测） | [@ave-satanas in #195](https://github.com/BrightRaider/universal-gpu-unlock/discussions/195) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | MSI X370 GAMING PLUS（`MS-7A33`，BIOS `5.LA`，`v3.0.1`，Windows 11 25H2，驱动 `621.47`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 开启，`Driver0000` 部署于 `GPU_UNLOCK`，S3 已就绪） | **96 -> 137 TFLOPS**（`+42.7%`，S3 唤醒未测） | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | Ada (AD103) | ASUS TUF GAMING X670E-PLUS WIFI（BIOS `2613`，`v3.0.1`，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，Secure Boot 开启，免 U 盘 / `DXE-DRIVER`，Plan C S3 已就绪） | **135 TFLOPS**（未提供默认基准；`RUN0039.TXT` 已验证，`PLM=OPEN`，`SS0=8/8`，尚未测试 S3 唤醒） | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Ada (AD104) | Gigabyte B550 AORUS MASTER（BIOS `F19a`，`v3.1.0` 免 U 盘 `AdaUnlockDxe.efi`，Windows 11 Pro `26H2 (26300)`，驱动 `617.14`，Secure Boot 关闭，`RUN0004.TXT`，找到 `EFI_ACPI_S3_SAVE_PROTOCOL`，Plan C S3 已就绪，唤醒未测） | **98 TFLOPS**（未提供默认基准；首个确认的 `RTX 4070 SUPER`） | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1（`i9-13900K`） | **255.0 TFLOPS**（`+59.4%`，ComfyUI `+15–25%`） | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI（`7800X3D` 核显） | **255.0 TFLOPS FP16**（`165 -> 255`，`+54.5%`，多硬盘 ESP、无头计算与 S3） | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | MSI MAG X870 TOMAHAWK WIFI（`MS-7E51`，BIOS `1.A24`，`Ryzen 7 9800X3D`，`v2.5.0`，Windows 11 纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，Secure Boot 开启） | **274.8 TFLOPS**（未提供默认基准；USB `[I]` 回退循环问题见 `#45`） | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | Ada (AD102) | ASUS ROG STRIX X870E-E GAMING WIFI（BIOS `2604`，`v3.1.0` 免 U 盘，Windows 11 Pro `26H2 (26300)`，驱动 `621.47`，`ReBAR 32768 MiB`，`600 W`，Secure Boot 关闭，`#173` 信息；后续一次启动在 [#173](https://github.com/BrightRaider/universal-gpu-unlock/issues/173) 报 `E12`） | **272.1 TFLOPS**（`170 -> 272`，`+60.0%`；AI 核心达 `99%`，控制面板 `RUN0006.TXT`） | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **ASUS ROG RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASRock Phantom Gaming X870E Nova WiFi（`Ryzen 9 9950X3D`，`v2.4.1`，Windows 11 纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，`600 W`，S3 未测） | **237.64–253.06 TFLOPS**（`140.57 -> 237.64 / 239.90 / 253.06`，峰值 `+80.02%`；各次运行条件与 FP32 吞吐量有波动） | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ROG MAXIMUS Z690 EXTREME（BIOS `4601`，`v3.0.2` U 盘，Windows 11 Pro `26H2`，驱动 `621.47`，纯 UEFI，`ReBAR 32768 MiB`，Secure Boot 关闭） | **244 TFLOPS**（未提供默认基准；`RUN0002.TXT` 已验证） | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | Ada (AD102) | ASUS TUF GAMING B760M-PLUS II（未提供版本、U 盘、驱动、S3 与日志等细节） | **245 TFLOPS**（未提供默认基准） | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | Gigabyte Z790 AORUS ELITE AX（BIOS `FQb`，`v3.0.3` 免 U 盘 `AdaUnlockDxe.efi`，Windows 11 Pro `26H2` `26300`，驱动 `621.47`，关闭 Secure Boot，虽缺失 `EFI_ACPI_S3_SAVE_PROTOCOL` 仍已启用 Plan C S3，唤醒未测） | **240 TFLOPS**（未提供默认基准；`RUN0002.TXT` 已验证） | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X570 GAMING PLUS（未提供版本、S3 与默认基准细节） | **238 TFLOPS**（未提供默认基准） | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 HERO（未提供版本、S3 或日志细节） | **237 TFLOPS**（未提供默认基准） | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG STRIX B650E-F GAMING WIFI（未提供版本、S3 与默认基准细节） | **256 TFLOPS**（未提供默认基准） | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 DARK HERO（未提供版本、S3 与默认基准细节） | **259 TFLOPS**（未提供默认基准） | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ProArt Z790-CREATOR WIFI（BIOS `3301`，`v3.0.3` U 盘 `[U]`，Windows 11 IoT LTSC `24H2` `26100`，驱动 `621.47`，纯 UEFI，`ReBAR 32768 MiB`，关闭 Secure Boot，`RUN0002.TXT`，未启用 S3） | **252 TFLOPS**（未提供默认基准） | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB** | Ada (AD102) | 混合核显与多屏 UEFI | 多屏交接与 LoRA 训练提速验证 | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE 工作站** | 多路 Xeon | ASPEED AST2500 BMC / IPMI | 多控制台隔离验证 | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

> [!NOTE]
> **其他 `v2.1.5` 之前的 Turing 记录（`CMP 40HX` / `TU104-150`）：** **RTX 2060** 现已在 `v2.3.4` + GSP 模式下实测解锁验证（[Discussion #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38)）；而早期 `v1.8.x` 对 **CMP 40HX（`0x1F0B`，[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29)）** 与 **RTX 2060 `TU104-150`（`0x1E89`，[#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20)）** 仅测试了 `v2.1.5` 解锁修复前的预引导识别，目前仍在 [#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15) 等待配合 `EnableGpuFirmware=1` 的复测数据。对于 **CMP 40HX（`10DE:1F0B`）**，本仓库仅提供计算解锁（`SS0`/`SS1`）；针对 CMP 40HX 专属限制（RT 核心、PCIe Gen3、显示输出），我在此直接指向 [Cyridd/cmpunlocker](https://github.com/Cyridd/cmpunlocker)。

> [!TIP]
> 以上数据均在 Windows 下使用本工具的测速功能（`v3.0.0` 之前为 `Check-GPU-Unlock.bat`）实测获得，目前的结果来自 PyTorch。从 `v3.0.0` 起，没有 Python 也能测速。它完成相同的计算任务，因此其 TFLOPS 可与此表比较（目前仅在 RTX 4090 上对比过）。欢迎在 Discussions 或 Issues 分享新设备实测记录。

</details>

---

## 你的显卡能提升多少

大致来说：RTX 30 的 AI 速度接近原来的两倍，RTX 40 大多快 55% 到 85%，RTX 20 约快 50% 到 65%。数值由显卡用户在同一张卡上于解锁前后实测，单位 TFLOPS（`FP16`）：

| 显卡 | 解锁前 | 解锁后 | 提升 | 来源 |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090** | 165.0 | **255.0** | **+55%** | [#8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **RTX 4080 SUPER** | 113.3 | **209.4** | **+85%** | gpu-unlock-ada #100 |
| **RTX 4080** | 100.5 | **185.5** | **+85%** | nv-uefi-unlocker #53 |
| **RTX 4070 Ti SUPER** | 87.8 | **158.6** | **+81%** | gpu-unlock-ada #163 |
| **RTX 4070 Ti** | 79.3 | **146.1** | **+84%** | gpu-unlock-ada #77 |
| **RTX 4070 SUPER** | 69.0 | **122.8** | **+78%** | gpu-unlock-ada #146 |
| **RTX 4070** | 64.9 | **88.6** | **+37%** | [#47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 Ti** | 45.6 | **77.4** | **+70%** | nv-uefi-unlocker #87 |
| **RTX 4060** | 30 | **48** | **+60%** | [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 Laptop** | 32.3 | **53.8** | **+67%** | [#39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 3090 Ti** | 65.6 | **132.4** | **+102%** | [#495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090** | 73.0 | **122.8** | **+68%** | KohakUnlock |
| **RTX 3080 Ti** | 64.5 | **119.0** | **+84%** | [#12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080** | 54.8 | **106.1** | **+94%** | [#17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3070 Ti** | 33.7 | **72.0** | **+114%** | nv-uefi-unlocker #194 |
| **RTX 3070** | 36.9 | **71.9** | **+95%** | [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti** | 30.0 | **61.2** | **+104%** | [#22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060** | 24.2 | **47.0** | **+94%** | [#24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3050** | 18 | **29** | **+61%** | [#84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3050 Laptop** | 16.0 | **29.1** | **+82%** | nv-uefi-unlocker #188 |
| **RTX 2080 Ti** | 58.7 | **95.0** | **+62%** | nv-uefi-unlocker #125 |
| **RTX 2080 SUPER** | 46.0 | **68.0** | **+48%** | nv-uefi-unlocker #14 |
| **RTX 2070** | 36.0 | **60–63** | **+67–75%** | nv-uefi-unlocker |
| **RTX 2060** | 26.4 | **40.0** | **+52%** | [#38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

来源为项目名称时，表示该卡使用的是其他解锁工具。各项测试略有不同，因此请比较提升幅度，而不是 TFLOPS 数值。在实际软件中提升通常会小一些，例如 RTX 3060 上的 ComfyUI 约为 45%。

## 性能实测参考（RTX 4090）

| 工作负载 / 测试项 | 原厂状态 | UEFI 解锁后 | 实测变化 |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev 生图采样** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **提速 +64.2%** |
| **MiniMax-H3 视频 DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **提速 +36.3%** |
| **FP16 AI 矩阵计算（$4096^2$）** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** *（L2 缓存甜点区）* |
| **BF16 -> FP32 AI 矩阵计算（$8192^2$）** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12.1%** |
| **FP32 CUDA 浮点算力** | 51.3 TFLOPS | **48.7 TFLOPS** | **原厂持平** *（不影响游戏）* |
| **VRAM 显存拷贝带宽** | 733.4 GB/s | **707.2 GB/s** | **原厂持平** |

- **为什么 AI 明显提速（而游戏性能不变）：** NVIDIA 仅在固件中限制了现代 AI 训练与图像/视频生成常用的混合精度矩阵累加（`FP16/BF16 -> FP32`），传统游戏使用的 `FP32` 着色器与显存带宽保持原厂不变。*（开启 `torch.backends.cudnn.benchmark = True` 或 ComfyUI 自动调优通常还能额外带来 **+15% 至 +35%** 提速。）*
- **更省电也更快的能效甜点（锁频 + 降压优于砍功耗墙）：** 相比单纯拉低功耗上限，在**控制面板**中点击 **平衡** 或 **最省电**（目标 `2450` / `2300 MHz`，按 15 MHz 步进对齐到 RTX 4090 的 `2445` / `2295 MHz` 等档位）限制最高加速频率，并配合温和的 **降压（Undervolt，约 `975 mV`）**，能明显提高每瓦效率。实测在 RTX 4090 长时视频渲染中，**平衡** 比 `70%` 功耗墙快 **66 秒**，而 **最省电** 仍快 **34.6 秒** 且总耗电量更低；玩游戏前点击 **游戏 / 默认** 即可恢复。*（完整技术记录见 [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting)。）*

<details>
<summary><b>RTX 4090 能效实测对比表：锁 SM 频率 vs. 砍功耗墙（MiniMax-H3，约 <code>975 mV</code> 降压 + <code>+600 MHz</code> 显存）</b></summary>
<br>

| 方案（`10.1s` / `242` 帧） | CLI / 控制面板预设 | 渲染耗时 | 平均整卡功耗 | 单视频耗电 | 对比 `450 W` 默认 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **默认功耗墙（`100%`）** | `450 W` (`-pl 450`) | `6m 24s` (`384.38 s`) | `411.4 W` | `43.93 Wh` | 基准 |
| **平衡（`2450 MHz` 锁频）** | `-lgc 210,2450` (*平衡 / `--sweetspot`*) | **`6m 36s`** (`396.35 s`) | `370.8 W` | **`40.89 Wh`** | **耗时 `+3.1%`，省电 `-6.9%`**（比 `70%` 功耗墙快 **`66s`**） |
| **最省电（`2300 MHz` 锁频）** | `-lgc 210,2300` (*最省电 / `--efficiency`*) | **`7m 08s`** (`427.89 s`) | `325.6 W` | **`38.74 Wh`** | **耗时 `+11.3%`，省电 `-11.8%`**（比 `70%` 功耗墙快 **`34.6s` 且更省电**） |
| **`70%` 功耗墙** | `315 W` (`-pl 315`) | `7m 42s` (`462.48 s`) | `307.0 W` | `39.44 Wh` | 耗时 `+20.3%`，省电 `-10.2%`（频繁触发 `SW Power Cap` 导致掉频抖动） |

> [!TIP]
> 在控制变量（`1184x896`、通用 **约 `975 mV` V/F 降压曲线**、`+600 MHz` 显存超频）下测得；`+600–700 MHz` 显存可加快采样约 `3.5–4.5%`，而 `>= +800 MHz` 会因 GDDR6X ECC 校验反而变慢。游戏前点击 **游戏 / 默认**（`nvidia-smi -rgc`）即可恢复。

</details>

<details>
<summary><b>技术原理与工作负载加速说明</b></summary>

- **寄存器、`cuBLASLt` 与 `-lgc` 技术细节：** `FUSE_SS_FMLA32` 限制 `FMLA32`（`FP16/BF16 -> FP32`），而纯 `FMLA16`（`FP16 -> FP16`）原厂未限速（测速时会直接校验 `FMLA32/FMLA16` 比值；`cudnn.benchmark = True` 可绕开保守的 `cuBLASLt` 启发式选择）。**平衡**（`--sweetspot`）/ **最省电**（`--efficiency`）在底层调用 `nvidia-smi -lgc`（例如 RTX 4090 为 `210,2450` / `210,2300`，可选搭配 `+600–700 MHz` 显存），**游戏 / 默认** 则执行 `-rgc` 解除锁频。

- **为什么 $4096 \times 4096$ 矩阵提升最明显（+58.1%）？** AD102 拥有 **72 MB L2 缓存**，$4096^2$ FP16 分块可完整驻留片内 L2（>3.5 TB/s，纯计算受限），而 $16384^2$ 会溢出至外部 GDDR6X 显存。实际 AI 训练与扩散采样刚好把张量切在 $1024$–$4096$ 区间。
- **为什么 `Q4` 量化 LLM 文本生成（Decode）几乎不提速（约 0–5%）？** 单路 `Q4`/`Q4_K_M`/`MoE` Decode 与显存受限滤镜主要取决于未变化的 **VRAM 带宽**（`0%` 变化）；**BF16/FP16 训练**、**ComfyUI / FLUX / 视频 DiT** 与 **长文本 Prefill** 会跑满 Tensor Core 并大幅提速。

</details>

---

## 安全模式与反作弊

- **纯内存修改（`0` VBIOS 刷写）：** 不会对显卡写入任何永久改动，完全断电关机即恢复出厂状态；内置启动标记（`ATTEMPT.FLG`）会在异常中断后自动回退，防止卡死重启。
- **官方原版驱动：** 直接兼容未修改的 NVIDIA Game Ready / Studio 驱动。控制面板与命令行会自动检测后台 GPU 负载（`> 15%`），避免误报。
- **休眠与笔记本辅助：** 程序中的开关可以在开始菜单中显示 Windows **S4 休眠**（休眠功耗 `0 W`）、隐藏睡眠，并保持显卡唤醒（**Idle Guard**，控制面板中也有），防止混合模式笔记本在空闲时重置解锁。程序只在有用的电脑上显示相应的开关。*（注意：在笔记本上保持 Idle Guard 开启会阻止独立显卡进入 `D3cold` `0 W` 断电状态，从而增加纯电池空载耗电——外出使用电池时可在控制面板中一键关闭。）*

### 安全启动与反作弊

- **不玩内核反作弊游戏（最简单）：** 在 BIOS 中关闭 **Secure Boot**（设为 Disabled 或 Other OS）。
- **保持开启 Secure Boot（Windows 11）：** 在 BIOS 的 **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** 中**追加（Append）**导入 `AdaUnlock_SecureBoot.cer`（程序会把该文件放到你的电脑或 U 盘上）并保存（`F10`）。如果 BIOS 先询问是否加载出厂密钥，请选择 **No**：**Yes** 只会加载出厂密钥。如果你的 BIOS 没有密钥管理功能（例如某些笔记本电脑），则只有关闭 Secure Boot 才能解锁。MOK 密钥不起作用，因为电脑会直接启动我的文件。*（切勿删除原厂密钥。）*
- **BitLocker 自动加密与 `E02` 提示（[#53](https://github.com/BrightRaider/universal-gpu-unlock/issues/53)）：** 如果开启 Secure Boot 时 Windows 会自动用 BitLocker 加密新建的 `GPU_UNLOCK` 分区，请在程序中点击**移除解锁**，**关闭 Secure Boot** 后重新安装，之后再**重新开启**（保留 `db` 中的 `AdaUnlock_SecureBoot.cer`）。如果 Windows 重启后出现 `E02`，请尝试**彻底关机后再重新开机**。
- **Riot Vanguard（《无畏契约》/《英雄联盟》）：** 保持 Secure Boot 开启*（仅当被拦截时追加 `AdaUnlock_SecureBoot.cer`）*，设置一次解锁，然后不插 U 盘，通过 **Windows Boot Manager** 正常启动。无驱动补丁、内核 Hook 或运行时注入。*（EAC、BattlEye 与 Ricochet 尚未做系统性测试。）*

<details>
<summary><b>Vanguard、睡眠底层与架构补充说明</b></summary>

- **S4 休眠与第三方 `ReBarDxe` 注意事项：** 纯寄存器解锁配合 S4 休眠（休眠状态 `0 W`）已在部分设备上验证，但若同时加载第三方 pre-boot `ReBarDxe` 补丁（`0x610`/`0xBC0`）再使用 S4 休眠可能触发 `Kernel-Power 41`。Idle Guard 仅对交流电源关闭 PCIe ASPM（`ASPM=0`），但会在注册表中全局写入 `RMDisableRtd3=1` 和 `EnableRuntimePowerManagement=0` 及移动端母 PCIe Root Port `D3cold` 禁用（`D3ColdSupported=0`、`D3ColdEnabled=0`、`PnPCapabilities=24`）——需要最长电池续航时可在控制面板或程序中一键关闭。
- **S3 睡眠 + Vanguard：** 在 **Secure Boot 开启**（`Confirm-SecureBootUEFI: True`）且 `vgk` / `vgtray` / Riot Client 运行下，免 U 盘重启（**224.52 TFLOPS**）与 ACPI S3 唤醒（**221.19 TFLOPS**）均已验证通过。稳定保持需 BIOS 开启传统睡眠模式（**ACPI S3 / Suspend to RAM**）；**现代待机（`S0ix`）** 请在睡眠后重启（**S4 休眠**可按需选用）。
- **快速启动（Fast Startup）：** 若意外断电触发 `0xC00000D4` 导致 `vgk.sys` 暂停，执行一次正常 Windows **重启（Restart）**（跳过 `hiberfil.sys`）即可。
- **架构文档：** [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md) · [DOCUMENTATION.md](../DOCUMENTATION.md)

</details>

---

## 编译、测试与文档

需要安装 Visual Studio 2022 C++ Build Tools (x64)；`src\Build-Gpu-Unlock-Cli.ps1` 另需 Rust MSVC 工具链（`cargo`）。所有自动化主机测试均模拟 UEFI、存储与 `nvidia-smi`。

| 命令 | 说明 |
| :--- | :--- |
| `src\Build-Experimental-MSVC.ps1` / `src\Build-Dxe-Driver.ps1` | 编译 `BOOTX64.EFI` 与 `AdaUnlockDxe.efi`（有维护者签名密钥时自动更新 `bin\`）。 |
| `src\Build-Gpu-Topology-Diagnostic.ps1` | 编译只读 PCIe 拓扑诊断 EFI。 |
| `src\Build-Gpu-Unlock-Cli.ps1` | 运行 `src\win` Rust 单元测试并编译更新 `bin\gpu-unlock.exe`（`preflight`、`status`、`telemetry`、`power`、`speed`、`verify`、`logs`、`topology`、`install`、`uninstall`、`tweak`、`qr`）以及 `Universal-GPU-Unlock.exe`（窗口程序）。 |
| `tests\Run-MsvcHostTests.ps1` | 运行全部 **15** 套 MSVC 主机单元测试（UEFI NVRAM、DXE、CSM、发现、S3、BAR0 保护、Turing DMACTL/解锁）。 |
| `tests\Run-WindowsHostTests.ps1` | 运行分区、U 盘与撤销的 PowerShell 模拟测试，以及原生 `gpu-unlock.exe` CLI 回归测试。 |
| `python -m unittest discover -s tests -p "test_*.py" -v` | 运行控制台与日志对比单元测试（`-lgc`、`CARD_PROFILES`、唤醒重设、PLM、三语 i18n、`compare_run_logs.py`）。 |
| `python tests\check_docs.py` | 检查文档中的失效本地链接、缺失的标题以及没有说明的错误编号。 |

- **DXE 安全开关与排查工具（`v2.6.0`）：** `AdaUnlockDxe.efi` 支持持久化开关 `\GPU-UNLOCK\DISABLE.FLG`、开机早期按 `ESC` 单次跳过，以及连续 3 次未完成启动后通过 `\GPU-UNLOCK\DXE_PEND.CNT` 自动停用。可在 Windows 下通过程序中的**每次启动都解锁**开关或 `gpu-unlock.exe tweak auto-unlock pause|resume` 暂停和重新开启自动解锁，运行 `bin\gpu-unlock.exe status [--json]` 查看只读状态清单，并用 `tools\compare_run_logs.py` 对比两份 `RUN*.TXT` 日志。
- **错误编号（`v3.0.0`）：** 需要处理问题时，启动菜单、检查程序和安装程序会显示 `E01` 到 `E22`。**[项目页面](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#help)** 对每个编号都有说明。
- **后台不运行任何程序（`v3.0.0`）：** 设置完成后，Windows 中不会留下本工具的程序或开机启动项。想知道显卡是否已解锁，打开程序即可。只有“睡眠后重新应用”会添加一个计划任务，而且仅在你开启时。
- **文档与版本：** **[DOCUMENTATION.md](../DOCUMENTATION.md)**（英文完整技术文档）· **[CHANGELOG.md](../CHANGELOG.md)** · **[ROADMAP.md](ROADMAP.md)**（[GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)）· CI：`.github/workflows/gpu-topology-diagnostic.yml`。

<details>
<summary><b>仓库目录结构</b></summary>

```text
├── bin/                         <- 已签名的 BOOTX64.EFI、AdaUnlockDxe.efi、gpu-unlock.exe 及随附文档
├── assets/                      <- Ada (AD102)、Ampere (GA102) 与 Turing (TU102) 固件负载
├── src/                         <- C/汇编固件、src\win\ Rust CLI、编译及 Build-Release-Zip.ps1 脚本
├── tests/                       <- 模拟 UEFI 的 C 主机测试、PowerShell 与 Python 单元测试
├── docs/                        <- 多语言 README、白皮书、归档与截图
├── Universal-GPU-Unlock.exe     <- 唯一需要打开的文件：设置、U 盘、测速、开关、日志、移除
├── older/                       <- v2.6.0、v2.5.0 和 v2.4.1 的启动文件，用于换回旧版本
├── tools/                       <- 控制面板与诊断工具（Python）
├── AdaUnlock_SecureBoot.cer     <- Secure Boot db 签名导入证书
├── DOCUMENTATION.md             <- 英文完整技术文档
└── CHANGELOG.md                 <- 完整更新记录（v1.5 - 当前）
```

</details>
