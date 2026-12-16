<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md) · [项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)

面向 NVIDIA RTX 40 (Ada)、RTX 30 (Ampere) 与 RTX 20 (Turing) 显卡的 UEFI 预引导 Tensor Core 解锁工具。

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<img src="images/dashboard-v2.0.0.png" alt="我的 RTX 4090 上的 Universal GPU Unlock 控制面板" width="560" />

</div>

我是一名 PC 玩家，同时也在同一台电脑上跑本地 AI。NVIDIA 限制了 GeForce 显卡的 AI 计算（`FP16/BF16`）。这个工具会在 Windows 启动之前恢复完整算力，游戏表现和以前完全一样。

- **Windows 睡眠（S3）后仍保持解锁：** 据我所知，这是 Windows 上唯一能做到这一点的解锁工具 *（RTX 30/40）*。
- **实际 AI 提速：** RTX 4090 上 FLUX.1-dev **+64%**、MiniMax-H3 视频 **+36%**，RTX 3060 上 ComfyUI 提速约 **45%**。
- **免 U 盘自动解锁：** 只需设置一次，之后每次开机自动解锁。
- **对显卡安全：** 不刷写 VBIOS，不做永久改动，使用 NVIDIA 官方驱动。

## 60 秒快速上手

1. **准备：** 下载并解压 **[最新的 ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)**，插入 FAT32 格式 U 盘，运行 **`Setup.bat`** 并按 `1`。
2. **解锁：** 重启电脑，用 `F8`、`F11` 或 `F12` 打开启动菜单，选择 U 盘，然后按键：

   | 按键 | 作用 |
   | :---: | :--- |
   | `U` | **单次解锁**，直到关机 |
   | `P` | **解锁 + 睡眠**，Windows 睡眠后也保持解锁 *（RTX 30/40）* |
   | `I` | **免 U 盘自动解锁**，每次开机生效。输入 `INSTALL`，重启期间请保持开机 |

3. **检查：** 在 Windows 中运行 **`Check-GPU-Unlock.bat`** *（需要 Python）*，没有 Python 时运行 **`bin\gpu-unlock.exe verify --no-bench`**。显示 `UNLOCKED` 或 `LOG_UNLOCK_OK` 即表示成功。

