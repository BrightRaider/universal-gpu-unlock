<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md) · [项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)

面向 NVIDIA RTX 40 (Ada)、RTX 30 (Ampere) 与 RTX 20 (Turing) 显卡的 UEFI 预引导 Tensor Core 解锁工具。

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Safety](https://img.shields.io/badge/Safety-RAM--Only-success.svg)](#安全模式与反作弊)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<p>
  Windows 睡眠（S3）后仍保持解锁 · 免 U 盘自动解锁 · 已测试 Secure Boot 与 Vanguard · 适配 PyTorch、CUDA 与 WSL2
</p>

<a id="demo-video"></a>

https://github.com/user-attachments/assets/3f2f4c48-d358-4044-a3ef-714d7bb2072e

</div>

---

我是一名 PC 玩家，同时也在同一台电脑上跑本地 AI。NVIDIA 限制了 GeForce 显卡的 AI 矩阵计算性能（`FP16/BF16 -> FP32`），但游戏性能完全保持原样。这个工具会在 Windows 启动之前恢复完整的 AI 算力：**不刷写 VBIOS**、**无需 U 盘**、**不对显卡做永久改动**，游戏表现和以前完全一样。

- **Windows 睡眠（S3）后仍保持解锁（RTX 30/40）：** 据我所知，这是 Windows 上唯一能做到这一点的解锁工具。电脑唤醒时会重新解锁显卡。在我的 RTX 4090 上：启动后 `224.5 TFLOPS`，睡眠唤醒后 `221.2 TFLOPS`。
- **实际 AI 提速：** RTX 4090 上 **FLUX.1-dev +64%**（`25.0s -> 15.2s`）、**MiniMax-H3 视频 +36%**（`304s -> 223s`），RTX 3060 上 **ComfyUI 提速约 45%**（[#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)），RTX 2080 Ti 上 **SDXL `42s -> 33s`**（[#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)），RTX 3070 上 **LLM Prefill 高达 `1,376.5 tok/s`**（[#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)）。
- **专为 Windows 打造：** 解锁在任何操作系统启动之前完成。一个小程序就能完成全部设置并测速。**[项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)** 可以检查你的显卡，并引导你完成安装。

## 60 秒快速上手

<details>
<summary><b>预览：实际画面（4 张图）</b></summary>

<table>
  <tr>
    <td align="center" valign="top" width="50%"><b>1.</b> 点击<b>解锁显卡</b><br><br><img src="images/program-zh.png" alt="解锁前的程序" /></td>
    <td align="center" valign="top" width="50%"><b>2.</b> 重启一次<br><br><img src="images/first-start-zh.png" alt="首次重启，四个步骤全部为绿色" /></td>
  </tr>
  <tr>
    <td align="center" valign="top" width="50%"><b>3.</b> 完成<br><br><img src="images/unlocked-zh.png" alt="解锁后的程序，149 提升到 245 TFLOPS" /></td>
    <td align="center" valign="top" width="50%">仅限 U 盘方式：启动菜单<br><br><img src="images/uefi-boot-menu-zh.png" alt="预览：UEFI 启动菜单" /></td>
  </tr>
</table>

</details>

1. **设置（`Universal-GPU-Unlock.exe`）：** **[下载程序](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**，打开后点击**解锁显卡**。它会检查你的电脑，从 GitHub 获取文件并完成全部设置。不需要 U 盘：
   - **重启一次：** 黑色画面会倒数 10 秒并解锁显卡，然后启动 Windows。*（请保持开机直到进入 Windows。）* 之后每次开机都会自动解锁。
   - **想用 U 盘？** 点击**制作 U 盘**，然后继续第 2 步。适合多台电脑，或者想先试一次。
   - **电脑没有联网？** 在另一台电脑上下载 **[ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)**，解压后打开其中的程序。
2. **仅限 U 盘方式：开机引导与解锁（`F8` / `F11` / `F12`）：** 从 U 盘启动并按键。`[L]` 切换语言，`[空格]` 暂停：
   - `[U]` **单次解锁：** 本次开机期间有效，直到关机。
   - `[P]` **解锁 + 睡眠：** Windows 睡眠后也保持解锁 *（RTX 30/40）*。
   - `[I]` **免 U 盘自动解锁：** 安装一个小型启动驱动。每次开机自动解锁，RTX 30/40 在睡眠后也保持解锁。输入 `INSTALL` 确认。*（之后电脑会自动重启，请保持开机直到进入 Windows。）*
   - `[R]` **卸载** *（输入 `REMOVE`）* / `[S]` **正常启动 Windows**

3. **在 Windows 中验证与调优：** 再次打开程序，它会告诉你显卡是否已解锁，可以测速，也可以打开控制面板，查看睡眠状态、功耗上限与频率限制。
   - *Python：* 只有控制面板需要 64 位 Python（`3.10–3.13`）。测速不需要 Python。
   - **比较速度。** 安装前和重启后各点击一次**测速**。每次对每张显卡测量三次，应用通过 PCI 总线区分显卡，并比较相同测试的稳定结果。

> [!IMPORTANT]
> **首次启动检查项：**
> - **BIOS：** 设置 **CSM = Disabled**（纯 UEFI），这是正常显示画面和驱动正常启动的前提。**Above 4G Decoding** 与 **Resizable BAR** 为可选项，可以提速。
> - **Secure Boot：** 关闭，或者[添加我的密钥](#安全启动与反作弊)。使用 BitLocker 时请准备好恢复密钥。
> - **RTX 20：** 设置时会自动开启这类显卡所需的额外设置。使用 U 盘时，请先在程序中开启它。睡眠后重启电脑即可（开始菜单中也可以按需显示休眠）。

---

## 支持的硬件

| 世代 | 架构 | 支持显卡型号 | Windows 睡眠（S3） |
| :--- | :--- | :--- | :--- |
| **RTX 40 系列** | **Ada Lovelace** | RTX 4090 / 4090D、RTX 4080 / SUPER、RTX 4070 Ti SUPER / Ti / SUPER / 4070、RTX 4060 Ti / 4060、RTX 4090–4050 笔记本 | 支持，单卡与多卡 |
| **RTX 30 系列** | **Ampere** | RTX 3090 Ti / 3090、RTX 3080 Ti / 3080、RTX 3070 Ti / 3070、RTX 3060 Ti / 3060、RTX 3050、RTX 3080 Ti–2050 笔记本、CMP 90HX | 支持，单卡与多卡 |
| **RTX 20 系列** | **Turing** | RTX 2080 Ti、TITAN RTX、RTX 2080 / SUPER、RTX 2070 / SUPER、RTX 2060 / SUPER / Mobile、Quadro RTX、CMP 50HX / 40HX | 重启（可选休眠） |

- **平台与多卡支持：** Founders Edition 与非公卡，Intel (`Z390`–`Z890`) 与 AMD (`AM4`/`AM5`)，一台电脑多张显卡，以及由核显输出画面的无头计算系统。
- **不支持：** RTX 50（Blackwell）、GTX 16 系列与 USB4 / 雷电外置显卡。全部 PCI 设备 ID 和笔记本提示见[技术细节](DETAILS.zh-CN.md#支持的硬件)。

<details>
<summary><b>社区实测硬件与算力记录</b></summary>
<br>

| 已验证显卡 | 平台 | 实测吞吐量 | 提升 | 参考链接 |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB (`10DE:2684`)** | MSI MAG X870 TOMAHAWK WIFI（`9800X3D`，`v2.5.0`，纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，Secure Boot 开启） | **274.8 TFLOPS** |  | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | ASUS ROG STRIX X870E-E GAMING WIFI（`v3.1.0`，`ReBAR 32768 MiB`，`600 W`，SB 关闭，免 U 盘，`#173` 信息） | 170 -> **272.1 TFLOPS** | **+60.0%** | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 DARK HERO（未提供版本与 S3 等细节） | **259 TFLOPS** |  | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB** | ASUS ROG STRIX B650E-F GAMING WIFI（未提供版本与 S3 等细节） | **256 TFLOPS** |  | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255.0 TFLOPS** | **+54.5%** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255.0 TFLOPS** | **+59.4%** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ASUS ROG RTX 4090 24GB** | ASRock Phantom Gaming X870E Nova WiFi（`9950X3D`，`v2.4.1`，纯 UEFI，`ReBAR 32768 MiB`，PCIe Gen4 x16，`600 W`，S3 未测） | 140.57 -> **237.64–253.06 TFLOPS** | **+80.02%** 峰值（运行条件与 FP32 有波动） | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ProArt Z790-CREATOR WIFI（`v3.0.3` U 盘，纯 UEFI，`ReBAR 32768 MiB`，Secure Boot 关闭，`RUN0002.TXT`） | **252 TFLOPS** |  | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ROG MAXIMUS Z690 EXTREME（`v3.0.2` U 盘，纯 UEFI，`ReBAR 32768 MiB`，Secure Boot 关闭） | **244 TFLOPS** |  | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | ASUS TUF GAMING B760M-PLUS II（未提供版本与 S3 等细节） | **245 TFLOPS** |  | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Gigabyte Z790 AORUS ELITE AX（`v3.0.3`，Secure Boot 关闭，免 U 盘，`RUN0002.TXT`，S3 已就绪） | **240 TFLOPS** |  | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | MSI MPG X570 GAMING PLUS（未提供版本与 S3 等细节） | **238 TFLOPS** |  | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 HERO（未提供版本、S3 与其他细节） | **237 TFLOPS** |  | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | ASUS ROG STRIX X670E-A GAMING WIFI（`v3.0.4`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，S3 已就绪） | **146 TFLOPS** |  | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Gigabyte X870E AORUS ELITE WIFI7（`v3.1.1`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，S3 已就绪） | 95 -> **138 TFLOPS** | **+45.3%** | [@ave-satanas in #195](https://github.com/BrightRaider/universal-gpu-unlock/discussions/195) |
| **RTX 4080 SUPER (`10DE:2702`)** | MSI X370 GAMING PLUS（`v3.0.1`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 开启，免 U 盘，S3 已就绪） | 96 -> **137 TFLOPS** | **+42.7%** | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | ASUS TUF GAMING X670E-PLUS WIFI（`v3.0.1`，Secure Boot 开启，免 U 盘，`RUN0039.TXT`，S3 已就绪） | **135 TFLOPS** |  | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Gigabyte B550 AORUS MASTER（`v3.1.0`，Win 11 `26H2`，驱动 `617.14`，SB 关闭，免 U 盘，`RUN0004.TXT`，S3 已就绪） | **98 TFLOPS** |  | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **RTX 4060 8GB** | 台式机（`v2.3.2`） | ComfyUI 与 Topaz | **+30%+** | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B550M Pro4（`v3.0.1`/`v3.0.2`，纯 UEFI，`ReBAR 8192 MiB`，Secure Boot 开启，免 U 盘，S3 已就绪） | 30 -> **48 TFLOPS** | **+60.0%** | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | MSI PRO B650M-P（`v3.0.1`，纯 UEFI，`ReBAR 8192 MiB`，Secure Boot 关闭，免 U 盘） | 29 -> **46 TFLOPS** | **+58.6%** | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Gigabyte Z790 GAMING X AX（`v3.0.1`/`v3.0.2`，纯 UEFI，`ReBAR 开启`，Secure Boot 关闭，免 U 盘，S3 唤醒正常） | 28–29 -> **45 TFLOPS** | **+55–61%** | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B760M PG Lightning/D4（`v3.0.2`，Secure Boot 开启，免 U 盘，BIOS `Fast Boot` 关闭，S3 已就绪） | ~28 -> **~46 TFLOPS** | **~+64%** | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | ASUS ROG Strix B550（`5900X`，`v2.5.0`，混插双卡，`GPU_UNLOCK`，冷/热启动正常） | **88.6** / **37.8 TFLOPS**（`90.7` BF16） | **+36.5%** / **+54–63%** | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070** | Gigabyte B650 EAGLE（未提供版本、S3 与日志等细节） | **91 TFLOPS** |  | [@danieldanutz64-afk in #194](https://github.com/BrightRaider/universal-gpu-unlock/discussions/194) |
| **RTX 4070 12GB** | 未提供主板、版本与 S3 细节 | 58 -> **89 TFLOPS** | **+53.4%** | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | 未提供主板（`v3.0.4`，Win 10 `22H2`，Secure Boot 关闭，免 U 盘，`RUN0002.TXT`，S3 已就绪） | **84 TFLOPS** |  | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | MSI B650（纯 UEFI，`ReBAR 8192 MiB`，`PCIe Gen4 x8`） | **76.0 TFLOPS** |  | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z790 EAGLE AX（`v3.0.2`，纯 UEFI，`ReBAR 关闭`，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪） | **65 TFLOPS** |  | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 16GB (`10DE:2803`)** | MSI B450 GAMING PRO CARBON MAX WIFI（`v3.1.0` U 盘，Win 10 `22H2`，驱动 `610.74`，`ReBAR 关闭`，SB 关闭，`RUN0002.TXT`） | 44 -> **67 TFLOPS** | **+52.3%** | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **2x RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z490 AORUS ULTRA-GU（`v3.1.1`，Secure Boot 关闭，`ReBAR 16384 MiB`，链式 S3，免 U 盘，`RUN0001.TXT`） | 44 + 44 -> **68 + 68 TFLOPS** | **+54.5%** | [@DanMike in #191](https://github.com/BrightRaider/universal-gpu-unlock/discussions/191) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | HP 8C76（`v3.0.2`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪 / `S0ix` FADT） | **85 TFLOPS** |  | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | ASUS GU605MZ（`v3.1.1`，Secure Boot 关闭，`ReBAR 16384 MiB`，显卡模式 `Standard`，不是 `Ultimate`，免 U 盘，`RUN0001.TXT`） | 44 -> **67 TFLOPS** | **+52.3%** | [@Sciberrasluke in #182](https://github.com/BrightRaider/universal-gpu-unlock/discussions/182) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | ASUS GX650PY（`v3.1.0`，开启**保持显卡唤醒**，`EnableRuntimePowerManagement=0`，SB 关闭，免 U 盘，`RUN0002.TXT`） | 63 -> **96 TFLOPS** | **+52.4%** | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | ASUS G614JI（`v3.0.2`，Secure Boot 关闭，免 U 盘，S3 已就绪 / `S0ix` FADT） | **65.8–66.1 TFLOPS** |  | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Dell 0PHRDD（`v3.0.4`，SB 关闭，混合模式，免 U 盘，`#111` 中附 `RUN0012.TXT`） | 25 -> **31 TFLOPS** | **+24.0%** | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | **53.93 TFLOPS** |  | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32.27 -> **53.79 TFLOPS** | **+66.7%** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | ASUS FA607NUQ（`v3.0.2`，处理 BitLocker 后关闭 Secure Boot） | **41 TFLOPS** |  | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | RPL Sportage_RTH（`≤ v3.0.2` 截图，未提供日志与 S3 细节） | 21 -> **43 TFLOPS** | **+104.8%** | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | HP 8DCD（`v3.1.0`，`30 W`，SB 关闭，混合模式，免 U 盘，启动日志见 `#149`） | 16.5 -> **21 TFLOPS** | **+27.3%** | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | 65.55 -> **132.4 TFLOPS** | **+102%** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | MSI MPG Z790 CARBON WIFI（`MS-7D89`，`v3.0.3`，Win 11 26H2，Secure Boot 开启，免 U 盘，S3 已就绪） | **124 TFLOPS** |  | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **RTX 3090 24GB** | MSI PRO Z790-P WIFI（`v3.1.0`，用 U 盘安装，运行时免 U 盘） | **122.6 TFLOPS** |  | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | ASUS TUF GAMING B850-PLUS WIFI（未提供版本、S3 与其他细节） | **108 TFLOPS** |  | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** |  | 社区实测验证 |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | ASRock B650E Phantom Gaming WiFi（`v3.0.1` U 盘，纯 UEFI，`ReBAR 关闭`，S3 已就绪） | **104.0 TFLOPS**（`96%`） |  | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | MSI MEG X399 CREATION（`v3.0.4`，**Secure Boot 开启**，`ReBAR 32768 MiB`，免 U 盘，`RUN0001.TXT`） | **104 TFLOPS** |  | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | MSI MPG X570 GAMING PRO CARBON WIFI（`v3.1.0`，**Secure Boot 开启**，`AUTOINST.FLG` 同次启动安装解锁，链式 S3，免 U 盘，`RUN0001.TXT`） | **107 + 103 TFLOPS** |  | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127.61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64.5 -> **119.0 TFLOPS** | **+84.5%** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | ASUS TUF GAMING Z490-PLUS（未提供版本与 S3 等细节） | 65 -> **99 TFLOPS**（视频 `14 -> 11 分钟`） | **+52.3%**（快约 `21%`） | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54.76 -> **106.05 TFLOPS** | **+93.7%** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | MSI MAG B550 TOMAHAWK MAX WIFI（`v3.0.4`，**Win Server 2022**，`ReBAR 16384 MB`，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪） | **100 TFLOPS** |  | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | ASRock Z390 Taichi Ultimate（`v3.0.1`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，S3 已就绪） | **87 TFLOPS** |  | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | 笔记本 UEFI（混合输出，`155 W` TGP） | **73.72 TFLOPS** (`7.00x` CUDA) |  | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Alienware m15 R6（`v3.1.0`，关闭混合模式，`ReBAR 16384 MB`，SB 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪） | 32 -> **52 TFLOPS** | **+62.5%** | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **RTX 3080 Laptop GPU (`10DE:249C`)** | Acer Nitro AN515-45（`CZ Scala_CAS`，`v3.1.1-test.1`，Secure Boot 关闭，无 MUX） | **42 TFLOPS** |  | [@NhatHuyNguyen in #135](https://github.com/BrightRaider/universal-gpu-unlock/issues/135) |
| **RTX 3070 Ti (`10DE:2482`)** | ASUS PRIME B840M-A（`v3.1.1`，**Secure Boot 开启**，`ReBAR 8192 MiB`，免 U 盘，`RUN0004.TXT`） | 44 -> **70 TFLOPS** | **+59.1%** | [@ernesto707 in #187](https://github.com/BrightRaider/universal-gpu-unlock/discussions/187) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36.9 -> **71.92 TFLOPS** | **+94.6%** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | MSI MPG B550 GAMING PLUS（未报告版本/S3/详情） | **65 TFLOPS** |  | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | MSI MAG X570 TOMAHAWK WIFI（`v3.0.4`/`v3.1.0`，**Secure Boot 开启**，`ReBAR 8192 MiB`，免 U 盘，`RUN0001.TXT`/`RUN0005.TXT`，S3 已就绪） | **55–56 TFLOPS** |  | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | MSI MS-1544（`v3.0.4`，`ReBAR 8192 MiB`，`150 W`，混合模式，免 U 盘，`RUN0001.TXT`） | 35.6 -> **53 TFLOPS** | **+48.9%** | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | MECHREVO GM7TG7M（`v3.0.3`，`i7-11800H`，`ReBAR 8192 MiB`，`dGPU/MUX`，Secure Boot 关闭，免 U 盘） | 28–31 -> **48 TFLOPS** |  | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Lenovo Legion 5 15ACH6H（`v3.0.4`，显卡模式 `Discrete`，Secure Boot 关闭，免 U 盘，`RUN0003.TXT`） | 30.7 -> **48.5 TFLOPS** | **+58.0%** | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61.23 TFLOPS** | **+104.4%** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60.95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | ASUS ROG STRIX Z490-H GAMING（版本/U 盘/S3 未报告） | 33 -> **53 TFLOPS** | **+60.6%** | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | ASUS ROG CROSSHAIR VII HERO（`v3.1.0` U 盘，截图；Fooocus `1.81 -> 2.57–2.59 it/s`） | 37 -> **59 TFLOPS** | **+59.5%** | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | HP 8A98（U 盘，Win 11 `26H2`，驱动 `621.47`，版本/S3/日志未报告） | 33 -> **53 TFLOPS** | **+60.6%** | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24.2 -> **47.0 TFLOPS** | **+94.2%** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS** | ComfyUI **~45%** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3060 (`10DE:2504`)** | ASUS ROG STRIX X570-E GAMING（`v3.0.2`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪） | **40 TFLOPS** |  | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Gigabyte Z490 VISION G（`v3.0.1`，纯 UEFI，`ReBAR 16384 MiB`，Secure Boot 关闭，免 U 盘，S3 已就绪） | **39 TFLOPS** |  | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 (`10DE:2487`)** | ASUS TUF GAMING B550M-PLUS (WI-FI)（`v3.1.1`，Secure Boot 关闭，`ReBAR OFF`，免 U 盘，`RUN0001.TXT`） | 25 -> **39 TFLOPS** | **+56.0%** | [@maicolstaip in #184](https://github.com/BrightRaider/universal-gpu-unlock/discussions/184) |
| **RTX 3060 12GB** | ASRock B450M-HDV R4.0（未提供版本与 S3 细节） | **38 TFLOPS** |  | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **2x RTX 3060 (`10DE:2504`)** | ASUS ProArt Z690-CREATOR WIFI（`v3.1.1`，Secure Boot 关闭，`ReBAR 16384 MiB`，链式 S3，免 U 盘，`RUN0009.TXT`） | **41 + 42 TFLOPS** |  | [@kgalilio in #189](https://github.com/BrightRaider/universal-gpu-unlock/discussions/189) |
| **RTX 3060 Laptop GPU** | ASUS G513QM（版本/U 盘/S3 未报告） | 26 -> **40 TFLOPS** | **+53.8%** | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3060 Laptop GPU (`10DE:2520`)** | ASUS FA507RM（`v3.1.1`，**Secure Boot 开启**，`ReBAR 8192 MiB`，免 U 盘，`RUN0004.TXT`） | 26 -> **40 TFLOPS** | **+53.8%** | [@ernesto707 in #188](https://github.com/BrightRaider/universal-gpu-unlock/discussions/188) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | MSI MS-17L2（`v3.0.4`，无独显直连混合模式，免 U 盘，`RUN0003.TXT`，`EnableRuntimePowerManagement=0`） | 15.5 -> **25 TFLOPS** | **+61.3%** | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Acer Nitro AN515-58（`v3.1.1-test.1`，无独显直连混合模式，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`） | **26 TFLOPS** |  | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Dell 07KT7V（版本/U 盘/S3/日志未报告） | 16 -> **25 TFLOPS** | **+56.3%** | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3050** | MSI A520M-A PRO（未提供版本与 S3 细节） | 11 -> **20 TFLOPS** | **+81.8%** | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | MSI PRO A620M-E（`v3.0.2`，`ReBAR 8192 MB`，Secure Boot 关闭，免 U 盘，`RUN0001.TXT`，S3 已就绪） | 14 -> **21 TFLOPS** | **+50.0%** | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | ASUS H110M-PLUS（`v3.0.2`，纯 UEFI，`ReBAR N/A`，Secure Boot 关闭，免 U 盘，S3 已就绪） | 18 -> **29 TFLOPS** | **+61.1%** | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 + 49.6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | HUANANZHI X99-QD4（**自行修改** `v2.6.0`/`v3.1.0` U 盘，*从 `v3.1.1` 起无需修改，跳过 `CMP 30HX`） | **71.92 + 37.92 TFLOPS FP16** | `5.74x` / `6.28x` CUDA | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15.44 -> **26.65 TFLOPS BF16** | **+72.6%** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | ASUS FA506NF（`v3.0.2`，免 U 盘，`ReBAR 4096 MiB`，`S0ix` / 休眠） | **25.46 TFLOPS BF16**（内置 `19`） | `12.4 -> 13.8` FP16（`+11.1%`） | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **RTX 2080 Ti 11GB** | GSP | **96.0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB（改装）** | HP Z6 G4（无核显，`250 W`，NVLink 开启 `25.781 GB/s`，`p2p: true`） | 每张 **73.67–80.45 TFLOPS** |  | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2080 SUPER (`10DE:1E81`)** | ASUS PRIME Z390-P（`Win 10 22H2`，驱动 `591.86`，SB 关闭，免 U 盘，无日志） | **52 TFLOPS** |  | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Gigabyte X470 AORUS ULTRA GAMING-CF（未提供版本与 S3 等细节） | **51 TFLOPS** |  | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2070 SUPER (`10DE:1E84`)** | BIOSTAR Group H310MHP 3.0（`Win 11 26H2`，`621.47`，Secure Boot 关闭，免 U 盘，未找到日志） | **47 TFLOPS** |  | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2060 (`10DE:1F08`)** | ASUS TUF GAMING X570-PLUS（`5950X`, GSP, `172 W`） | 26.4 -> **40.01 TFLOPS** | **+51.6%** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 (`10DE:1E89`)** | Gigabyte Z490 VISION D（`v3.1.0`，Secure Boot 关闭，免 U 盘） | **31 TFLOPS** |  | [@mven45-oss in #183](https://github.com/BrightRaider/universal-gpu-unlock/discussions/183) |
| **RTX 2060 (`10DE:1F08`)** | MSI MEG Z490 ACE（`v3.1.1`，Win 11，GSP，U 盘） | **29 TFLOPS** |  | [@Kazanyan1999 in #193](https://github.com/BrightRaider/universal-gpu-unlock/discussions/193) |
| **RTX 2060 SUPER** | ASRock H510M-HDV/M.2 SE（未提供版本、S3 与日志等细节） | **33 TFLOPS** |  | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |

> [!TIP]
> 除非另有说明，均使用本工具的测速功能以 `FP16` 测得。欢迎在 [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) 或 [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) 分享你的结果，我会加进来！

</details>

---

## 性能实测参考

解锁后 AI 计算快多少：

| 显卡 | 提升 | 示例 |
| :--- | :--- | :--- |
| **RTX 40** | **大多 +55% 到 +85%** | RTX 4090：165 -> **255 TFLOPS** |
| **RTX 30** | **接近两倍** | RTX 3070：37 -> **72 TFLOPS** |
| **RTX 20** | **约 +50% 到 +65%** | RTX 2060：26 -> **40 TFLOPS** |

在实际软件中通常会略低一些。游戏速度与之前相同。**[24 款显卡的数值](DETAILS.zh-CN.md#你的显卡能提升多少)**，包括我的 RTX 4090 的全部测试结果。

- **省电：** 跑 AI 时在控制面板中点击 **平衡**。在我的 RTX 4090 上能耗约降低 7%，时间只多 3%（[功耗与频率对比表](DETAILS.zh-CN.md#性能实测参考rtx-4090)）。玩游戏前请点击 **游戏 / 默认**。

---

## 安全模式与反作弊

- **纯内存修改（0 VBIOS 刷写）：** 不会向显卡写入任何永久数据，关机后 100% 恢复出厂状态。
- **启动保护：** 如果启动被中断，下一次会跳过一次解锁。使用自动解锁（`[I]`）时，开机按 `ESC` 可跳过一次，连续 3 次未完成会自动关闭，也可在 Windows 中暂停或恢复（程序中的**每次启动都解锁**开关）。运行 `bin\gpu-unlock.exe status` 可查看完整只读状态清单。
- **官方原版驱动：** 使用未修改的 NVIDIA Game Ready / Studio 驱动。
- **使用电池时。** 关闭**保持显卡唤醒**可延长续航。

### 安全启动与反作弊

- **最简单的方法：** 在 BIOS 中将 **Secure Boot** 设为 **Disabled**。
- **保持开启 Secure Boot：** 在 **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** 中**追加（Append）** `AdaUnlock_SecureBoot.cer` 并保存（`F10`）。请始终选择追加，这样微软和厂商的密钥会保留。程序会把这个文件放到你的电脑或 U 盘上，并一步步告诉你怎么做。
- **Riot Vanguard（《无畏契约》/《英雄联盟》）：** 已测试。保持 Secure Boot 开启，添加我的密钥，完成一次设置，然后正常启动 Windows。*（EAC、BattlEye 与 Ricochet 尚未做系统性测试。）*

---

## 文档与帮助

- **文档：** [技术细节](DETAILS.zh-CN.md) · [睡眠与自动启动](OPERATIONS_AND_PERSISTENCE.md) · [完整手册](../DOCUMENTATION.md) · [更新日志](../CHANGELOG.md) · [自行编译](DETAILS.zh-CN.md#编译测试与文档)
- **快速帮助：** [黑屏、U 盘、睡眠](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#help)
- **有问题？** 在程序中点击**保存日志**，再点击**反馈问题**。它会在 GitHub 上替你填好报告，你只需粘贴日志并提交。也可以自己[提交 Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)。我会查看。
- **须知：** 这是我的个人项目，使用风险由你自己承担。

---

## 致谢

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)：** 开创性的显卡冷启动状态与寄存器架构研究（[GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)）。
* **Zagitta & WildFlash1st：** Linux `gpu-unlock` 与 `cmp90hx-unlock` 研究工作。
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair)：** 早期 Windows WPF 界面原型（现已由 Python 控制面板与 `gpu-unlock.exe` 接替）。
* **TOTORONG & JustAResearcher：** 早期 Windows UEFI 概念验证实现。
* **Igor Wallossek (Igor'sLAB)：** 技术分析、功耗验证与社区交流。
* 我特别感谢 **[@Solismuchengxue](https://github.com/Solismuchengxue)** 为 [#58 中的 Turing S3 调查](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58) 投入的大量时间、耐心和精力。他在配有两张 22 GB RTX 2080 Ti 和 NVLink 的 HP Z6 G4 上经历了多次强制重启，依然认真记录了从 `RUN0004` 到 `RUN0018` 的测试过程。他整理的 WinDbg 分析报告格外清晰，让我能逐帧对比九次崩溃的调用栈。

---

## BrightRaider 的更多免费工具

<a href="https://github.com/BrightRaider"><img src="images/brightraider-logo.png" width="22" height="22" align="absmiddle" alt="BrightRaider 徽标"></a> **由 [BrightRaider](https://github.com/BrightRaider) 开发** — 也欢迎看看我的其他免费开源 PC 工具：
- **[BrightRaider](https://github.com/BrightRaider/BrightRaider)** — 单文件、免安装的 PC 游戏显示/数字振动/伽马/帧率限制工具（VibranceGUI 继任者）。
- **[CoreCurve](https://github.com/BrightRaider/CoreCurve)** — AMD Ryzen 分核 Curve Optimizer 调校与稳定性测试图形工具（适合 Ryzen X3D 平台）。

---

## 支持项目

如果 Universal GPU Unlock 帮你节省了渲染时间或加速了本地 AI 工作流，欢迎请我喝杯咖啡支持持续更新与硬件测试：

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
