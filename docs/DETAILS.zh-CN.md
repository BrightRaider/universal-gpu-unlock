# 测试数据与技术细节

[English](DETAILS.md) | **简体中文** | [Deutsch](DETAILS.de.md)

第一次使用？请先看**[项目主页](https://brightraider.github.io/universal-gpu-unlock/)**或 **[README](README.zh-CN.md)**。本页收录全部选项、测试数据和技术说明，供查阅。

---

我是一名 PC 玩家，同时也在同一台主力机上跑本地 AI 任务。NVIDIA 在消费级 GeForce 固件中限制了 AI 矩阵计算性能（`FP16/BF16 -> FP32`），但游戏相关的性能完全保持原样。通过这个 UEFI 预引导解锁工具，你可以恢复完整的 AI 算力——而且**不刷写 VBIOS**、**安装后无需插 U 盘开机（`[I]`）**、**支持 Windows 睡眠保持（`[P]` / `[I]`）**，并兼容 **Secure Boot 与 Riot Vanguard**（零永久写入、游戏性能 `0%` 变化）。

- **端到端实际 AI 提速（不止 TFLOPS）：** 已实测 **FLUX.1-dev 生图提速 +64.2%**（RTX 4090 `25.0s -> 15.2s`）、**MiniMax-H3 视频 DiT +36.3%**（`304s -> 223s`）、**ComfyUI 提速约 45%**（RTX 3060 [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)）、**SDXL `42s -> 33s`**（RTX 2080 Ti [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)），以及 **Strata LLM Prefill 高达 `1,376.5 tok/s`**（RTX 3070 [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)）——同时游戏（`FP32`）保持原厂水平。
- **通用 Pre-OS UEFI 引导与交互主页：** 以 **Windows**（图形面板、`gpu-unlock.exe`、睡眠与反作弊）为主力场景，同时因在任何操作系统启动前完成寄存器解锁，也天然兼容 **Linux 与多系统引导**。交互式跑分对比与安装向导见 **[GitHub Pages](https://brightraider.github.io/universal-gpu-unlock/technical.html)** 或下方 **[画面预览与演示锚点](#demo--画面预览)**。

## 60 秒快速上手

1. **制作启动盘（`Setup.bat`）：** 下载并解压 **[Universal_GPU_Unlock_v&lt;VERSION&gt;.zip](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)**，然后运行 **`Setup.bat`**。它会检查你的电脑，并只显示一件要做的事：
   - **Enter** **不用 U 盘设置（`v3.0.0`）：** 从一个驱动器划出 512 MB 创建小型隐藏分区，之后电脑会自动重启一到两次，Windows 中会有窗口告诉你显卡是否已解锁。按 Enter 也可以更新旧版本。
   - 其他功能都在 `[M]`（更多）中，也可以直接按数字：
   - `[1]` **制作启动 U 盘（FAT32）** / `[2]` **更新现有启动 U 盘** *（写入前自动完成 BitLocker、Secure Boot、睡眠与 BIOS 预检）*
   - `[3]` **创建隐藏的 `512 MB` `GPU_UNLOCK` 分区** *（可选——即使 Windows 引导分区只有 `100 MB`，也能实现免 U 盘启动）*
   - `[4]` **打开控制面板** / `[5]` **导出最新启动日志** *（复制 `RUN*.TXT` 到 `Boot-Logs\`）*
   - `[6]` **恢复分区过的大容量 U 盘** *（恢复为一个完整的磁盘，U 盘内容会被清除）*
   - `[7]` **全部撤销** *（移除解锁和小型分区，并归还空间）* / `[8]` **重启进入 BIOS** / `[U]` **获取新版本**
2. **开机引导与解锁（`F8` / `F11` / `F12`）：** 大字版 UEFI 菜单在启动时实时检测 **CSM 与 Resizable BAR**（按 **`[L]`** 切换 `EN` / `简体中文` / `DE`，按 **`[Space]`** 暂停倒计时）：
   - `[U]` **单次解锁：** 仅在本次开机期间有效 *（完全关机断电后自动恢复原厂状态）*。
   - `[P]` **解锁 + Windows 睡眠：** 在 Windows 睡眠唤醒（`ACPI S3`）后保持解锁 *（支持全系 RTX 30/40 单卡与多卡；RTX 20 请改用 `[U]` 或 `[I]` + 休眠）*。
   - `[I]` **免 U 盘自动解锁（`Stickless`）：** 安装一个小巧的 UEFI 引导驱动，之后每次开机无需插 U 盘即可自动解锁，并在 **RTX 30/40** 上同步启用睡眠保持 *（输入 `INSTALL` + Enter 确认）*。
   - `[R]` **卸载驱动**（输入 `REMOVE` + Enter） / `[S]` **原厂模式启动 Windows**。
   - *升级现有免 U 盘 `[I]`？* 运行新版 `Setup.bat` 并按 Enter。使用 U 盘：从新版 U 盘启动并选择 `[I]` 即可——若旧版本需要先执行 `[R]` -> 重启 -> `[I]`，`Setup.bat` 会提前明确提示。

   <a id="demo--画面预览"></a>
   <details>
   <summary><b>预览：放大版 UEFI 启动菜单与演示锚点（支持 <code>[L]</code> 中/英/德切换、CSM 与 ReBAR 实时检测）</b></summary>
   <br>
   <img src="images/uefi-boot-menu-zh.png" alt="Universal GPU Unlock 中文 UEFI 预引导菜单预览（含 CSM、Resizable BAR 状态与语言切换）" width="760" />
   <br>
   <sub><i>演示与视频锚点（<code>#demo--画面预览</code>）：完整交互式对比与安装向导见 <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages 展示页</a>。</i></sub>
   </details>

3. **在 Windows 中验证与调优：** 运行 **`Launch-Dashboard.bat`**（图形控制面板：实时算力测速、睡眠状态、1 W 功耗上限与锁频节能）或 **`Check-GPU-Unlock.bat`**（命令行快速校验）。
   - *可选 AI 跑分环境准备：* `Check-GPU-Unlock.bat` 不需要 Python 也能测速。如需更多数值（BF16、TF32），请安装 **64 位 Python（`3.10–3.13`）** + CUDA 版 PyTorch（`pip install torch --index-url https://download.pytorch.org/whl/cu128`，避开旧版 `cu121`）。

> [!IMPORTANT]
> **首次启动 BIOS 与 RTX 20（Turing）检查项：**
> - 务必在 BIOS 中设置 **CSM = Disabled（纯 UEFI）**，否则可能黑屏或报 Error Code 43。**Above 4G Decoding** 与 **Resizable BAR** 属于可选加速项（+10–15% 带宽），关闭也不会阻止解锁。
> - **RTX 20 / `CMP 40HX`（Turing）：** 请以管理员身份运行一次 `tools\Toggle-Turing-GSP.bat` 并重启，否则 Windows 驱动会报 **Error Code 43**（见 [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)、[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)）。
> - **RTX 20 / Turing 睡眠：** 传统 Windows 睡眠会重置 RTX 20 显卡寄存器（仅含 RTX 20 的机器会在菜单中自动隐藏 `[P]`）。如需跨休眠保持解锁，请使用**重启**或**休眠（`[I]` + `tools\Setup-FastResume.bat`）**（见 [#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)）。

---

## 支持的硬件

| 世代 | 架构 | 支持显卡型号 | 免 U 盘 `[I]` ESP / 备注 |
| :--- | :--- | :--- | :--- |
| **RTX 40 系列** | **Ada Lovelace** | RTX 4090 / 4090D、RTX 4080 / SUPER、RTX 4070 Ti SUPER / Ti / SUPER / 4070、RTX 4060 Ti (8GB/16GB) / 4060、RTX 4090–4050 笔记本 | 约 85 MB ESP *（`100 MB` ESP 请用 `Setup.bat [3]`；支持单卡与多卡 ACPI S3 睡眠）* |
| **RTX 30 系列** | **Ampere** | RTX 3090 Ti / 3090、RTX 3080 Ti / Laptop、RTX 3080 / Laptop、RTX 3070 Ti / 3070 / Laptop、RTX 3060 Ti / 3060、RTX 3050 Ti / 3050 / Laptop、RTX 2050 Mobile、CMP 90HX | 约 85 MB ESP *（`100 MB` ESP 请用 `Setup.bat [3]`；支持单卡与多卡 ACPI S3 睡眠）* |
| **RTX 20 系列** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti、TITAN RTX、RTX 2080 / SUPER、RTX 2070 / SUPER、RTX 2060 / SUPER / Mobile & Max-Q、CMP 50HX / 40HX、Quadro RTX | 约 28 MB ESP *（可放入 `100 MB` ESP；需开启 GSP；不支持 ACPI S3 睡眠——请用重启或 S4 休眠）* |

- **平台与多卡支持：** 适配 Founders Edition 与非公卡、Intel (`Z390`–`Z890`) 与 AMD (`AM4`/`AM5`)、多硬盘 / VeraCrypt 系统，以及**无头计算与多 GPU 混插**（核显输出画面，独显专注 AI 计算，支持全系 RTX 30/40 单卡与多卡 S3 睡眠保持）。
- **硬件限制与笔记本提示：** 不支持 **RTX 50（Blackwell）**、**GTX 16 系列** 与 **USB4 / 雷电外置显卡坞**。**笔记本电脑**如支持 **独显直连（MUX）** 请优先在 BIOS 中开启，否则请在控制面板或 `tools\Setup-FastResume.bat` 中开启 **Idle Guard**，避免空闲节能重置解锁状态。

<details>
<summary><b>完整 PCI 设备 ID 列表与技术限制说明</b></summary>
<br>

完整设备 ID 定义见 [src/gpu_device_ids.h](../src/gpu_device_ids.h)：

| 世代 | 支持的 PCI 设备 ID（`10DE`） |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2709`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2203`, `0x2204`, `0x2205`, `0x2206`, `0x2207`, `0x2208`, `0x220a`, `0x220b`, `0x2216`, `0x2414`, `0x2420`, `0x2460`, `0x2482`, `0x2484`, `0x2486`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24dc`, `0x2501`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2520`, `0x2544`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25ad`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E91`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F11`, `0x1F12`, `0x1F15`, `0x1F36`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

- **RTX 50（Blackwell，如 `GB202`/`GB206` `0x2d04`）：** 虽存在类似 `FUSE_SS_FMLA32` 限速（`FEAT_OVR_PLM = 0xfffffb8f`，仅限 PL3），但无已知 SEC2 Falcon 访问路径（`0xbadf5720`），当前无法解锁。
- **GTX 16xx（`TU116`/`TU117`）：** 硬件无 Tensor Core，即使预引导寄存器写入成功，Windows `nvlddmkm` 仍会在 `RmInitAdapter` 报错 **Error Code 43**。
- **USB4 / 雷电外置显卡坞（如 `ASM2464PD`）：** 面向直连主板 PCIe 插槽，隧道显卡坞存在 `ExitBootServices` 前 `ConnectController` / ACPI（`_PR0`/D3Cold）卡死风险，以及系统连接管理器（`Usb4DeviceRouter` / Linux `thunderbolt`）隧道重建重置寄存器的情况。
- **笔记本独显直连（MUX）、`RTD3` 与 Root Port `D3cold`：** 带 MUX 开关的笔记本在进行任何系统调节前，请优先将 **`BIOS -> Graphic Device` 设为 `Discrete Graphics`（纯独显模式）**。在混合模式下，部分机型仅 `RMDisableRtd3=1` 即可保持（如 ASUS TUF A15 `25a2`），而触发母 PCIe Root Port `_PR3`/`PMCSR=D3` 断电的笔记本还需禁用 Root Port `D3cold`（`Idle Guard` 在移动端会自动完成两项防护；若启动卡死在开机 Logo，可在 BIOS 中尝试关闭 Thunderbolt/USB4）。**联想拯救者（Lenovo Legion）** 笔记本若在 FLR 后卡死在开机 Logo 且风扇满转，但 CapsLock、`Ctrl+Alt+Del` 与电源键仍有响应，多属于 EC/FLR 软锁死。
- **魔改桌面 PCB 移动核心 ReBAR 上限与 `bcdedit /application BOOTAPP`：** 搭载 `GA106M`（`0x2520` / `0x2560`）移动芯片的魔改桌面显卡在 `2 GiB` / `16 GiB` ReBAR 下通常可正常启动，而开启 `32 GiB` 可能在系统内核加载前卡死。`BOOTX64.EFI` 属于 `Subsystem = 10`（`EFI_APPLICATION`），不能通过 `bcdedit /application BOOTAPP`（`Subsystem = 16`）添加引导（会报 `0xc000007b`），请改用 UEFI 启动项或免 U 盘 `[I]`。
- **MSI Z390 / Z790 与 DXE 诊断：** 详见 [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27)（包含固件跳过 `DriverOrder` 时经硬件验证的内建 ESP UEFI Shell `startup.nsh` 链式引导方案）。

</details>

<details>
<summary><b>社区实测硬件与算力记录</b></summary>
<br>

| 已验证显卡 | 架构 | 主板与平台 | 实测吞吐量 | 参考链接 |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | ASUS TUF GAMING X570-PLUS Wi-Fi（`5950X`，`v2.3.4` + GSP 模式，`172 W`，`[U]` 与 `[I]`） | **40.01 TFLOPS FP16**（对比 `26.4` 基准 `+51.6%`，`FMLA32 40.42`，`FP32 6.25`） | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | 纯 UEFI（`v2.1.5+` + GSP 模式） | **84.82–96.0 TFLOPS FP16**（`FMLA32 81.28`，FP32 `6.73x`，SDXL `42s -> 33s`） | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS TUF A15（`R5 7535HS`，混合输出，`ReBAR 4GB`，`-lgc 405–1785`） | **26.65–26.81 TFLOPS BF16**（对比 `15.44` `+72.6%`）、**12.27 TFLOPS TF32**（对比 `7.72` `+58.9%`），`14.99 FP16` | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16**（ComfyUI 提速约 `45%`） | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H（`ReBAR 16GB`） | **47.0 TFLOPS FP16**（`24.2 -> 47.0`，`+94.2%`，USB 与免 U 盘 `[I]`） | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4（`i5-14600KF`） | **61.23 TFLOPS FP16 (`+104.4%`) / 61.97 TFLOPS BF16**（74% 负载保持 `60.19 BF16`） | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + 双卡（跳过 `GTX 1660 SUPER`，`ReBAR 8GB`，`S3`） | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16**（`S3 ARMED`） | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **RTX 3070 8GB (`10DE:2484`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS（`5600G` 核显，`ReBAR 8GB`，`GPU_UNLOCK`，关闭 Fast Boot） | **71.92 TFLOPS FP16 / 72.11 TFLOPS BF16**（对比 `36.9` `+94.6%`，`35.63 TF32`，`S3 ARMED`） | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS（`AM4`） | **106.05 TFLOPS FP16**（`54.76 -> 106.05`，`+93.7%`） | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | 笔记本 UEFI（混合输出，`ReBAR 16GB`，`155 W` TGP） | **73.72 TFLOPS FP16**（对比 `39.4` 基准 `+87.1%`，`7.00x` CUDA，`0%` 预负载；CLI `70.70` / `76.34` BF16） | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS**（`64.5 -> 119.0`，`+84.5%`） | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER（`3960X`） | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING（`5800X3D`） | **105.10 TFLOPS** | 社区实测验证 |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P（`i7-10700`） | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16**（`+102%`） | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **双卡：HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 4060 8GB** | Ada (AD107) | 台式机（`v2.3.2`） | ComfyUI 与 Topaz 实测提速 **+30%+**（受 8 GB 显存限制，无 OOM） | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | Ada (AD104) + Turing (TU106) | ASUS ROG Strix B550（`5900X`，`v2.5.0`，混插双卡，`GPU_UNLOCK`，冷/热启动正常） | **64.9 -> 88.6 TFLOPS**（`90.7` BF16，`+36.5%`） / **23.2–24.5 -> 37.8 TFLOPS**（`+54–63%`） | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 Laptop 8GB (`10DE:28A0`)** | Ada (AD107) | Monster Tulpar T5 v23.1.2（InsydeH2O BIOS，`ReBAR 8GB`，`115 W`） | **53.93 TFLOPS FP16 / 51.0 TFLOPS BF16**（对比 `28.5` 基准 `+89.2%`，CUDA `6.56x`，`D3cold: PROTECTED`） | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB (`10DE:28E0`)** | Ada (AD107) | ASUS ROG Zephyrus G16 GU605MV（`MSHybrid`，`ReBAR 8GB`） | **53.79 TFLOPS FP16 (`+66.7%`) / 54.38 TFLOPS BF16 (`+68.8%`)**（对比 `32.27` / `32.21` 基准） | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7（`9800X3D`） | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1（`i9-13900K`） | **255.0 TFLOPS**（`+59.4%`，ComfyUI `+15–25%`） | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI（`7800X3D` 核显） | **255.0 TFLOPS FP16**（`165 -> 255`，`+54.5%`，多硬盘 ESP、无头计算与 S3） | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | MSI MAG X870 TOMAHAWK WIFI（`MS-7E51`，BIOS `1.A24`，`Ryzen 7 9800X3D`，`v2.5.0`，Windows 11 纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，Secure Boot 开启） | **274.8 TFLOPS**（未提供默认基准；USB `[I]` 回退循环问题见 `#45`） | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **ASUS ROG RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASRock Phantom Gaming X870E Nova WiFi（`Ryzen 9 9950X3D`，`v2.4.1`，Windows 11 纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，`600 W`，S3 未测） | **237.64–253.06 TFLOPS**（`140.57 -> 237.64 / 239.90 / 253.06`，峰值 `+80.02%`；各次运行条件与 FP32 吞吐量有波动） | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB** | Ada (AD102) | 混合核显与多屏 UEFI | 多屏交接与 LoRA 训练提速验证 | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE 工作站** | 多路 Xeon | ASPEED AST2500 BMC / IPMI | 多控制台隔离验证 | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

> [!NOTE]
> **其他 `v2.1.5` 之前的 Turing 记录（`CMP 40HX` / `TU104-150`）：** **RTX 2060** 现已在 `v2.3.4` + GSP 模式下实测解锁验证（[Discussion #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38)）；而早期 `v1.8.x` 对 **CMP 40HX（`0x1F0B`，[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29)）** 与 **RTX 2060 `TU104-150`（`0x1E89`，[#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20)）** 仅测试了 `v2.1.5` 解锁修复前的预引导识别，目前仍在 [#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15) 等待配合 `EnableGpuFirmware=1` 的复测数据。

> [!TIP]
> 以上数据均在 Windows 下使用 **`Check-GPU-Unlock.bat`** 实测获得，目前的结果来自 PyTorch。从 `v3.0.0` 起，没有 Python 也能测速。它完成相同的计算任务，因此其 TFLOPS 可与此表比较（目前仅在 RTX 4090 上对比过）。欢迎在 Discussions 或 Issues 分享新设备实测记录。

</details>

---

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
- **更省电也更快的能效甜点（锁频 + 降压优于砍功耗墙）：** 相比单纯拉低功耗上限，在 **`Launch-Dashboard.bat`** 中点击 **平衡** 或 **最省电**（目标 `2450` / `2300 MHz`，按 15 MHz 步进对齐到 RTX 4090 的 `2445` / `2295 MHz` 等档位）限制最高加速频率，并配合温和的 **降压（Undervolt，约 `975 mV`）**，能明显提高每瓦效率。实测在 RTX 4090 长时视频渲染中，**平衡** 比 `70%` 功耗墙快 **66 秒**，而 **最省电** 仍快 **34.6 秒** 且总耗电量更低；玩游戏前点击 **游戏 / 默认** 即可恢复。*（完整技术记录见 [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting)。）*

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

- **寄存器、`cuBLASLt` 与 `-lgc` 技术细节：** `FUSE_SS_FMLA32` 限制 `FMLA32`（`FP16/BF16 -> FP32`），而纯 `FMLA16`（`FP16 -> FP16`）原厂未限速（`Check-GPU-Unlock.bat` 会直接校验 `FMLA32/FMLA16` 比值；`cudnn.benchmark = True` 可绕开保守的 `cuBLASLt` 启发式选择）。**平衡**（`--sweetspot`）/ **最省电**（`--efficiency`）在底层调用 `nvidia-smi -lgc`（例如 RTX 4090 为 `210,2450` / `210,2300`，可选搭配 `+600–700 MHz` 显存），**游戏 / 默认** 则执行 `-rgc` 解除锁频。

- **为什么 $4096 \times 4096$ 矩阵提升最明显（+58.1%）？** AD102 拥有 **72 MB L2 缓存**，$4096^2$ FP16 分块可完整驻留片内 L2（>3.5 TB/s，纯计算受限），而 $16384^2$ 会溢出至外部 GDDR6X 显存。实际 AI 训练与扩散采样刚好把张量切在 $1024$–$4096$ 区间。
- **为什么 `Q4` 量化 LLM 文本生成（Decode）几乎不提速（约 0–5%）？** 单路 `Q4`/`Q4_K_M`/`MoE` Decode 与显存受限滤镜主要取决于未变化的 **VRAM 带宽**（`0%` 变化）；**BF16/FP16 训练**、**ComfyUI / FLUX / 视频 DiT** 与 **长文本 Prefill** 会跑满 Tensor Core 并大幅提速。

</details>

---

## 安全模式与反作弊

- **纯内存修改（`0` VBIOS 刷写）：** 不会对显卡写入任何永久改动，完全断电关机即恢复出厂状态；内置启动标记（`ATTEMPT.FLG`）会在异常中断后自动回退，防止卡死重启。
- **官方原版驱动：** 直接兼容未修改的 NVIDIA Game Ready / Studio 驱动。控制面板与命令行会自动检测后台 GPU 负载（`> 15%`），避免误报。
- **休眠与笔记本辅助：** 通过 **Idle Guard**（控制面板或 `tools\Setup-FastResume.bat`）可配置 Windows **S4 休眠**（休眠功耗 `0 W`）并阻止混合模式笔记本在空闲时重置解锁（`tools\Toggle-Sleep-Button.bat` 可切换睡眠按钮显示）。*（注意：在笔记本上保持 Idle Guard 开启会阻止独立显卡进入 `D3cold` `0 W` 断电状态，从而增加纯电池空载耗电——外出使用电池时可在控制面板中一键关闭。）*

### 安全启动与反作弊

- **不玩内核反作弊游戏（最简单）：** 在 BIOS 中关闭 **Secure Boot**（设为 Disabled 或 Other OS）。
- **保持开启 Secure Boot（Windows 11）：** 在 BIOS 的 **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** 中**追加（Append）**导入 U 盘里的 `AdaUnlock_SecureBoot.cer` 并保存（`F10`）。*（切勿删除原厂密钥。）*
- **Riot Vanguard（《无畏契约》/《英雄联盟》）：** 保持 Secure Boot 开启*（仅当被拦截时追加 `AdaUnlock_SecureBoot.cer`）*，安装一次免 U 盘 **`[I]`** 后拔出 U 盘，通过 **Windows Boot Manager** 正常启动。无驱动补丁、内核 Hook 或运行时注入。*（EAC、BattlEye 与 Ricochet 尚未做系统性测试。）*

<details>
<summary><b>Vanguard、睡眠底层与架构补充说明</b></summary>

- **S4 休眠与第三方 `ReBarDxe` 注意事项：** 纯寄存器解锁配合 S4 休眠（休眠状态 `0 W`）安全稳定，但若同时加载第三方 pre-boot `ReBarDxe` 补丁（`0x610`/`0xBC0`）再使用 S4 休眠可能触发 `Kernel-Power 41`。Idle Guard 仅对交流电源关闭 PCIe ASPM（`ASPM=0`），但会在注册表中全局写入 `RMDisableRtd3=1` 及移动端母 PCIe Root Port `D3cold` 禁用（`D3ColdSupported=0`、`D3ColdEnabled=0`、`PnPCapabilities=24`）——需要最长电池续航时可通过控制面板或 `tools\Setup-FastResume.bat --revert` 一键关闭。
- **S3 睡眠 + Vanguard：** 在 **Secure Boot 开启**（`Confirm-SecureBootUEFI: True`）且 `vgk` / `vgtray` / Riot Client 运行下，免 U 盘重启（**224.52 TFLOPS**）与 ACPI S3 唤醒（**221.19 TFLOPS**）均已验证通过。稳定保持需 BIOS 开启经典 **ACPI S3**；**现代待机（`S0ix`）** 仅取决于单次周期电源策略的随机运气（建议改用 **ACPI S3**、**Idle Guard** 或 **S4 休眠**）。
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
| `src\Build-Gpu-Unlock-Cli.ps1` | 运行 `src\win` Rust 单元测试并编译更新 `bin\gpu-unlock.exe`（`preflight`、`status`、`telemetry`、`power`、`speed`、`verify`、`logs`、`topology`、`install`、`uninstall`、`tweak`、`after-start`、`qr`）以及小程序 `gpu-unlock-start.exe`。 |
| `tests\Run-MsvcHostTests.ps1` | 运行全部 **15** 套 MSVC 主机单元测试（UEFI NVRAM、DXE、CSM、发现、S3、BAR0 保护、Turing DMACTL/解锁）。 |
| `tests\Run-WindowsHostTests.ps1` | 运行部署、设置、分区、更新与撤销的 PowerShell 模拟测试，以及原生 `gpu-unlock.exe` CLI 回归测试。 |
| `python -m unittest discover -s tests -p "test_*.py" -v` | 运行控制台与日志对比单元测试（`-lgc`、`CARD_PROFILES`、唤醒重设、PLM、三语 i18n、`compare_run_logs.py`）。 |
| `python tests\check_docs.py` | 检查文档中的失效本地链接、缺失的标题以及没有说明的错误编号。 |

- **DXE 安全开关与排查工具（`v2.6.0`）：** `AdaUnlockDxe.efi` 支持持久化开关 `\GPU-UNLOCK\DISABLE.FLG`、开机早期按 `ESC` 单次跳过，以及连续 3 次未完成启动后通过 `\GPU-UNLOCK\DXE_PEND.CNT` 自动停用。可在 Windows 下用 `tools\Toggle-DXE-Bypass.bat` 暂停和重新开启自动解锁（支持中/英/德三语，与 `Toggle-Turing-GSP.bat`、`Toggle-Sleep-Button.bat` 一致），运行 `bin\gpu-unlock.exe status [--json]` 查看只读状态清单，并用 `tools\compare_run_logs.py` 对比两份 `RUN*.TXT` 日志。
- **错误编号（`v3.0.0`）：** 需要处理问题时，启动菜单、检查程序、安装程序和结果窗口会显示 `E01` 到 `E22`。**[项目页面](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#help)** 对每个编号都有说明。
- **结果窗口（`v3.0.0`）：** 可在任务管理器的“启动”页面（*Universal GPU Unlock*）关闭，或运行 `bin\gpu-unlock.exe tweak result-window disable`。`bin\gpu-unlock.exe after-start --preview` 可立即显示。如果自动解锁已暂停，点击“是”即可重新开启。
- **文档与版本：** **[DOCUMENTATION.md](../DOCUMENTATION.md)**（英文完整技术文档）· **[CHANGELOG.md](../CHANGELOG.md)** · **[ROADMAP.md](ROADMAP.md)**（[GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)）· CI：`.github/workflows/gpu-topology-diagnostic.yml`。

<details>
<summary><b>仓库目录结构</b></summary>

```text
├── bin/                         <- 已签名的 BOOTX64.EFI、AdaUnlockDxe.efi、gpu-unlock.exe 及随附文档
├── assets/                      <- Ada (AD102)、Ampere (GA102) 与 Turing (TU102) 固件负载
├── src/                         <- C/汇编固件、src\win\ Rust CLI、编译及 Build-Release-Zip.ps1 脚本
├── tests/                       <- 模拟 UEFI 的 C 主机测试、PowerShell 与 Python 单元测试
├── docs/                        <- 多语言 README、白皮书、归档与截图
├── Setup.bat                    <- 统一启动器（Enter: 不用 U 盘设置; 1: 制作 U 盘, 2: 更新, 3: 隐藏分区, 4: 面板, 5: 导出日志, 6: 恢复 U 盘, 7: 全部撤销, 8: BIOS）
├── Launch-Dashboard.bat         <- 主图形控制面板（跑分, S3 状态, 功耗 / -lgc 锁频, 日志导出）
├── Check-GPU-Unlock.bat         <- 命令行跑分与状态检测（无 PyTorch 时使用 gpu-unlock.exe verify --builtin）
├── tools/                       <- PowerShell 与 Python 安装及诊断工具
├── AdaUnlock_SecureBoot.cer     <- Secure Boot db 签名导入证书
├── DOCUMENTATION.md             <- 英文完整技术文档
└── CHANGELOG.md                 <- 近期更新记录（早期归档见 docs/CHANGELOG_ARCHIVE.md）
```

</details>