> [!IMPORTANT]
> **首次启动前：** 在 BIOS 中设置 **CSM = Disabled**，并关闭 **Secure Boot**，或者[添加我的密钥](#安全启动与反作弊)。使用 BitLocker 时请准备好恢复密钥。
>
> **RTX 20：** 还需以管理员身份运行 `tools\Toggle-Turing-GSP.bat` 并重启。

<details>
<summary><b>全部选项与启动菜单预览</b></summary>
<br>

**`Setup.bat`：** `1` 制作新 U 盘 · `2` 更新现有 U 盘 · `3` 创建隐藏的 `512 MB` 分区（适用于 Windows 引导分区空间不足以安装 `I` 时） · `4` 控制面板 · `5` 保存启动日志

**启动菜单：** `R` 卸载 *（输入 `REMOVE`）* · `S` 正常启动 Windows · `L` 语言 · `空格` 暂停

**BIOS：** **Above 4G Decoding** 与 **Resizable BAR** 为可选项，可以提速。

**启动保护：** 如果启动被中断，下一次会正常进入 Windows。再重启一次，解锁即可恢复。

<img src="images/uefi-boot-menu-zh.png" alt="UEFI 启动菜单" width="760" />

</details>

<details>
<summary><b>控制面板、测速与省电</b></summary>
<br>

**`Launch-Dashboard.bat`** 显示实时测速、睡眠状态、功耗上限与频率限制。需要 64 位 Python（`3.10–3.13`），测速还需要 CUDA 版 PyTorch：

```
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

**锁频优于降低功耗墙：** 在控制面板中点击 **Sweetspot**。在我的 RTX 4090 上渲染 MiniMax-H3 时，比 `70%` 功耗墙最多快 **66 秒**，总耗电量也更低。玩游戏前点击 **Gaming / Stock**。

</details>

## 支持的硬件

| 世代 | 显卡 | Windows 睡眠 |
| :--- | :--- | :--- |
| **RTX 40** (Ada) | RTX 4060 至 4090，含 Ti、SUPER 与 4090D · 笔记本 4050 至 4090 | 支持 |
| **RTX 30** (Ampere) | RTX 3050 至 3090 Ti · 笔记本 2050 至 3080 Ti · CMP 90HX | 支持 |
| **RTX 20** (Turing) | RTX 2060 至 2080 Ti，含 SUPER · 部分笔记本 · TITAN RTX · Quadro RTX · CMP 40HX / 50HX | 通过休眠 |

**不支持：** RTX 50、GTX 16 与外置显卡（USB4 / 雷电）。

<details>
<summary><b>笔记本、多显卡与设备 ID</b></summary>
<br>

- **笔记本：** 如有 **独显直连（MUX）** 请在 BIOS 中开启，或在控制面板中开启 **Idle Guard**，空闲时也能保持解锁。使用电池时关闭它，可获得最长续航。
- **多显卡：** 支持一台电脑多张显卡，也支持由核显输出画面。
- **RTX 20 与休眠：** 使用 `I`，并运行一次 `tools\Setup-FastResume.bat`。休眠唤醒后显卡会重新解锁。
- **设备 ID：** 全部 PCI ID 见[技术细节](DETAILS.zh-CN.md#支持的硬件)。

</details>

## 性能实测参考（RTX 4090）

| 工作负载 | 原厂状态 | 解锁后 | 提升 |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev 生图** | 25.0 秒 | **15.2 秒** | **+64.2%** |
| **MiniMax-H3 视频** | 304 秒 | **223 秒** | **+36.3%** |
| **FP16 AI 矩阵计算** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** |

<details>
<summary><b>社区实测硬件与算力记录（21 条）</b></summary>
<br>

| 已验证显卡 | 平台 | 实测吞吐量 | 提升 | 参考链接 |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255.0 TFLOPS** | **+54.5%** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255.0 TFLOPS** | **+59.4%** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | 28.5 -> **53.93 TFLOPS** | **+89.2%** | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32.27 -> **53.79 TFLOPS** | **+66.7%** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | **136.6 TFLOPS BF16** | **+102%** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** |  | 社区实测验证 |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127.61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64.5 -> **119.0 TFLOPS** | **+84.5%** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54.76 -> **106.05 TFLOPS** | **+93.7%** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB** | `155 W` TGP | 39.4 -> **73.72 TFLOPS** | **+87.1%** | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36.9 -> **71.92 TFLOPS** | **+94.6%** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61.23 TFLOPS** | **+104.4%** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60.95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24.2 -> **47.0 TFLOPS** | **+94.2%** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS** | ComfyUI **~45%** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 + 49.6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15.44 -> **26.65 TFLOPS BF16** | **+72.6%** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2080 Ti 11GB** | GSP | **96.0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2060** | GSP, `172 W` | 26.4 -> **40.01 TFLOPS** | **+51.6%** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

除非另有说明，均使用 **`Check-GPU-Unlock.bat`** 以 `FP16` 测得。欢迎在 [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) 或 [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) 分享你的结果，我会加进来！

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop, 73.72 TFLOPS" width="620" /></a>

<sub><b>RTX 3080 Laptop 16GB 解锁实测 73.72 TFLOPS</b>（+87.1%），分享者： <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">@offbyoneBB</a>。</sub>

</details>

## 安全启动与反作弊

- **最简单的方法：** 在 BIOS 中将 **Secure Boot** 设为 **Disabled**。
- **保持开启：** 在 **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** 中**追加（Append）** U 盘里的 `AdaUnlock_SecureBoot.cer`，原有密钥会保留。
- **Riot Vanguard（《无畏契约》/《英雄联盟》）：** 已在开启 Secure Boot、使用 `I` 并拔出 U 盘的情况下测试。*（EAC、BattlEye 与 Ricochet 尚未做系统性测试。）*

## 文档与帮助

[快速帮助](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#help) · [技术细节](DETAILS.zh-CN.md) · [睡眠与自动启动](OPERATIONS_AND_PERSISTENCE.md) · [手册](../DOCUMENTATION.md) · [更新日志](../CHANGELOG.md) · [自行编译](DETAILS.zh-CN.md#编译测试与文档)

**有问题？** 运行 `Setup.bat`，按 `5`，把日志附到 [Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)，我会查看。这是我的个人项目，使用风险由你自己承担。

## 致谢

**[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)**（开创性研究，[YouTube](https://www.youtube.com/@AblationLab)）、**Zagitta & WildFlash1st**（Linux `gpu-unlock` 与 `cmp90hx-unlock`）、**[Ahsan Umair](https://github.com/ahsanumair)**（最早的 Windows 界面）、**TOTORONG & JustAResearcher**（早期 Windows UEFI 版本）、**Igor Wallossek (Igor'sLAB)**（分析与测量），以及所有分享实测结果的人。

如果它帮你节省了渲染时间，欢迎请我喝杯咖啡：

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
