<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md)

面向 NVIDIA RTX 40 (Ada)、RTX 30 (Ampere) 与 RTX 20 (Turing) 显卡的 UEFI 预引导 Tensor Core 解锁工具。

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Release Version](https://img.shields.io/badge/Release-v2.3.2-blue?logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/tag/v2.3.2)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Safety](https://img.shields.io/badge/Safety-RAM--Only-success.svg)](#安全模式与反作弊)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<p>
  支持 ACPI S3 睡眠保持 · 免 U 盘自动解锁 · 支持 Secure Boot 与 Vanguard · 适配 PyTorch、CUDA 与 WSL2
</p>

<img src="images/dashboard-v2.0.0.png" alt="Universal GPU Unlock 控制面板 — 实时 S3 ARMED 状态与功耗/锁频调节" width="760" />

</div>

---

我是一名 PC 玩家，同时也在同一台主力机上跑本地 AI 任务。NVIDIA 在消费级 GeForce 固件中限制了 **`FP16/BF16 -> FP32`** Tensor Core 矩阵累加速率（`FMLA32`，而纯 **`FP16 -> FP16`** / `FMLA16` 在原厂状态下本就未限速）。从 `v2.0.0` 起，我的重点一直是解决日常使用痛点：免 U 盘冷启动自动解锁（`[I]`）、Windows ACPI S3 睡眠保持（`[P]` / `[I]`）、不刷写 VBIOS 兼容 Secure Boot 与 Riot Vanguard（零永久写入、游戏性能 `0%` 变化），以及原生 Windows CLI（`bin\gpu-unlock.exe`）。

## 快速开始

1. **制作启动环境（`Setup.bat`）：** 下载并解压 **[Universal_GPU_Unlock_v2.3.2.zip](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)**，插入 FAT32 格式的 U 盘并运行 **`Setup.bat`**：
   - `[1]` **全新制作启动 U 盘** / `[2]` **更新现有启动 U 盘** *（自动检查 BitLocker、Secure Boot、S0ix、BIOS CSM、ReBAR 与免 U 盘 `[I]` 升级状态）*
   - `[3]` **创建隐藏的 `512 MB` `GPU_UNLOCK` 分区** *（可选——在仅 `100 MB` 的 Windows ESP 上实现免 U 盘启动）*
   - `[4]` **打开控制面板** / `[5]` **导出最新启动日志** *（复制 `RUN*.TXT` 到 `Boot-Logs\`）*
2. **开机引导与解锁（`F8` / `F11` / `F12`）：** 放大版 UEFI 菜单会实时检测 **BIOS CSM** 与只读 **Resizable BAR**，支持 **`[L]`**（`EN` / `简体中文` / `DE`，切换后自动暂停倒计时）与 **`[Space]`** 手动暂停：
   - `[U]` **标准解锁：** 仅在当前会话生效（完全断电关机后自动恢复原厂状态）。
   - `[P]` **S3 睡眠保持：** 在 Windows ACPI S3 睡眠唤醒后保持解锁*（Turing 已禁用此项，请用 `[U]` 或 `[I]` + S4 休眠 / `Fast-Resume Setup`）*。
   - `[I]` **免 U 盘自动解锁（`NVRAM`）：** 安装 `AdaUnlockDxe.efi`（`Driver####`），无需插 U 盘即可在冷启动、重启和 S4 休眠唤醒时自动解锁，并在 **Ampere/Ada** 上启用 ACPI S3 睡眠保持*（不支持 Turing S3；输入 `INSTALL` + Enter 确认）*。
   - `[R]` **卸载 DXE 驱动** *（输入 `REMOVE` + Enter）* / `[S]` **原厂模式启动 Windows** *（仅作只读硬件诊断）*。
   - *升级现有免 U 盘 `[I]`？* 从新版 U 盘引导并选择 `[I]`（`INSTALL`）即可原地升级；若从 `<= v2.1.4` 升级 **Turing（`RTX 20`）**、更新槽位已满或从 `<= v2.1.3` 升级，请先运行一次 `[R]`。

   <details>
   <summary><b>预览：放大版 UEFI 启动菜单（支持 <code>[L]</code> 中/英/德切换、CSM 与 ReBAR 实时检测）</b></summary>
   <br>
   <img src="images/uefi-boot-menu-zh.png" alt="Universal GPU Unlock 中文 UEFI 预引导菜单预览（含 CSM、Resizable BAR 状态与语言切换）" width="760" />
   </details>

3. **在 Windows 中验证与调优：** 运行 **`Launch-Dashboard.bat`**（图形控制面板：实时 `S3 ARMED` 指示、1 W 功耗滑块、支持唤醒重设的 `-lgc` 核心锁频、基准对比）或 **`Check-GPU-Unlock.bat`** / **`bin\gpu-unlock.exe verify`**（独立命令行验证与 `FMLA32/16` 跑分）。
   - *实时 TFLOPS 跑分环境准备：* 请使用 **64 位 Python（`3.10–3.13`）** 运行 `pip install torch --index-url https://download.pytorch.org/whl/cu128` 安装 CUDA 版 PyTorch*（旧版 `cu121` 源不支持 Python `3.13`/`3.14` 与 32 位环境；`bin\gpu-unlock.exe verify --no-bench` 可不依赖 PyTorch 验证解锁状态）*。

> [!IMPORTANT]
> **首次启动 BIOS 与 Turing 检查项：**
> - 务必在 BIOS 中设置 **CSM = Disabled（纯 UEFI）**，以避免黑屏或 Error Code 43。**Above 4G Decoding** 与 **Resizable BAR** 属于可选优化（+10–15% 带宽），关闭 ReBAR **不会**阻止解锁。
> - **Turing（`RTX 20` / `CMP 40HX`）：** 请以管理员身份运行一次 `tools\Toggle-Turing-GSP.bat`（或 `bin\gpu-unlock.exe tweak gsp enable`，写入 `EnableGpuFirmware = 1`）并按需重启——在 `v2.1.5+` 真正解锁后，若未开启 GSP 模式，Windows 驱动会报 **Error Code 43**（见 [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)、[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)）。
> - **Turing 与 S3 睡眠（`RTX 20`）：** 传统 Windows **ACPI S3 睡眠** 会复位显卡寄存器，**Turing 暂不支持 S3 保持**（全部为 Turing 显卡时启动菜单不显示 `[P]`，混合系统只为 Ada/Ampere 显卡注册 S3；`[I]` 仅在 UEFI 启动阶段执行）。如需在休眠后保持解锁，请使用**重启**或 **`[I]` + S4 休眠（`Fast-Resume Setup`）**（见 [#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)）。

---

## 支持的硬件

| 世代 | 架构 | 支持显卡型号 | 免 U 盘 `[I]` ESP / 备注 |
| :--- | :--- | :--- | :--- |
| **RTX 40 系列** | **Ada Lovelace** | RTX 4090 / 4090D、RTX 4080 / SUPER、RTX 4070 Ti SUPER / Ti / SUPER / 4070、RTX 4060 Ti (8GB/16GB) / 4060、RTX 4090–4050 笔记本 | 约 85 MB ESP *（`100 MB` ESP 请用 `Setup.bat [3]`）* |
| **RTX 30 系列** | **Ampere** | RTX 3090 Ti / 3090、RTX 3080 Ti / Laptop、RTX 3080 / Laptop、RTX 3070 Ti / 3070 / Laptop、RTX 3060 Ti / 3060、RTX 3050 Ti / 3050 / Laptop、RTX 2050 Mobile、CMP 90HX | 约 85 MB ESP *（`100 MB` ESP 请用 `Setup.bat [3]`）* |
| **RTX 20 系列** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti、TITAN RTX、RTX 2080 / SUPER、RTX 2070 / SUPER、RTX 2060 / SUPER / Mobile & Max-Q、CMP 50HX / 40HX、Quadro RTX | 约 28 MB ESP *（可放入 `100 MB` ESP；需开启 GSP；不支持 ACPI S3 睡眠——请用重启或 S4 休眠）* |

- **平台与多卡支持：** 适配 Founders Edition 与非公卡、Intel (`Z390`–`Z890`) 与 AMD (`AM4`/`AM5`)、多硬盘 / VeraCrypt UEFI 系统，以及**无头计算与多 GPU 混插**（核显输出画面，独显纯计算；从 `v2.3.0` 起支持 Ada/Ampere 多卡串联 ACPI S3 唤醒保持）。
- **硬件边界：** 不支持 **RTX 50 系列（Blackwell）** 与 **GTX 16 系列（`TU116`/`TU117`）**。**USB4 / 雷电外置显卡坞** 属于实验性/非保证支持。**笔记本电脑**请优先使用 **独显直连（MUX）** 或开启 **Idle Guard**（`tools\Setup-FastResume.bat` / 控制面板），防止 Hybrid/Optimus `RTD3` 在空闲时重置解锁。

<details>
<summary><b>完整 PCI 设备 ID 列表与技术限制说明</b></summary>
<br>

完整设备 ID 定义见 [src/gpu_device_ids.h](../src/gpu_device_ids.h)：

| 世代 | 支持的 PCI 设备 ID（`10DE`） |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2204`, `0x2208`, `0x2206`, `0x220a`, `0x2216`, `0x2207`, `0x2460`, `0x2482`, `0x2484`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24dc`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2544`, `0x2520`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E91`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F12`, `0x1F15`, `0x1F36`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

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
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | 纯 UEFI（`v2.1.5+` + GSP 模式） | **84.82–96.0 TFLOPS FP16**（`FMLA32 81.28`，FP32 `6.73x`，SDXL `42s -> 33s`） | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16**（ComfyUI 提速约 `45%`） | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H（`ReBAR 16GB`） | **47.0 TFLOPS FP16**（`24.2 -> 47.0`，`+94.2%`，USB 与免 U 盘 `[I]`） | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4（`i5-14600KF`） | **61.23 TFLOPS FP16 (`+104.4%`) / 61.97 TFLOPS BF16**（74% 负载保持 `60.19 BF16`） | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + 双卡（跳过 `GTX 1660 SUPER`，`ReBAR 8GB`，`S3`） | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16**（`S3 ARMED`） | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS（`AM4`） | **106.05 TFLOPS FP16**（`54.76 -> 106.05`，`+95.7%`） | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | 笔记本 UEFI（混合输出，`ReBAR 16GB`，`155 W` TGP） | **73.72 TFLOPS FP16**（对比 `39.4` 基准 `+87.1%`，`7.00x` CUDA，`0%` 预负载；CLI `70.70` / `76.34` BF16） | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS**（`64.5 -> 119.0`，`+84.5%`） | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER（`3960X`） | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING（`5800X3D`） | **105.10 TFLOPS** | 社区实测验证 |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P（`i7-10700`） | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16**（`+102%`） | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **双卡：HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7（`9800X3D`） | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1（`i9-13900K`） | **255.0 TFLOPS**（`+59.4%`，ComfyUI `+15–25%`） | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI（`7800X3D` 核显） | **255.0 TFLOPS FP16**（`165 -> 255`，`+54.5%`，多硬盘 ESP、无头计算与 S3） | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB** | Ada (AD102) | 混合核显与多屏 UEFI | 多屏交接与 LoRA 训练提速验证 | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE 工作站** | 多路 Xeon | ASPEED AST2500 BMC / IPMI | 多控制台隔离验证 | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

<p align="center">
  <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">
    <img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop 16GB 在 Universal GPU Unlock 控制面板中解锁达到 73.72 TFLOPS FP16" width="760" />
  </a>
  <br>
  <sub><b>RTX 3080 Laptop 16GB（<code>10DE:249c</code>）解锁实测 73.72 TFLOPS FP16</b>（对比 39.4 TFLOPS 基准 +87.1%，7.00x CUDA，155 W TGP）—— 由 <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">@offbyoneBB 分享于 Discussion #26</a>。</sub>
</p>

> [!NOTE]
> **`v2.1.5` 之前的 Turing（`CMP 40HX` / `RTX 2060`）说明：** 早期 `v1.8.x` 对 **CMP 40HX（`0x1F0B`，[#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29)）** 与 **RTX 2060 `TU104-150`（`0x1E89`，[#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20)）** 仅在 `v2.1.5` 修复真正 `0x004096xx` 解锁前确认过预引导识别，目前仍在 [#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15) 等待配合 `EnableGpuFirmware=1` 与 `v2.2.0` 的复测算力数据。

> [!TIP]
> 以上数据均使用 Windows 下的 **`Check-GPU-Unlock.bat`**（或 **`gpu-unlock.exe verify`**）实测获得，欢迎在 Discussions 或 Issues 分享新设备实测记录。

</details>

---

## 性能实测参考（RTX 4090）

| 工作负载 / 测试项 | 原厂状态 | UEFI 解锁后 | 实测变化 |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev 生图采样** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **提速 +64.2%** |
| **MiniMax-H3 视频 DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **提速 +36.3%** |
| **FP16 Tensor GEMM ($4096^2$, `FMLA16` / cuBLAS)** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** *（L2 受限区）* |
| **BF16 -> FP32 Tensor GEMM ($8192^2$)** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12.1%** |
| **FP32 CUDA 浮点算力** | 51.3 TFLOPS | **48.7 TFLOPS** | **原厂持平** *（不影响游戏）* |
| **VRAM 显存拷贝带宽** | 733.4 GB/s | **707.2 GB/s** | **原厂持平** |

- **为什么 AI 明显提速（而游戏性能不变）：** NVIDIA 仅在固件中限制了现代 AI 训练与图像/视频生成常用的混合精度矩阵累加（`FP16/BF16 -> FP32`），传统游戏使用的 `FP32` 着色器与显存带宽保持原厂不变。*（开启 `torch.backends.cudnn.benchmark = True` 或 ComfyUI 自动调优通常还能额外带来 **+15% 至 +35%** 提速。）*
- **更省电且更快的能效甜点（锁最高频率优于砍功耗墙）：** 相比单纯拉低功耗上限，在 **`Launch-Dashboard.bat`** 中直接点击 **Sweetspot** 或 **Max Eff** 限制最高加速频率，实测在 RTX 4090 长时视频渲染中比 `70%` 功耗墙最快可快 **66 秒**且总耗电量更低；玩游戏前点击 **Gaming / Stock** 即可恢复。*（完整实测数据见 [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting)。）*

<details>
<summary><b>技术原理与工作负载加速说明</b></summary>

- **寄存器、`cuBLASLt` 与 `-lgc` 技术细节：** `FUSE_SS_FMLA32` 限制 `FMLA32`（`FP16/BF16 -> FP32`），而纯 `FMLA16`（`FP16 -> FP16`）原厂未限速（`Check-GPU-Unlock.bat` 会直接校验 `FMLA32/FMLA16` 比值；`cudnn.benchmark = True` 可绕开保守的 `cuBLASLt` 启发式选择）。**Sweetspot** / **Max Eff** 在底层调用 `nvidia-smi -lgc`（例如 RTX 4090 为 `210,2450` / `210,2300`，可选搭配 `+600–700 MHz` 显存），**Gaming / Stock** 则执行 `-rgc` 解除锁频。

- **为什么 $4096 \times 4096$ 矩阵提升最明显（+58.1%）？** AD102 拥有 **72 MB L2 缓存**，$4096^2$ FP16 分块可完整驻留片内 L2（>3.5 TB/s，纯计算受限），而 $16384^2$ 会溢出至外部 GDDR6X 显存。实际 AI 训练与扩散采样刚好把张量切在 $1024$–$4096$ 区间。
- **为什么 `Q4` 量化 LLM 文本生成（Decode）几乎不提速（约 0–5%）？** 单路 `Q4`/`Q4_K_M`/`MoE` Decode 与显存受限滤镜主要取决于未变化的 **VRAM 带宽**（`0%` 变化）；**BF16/FP16 训练**、**ComfyUI / FLUX / 视频 DiT** 与 **长文本 Prefill** 会跑满 Tensor Core 并大幅提速。

</details>

---

## 安全模式与反作弊

- **纯内存/易失性修改：** 仅改变显卡运行期寄存器，完全断电后自动恢复出厂原貌（**零** VBIOS 刷写）。内置 `ATTEMPT.FLG` 防止异常中断造成无限重启。
- **官方原版驱动与负载感知：** 兼容未修改的 NVIDIA Game Ready / Studio 驱动（`nvlddmkm.sys`）。`Check-GPU-Unlock.bat` 与 `Launch-Dashboard.bat` 会检测实时 GPU 占用（`> 15%`）与 `FMLA32/FMLA16` 比值，避免后台程序误报。
- **睡眠与休眠辅助：** 内置 `tools\Setup-FastResume.bat`（S4 休眠 + Idle Guard `RMDisableRtd3`/禁用 ASPM + 移动端自动禁用母 PCIe Root Port `D3cold`）与 `tools\Toggle-Sleep-Button.bat`。纯 SS 寄存器方案可安全使用 S4 休眠——切勿将第三方 `ReBarDxe` 补丁（`0x610`/`0xBC0`）与 S4 休眠混用（易触发 `Kernel-Power 41`）。

### 安全启动与反作弊

- **不玩内核反作弊游戏（最简单）：** 在 BIOS 中关闭 **Secure Boot**（设为 Disabled 或 Other OS）。
- **保持开启 Secure Boot（Windows 11）：** 在 BIOS 的 **Security ➔ Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** 选择 **Append / Enroll DB Key**，选中 U 盘里的 `AdaUnlock_SecureBoot.cer` 并保存（`F10`）。*（务必选择 **Append 追加**，切勿删除原厂密钥。）*
- **Riot Vanguard（《无畏契约》/《英雄联盟》）：** 保持 Secure Boot 与原厂密钥开启*（仅当主板拦截未签名驱动时追加 `AdaUnlock_SecureBoot.cer`）*，从 U 盘安装一次 **`[I]`**（`AdaUnlockDxe.efi`），拔出 U 盘并通过 **Windows Boot Manager**（`bootmgfw.efi`）正常进入系统。无驱动补丁、内核 Hook 或运行时注入（`UEFISecureBootEnabled = 1`）。*（EAC、BattlEye 与 Ricochet 尚未做系统性测试。）*

<details>
<summary><b>Vanguard + 免 U 盘 S3 与架构说明</b></summary>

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
| `src\Build-Gpu-Unlock-Cli.ps1` | 运行 `src\win` Rust 单元测试并编译更新 `bin\gpu-unlock.exe`（`preflight`、`telemetry`、`power`、`verify`、`logs`、`topology`、`install`、`uninstall`、`tweak`）。 |
| `tests\Run-MsvcHostTests.ps1` | 运行全部 **15** 套 MSVC 主机单元测试（UEFI NVRAM、DXE、CSM、发现、S3、BAR0 保护、Turing DMACTL/解锁）。 |
| `tests\Run-WindowsHostTests.ps1` | 运行 PowerShell 部署/分区模拟与原生 `gpu-unlock.exe` CLI 回归测试。 |
| `python -m unittest tests.test_clock_cap -v` | 运行控制台单元测试（`-lgc` 解析、Ada/Ampere/移动端 `CARD_PROFILES`、唤醒重设、PLM 解码与三语 i18n）。 |

- **文档与版本：** **[DOCUMENTATION.md](../DOCUMENTATION.md)**（英文完整技术文档）· **[CHANGELOG.md](../CHANGELOG.md)**（[GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)）· CI：`.github/workflows/gpu-topology-diagnostic.yml`。

<details>
<summary><b>仓库目录结构</b></summary>

```text
├── bin/                         <- 已签名的 BOOTX64.EFI、AdaUnlockDxe.efi、gpu-unlock.exe 及随附文档
├── assets/                      <- Ada (AD102)、Ampere (GA102) 与 Turing (TU102) 固件负载
├── src/                         <- C/汇编固件、src\win\ Rust CLI、编译及 Build-Release-Zip.ps1 脚本
├── tests/                       <- 模拟 UEFI 的 C 主机测试、PowerShell 与 Python 单元测试
├── docs/                        <- 多语言 README、白皮书、归档与截图
├── Setup.bat                    <- 统一启动器（1: 制作 U 盘, 2: 更新, 3: 隐藏分区, 4: 面板, 5: 导出日志）
├── Launch-Dashboard.bat         <- 主图形控制面板（跑分, S3 状态, 功耗 / -lgc 锁频, 日志导出）
├── Check-GPU-Unlock.bat         <- 命令行跑分与状态检测（无 Python 时自动回退到 gpu-unlock.exe verify --no-bench）
├── tools/                       <- PowerShell 与 Python 安装及诊断工具
├── AdaUnlock_SecureBoot.cer     <- Secure Boot db 签名导入证书
├── DOCUMENTATION.md             <- 英文完整技术文档
└── CHANGELOG.md                 <- 近期更新记录（早期归档见 docs/CHANGELOG_ARCHIVE.md）
```

</details>

---

## 致谢

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)：** 开创性的显卡冷启动状态与寄存器架构研究（[GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)）。
* **Zagitta & WildFlash1st：** Linux `gpu-unlock` 与 `cmp90hx-unlock` 研究工作。
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair)：** 早期 Windows WPF 界面原型（现已由 Python 控制面板与 `gpu-unlock.exe` 接替）。
* **TOTORONG & JustAResearcher：** 早期 Windows UEFI 概念验证实现。
* **Igor Wallossek (Igor'sLAB)：** 技术分析、功耗验证与社区交流。

---

## 支持项目

如果 Universal GPU Unlock 帮你节省了渲染时间或加速了本地 AI 工作流，欢迎请我喝杯咖啡支持持续更新与硬件测试：

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
