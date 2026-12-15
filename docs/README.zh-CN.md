# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md) · [项目主页（可检查显卡）](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

我是一名 PC 玩家，也在同一台电脑上跑本地 AI。NVIDIA 限制了普通 GeForce 显卡的 AI 计算速度，而游戏可以全速运行。Universal GPU Unlock 为 RTX 20、30 和 40 解除这个限制。它在 Windows 之前运行，不需要修改驱动，也不会向显卡写入任何永久数据。

在我的 RTX 4090 上，生成一张 FLUX 图片从 25 秒缩短到 15.2 秒，一段 MiniMax-H3 视频从 304 秒缩短到 223 秒。**而且睡眠唤醒后解锁仍然有效**，据我所知，Windows 上没有其他解锁工具能做到这一点。

<img src="images/dashboard-v2.0.0.png" alt="我电脑上的控制面板：RTX 4090，已解锁，216 TFLOPS" width="640" />

## 睡眠后解锁仍然有效

电脑进入睡眠时，显卡会断电，解锁也随之失效。使用其他 Windows 方案时，这意味着必须重启，往往还要再次使用 U 盘。我的方案会在电脑唤醒时、Windows 继续运行之前重新解锁显卡。在我的电脑上，正常启动后测得 224.5 TFLOPS，睡眠唤醒后测得 221.2 TFLOPS，当时 Secure Boot 已开启，Riot Vanguard 也在运行。

2026 年 12 月，我查看了其他 18 个 Windows 项目的说明，没有发现类似的功能。如果你知道有，请告诉我。

该功能支持 RTX 30 和 40，也支持多张显卡，需要传统睡眠模式（ACPI S3）。许多较新的笔记本只有现代待机。这些电脑以及 RTX 20 请使用休眠，或者重启。

## 60 秒快速上手

> [!IMPORTANT]
> 必须在 BIOS 中**关闭 CSM**，否则屏幕可能一直黑屏，或者 Windows 报告错误代码 43。**Secure Boot** 也请关闭，或者[添加我的密钥](#安全启动与反作弊)。如果硬盘已用 BitLocker 加密，请先记下恢复密钥。

**1. 准备 U 盘。** 下载[最新的 ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest) 并解压，插入 FAT32 格式的 U 盘，运行 `Setup.bat`：

- `1` 制作新的 U 盘，`2` 更新已有的 U 盘。
- `3` 创建一个隐藏的 512 MB 分区。只有 Windows 启动分区空间不足时才需要。
- `4` 打开控制面板，`5` 保存最近一次启动日志。

**2. 从 U 盘启动。** 开机时按 `F8`（华硕）、`F11`（微星、华擎）或 `F12`（技嘉），然后选择 U 盘。会出现这个菜单：

<img src="images/uefi-boot-menu-zh.png" alt="启动菜单" width="760" />

- `U` 解锁一次，关机后恢复原样。建议先用它试一试。
- `P` 同样只解锁一次，但睡眠后仍然有效。
- `I` 安装一个小型启动驱动。之后每次开机都会自动解锁，不需要 U 盘；RTX 30 和 40 在睡眠后也保持解锁。需要输入 `INSTALL` 确认。**之后电脑会自动重启，重启过程中不要关机。**
- `R` 移除启动驱动（输入 `REMOVE`），`S` 不解锁直接启动 Windows。

按 `L` 切换语言，按空格键暂停倒计时。

**3. 在 Windows 中检查。** 在解压后的文件夹中打开终端，运行 `.\bin\gpu-unlock.exe verify --no-bench`。如果最后显示 `LOG_UNLOCK_OK`，说明显卡已解锁。

<details>
<summary><b>测试速度并打开控制面板（需要 Python）</b></summary>

`Check-GPU-Unlock.bat` 测试速度，`Launch-Dashboard.bat` 在一个窗口中显示全部信息。两者都需要 64 位 Python（3.10 至 3.13）。测试速度还需要支持 CUDA 的 PyTorch：

```text
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

</details>

使用 **RTX 20** 时，请先以管理员身份运行 `tools\Toggle-Turing-GSP.bat`，然后重启 Windows。否则 NVIDIA 驱动会以错误代码 43 停止。

[项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#steps)上还有一份教程，电脑重启时可以在手机上对照查看。

## 支持的显卡

| 系列 | 型号 | 睡眠保持 |
| :--- | :--- | :--- |
| **RTX 40** | 4090、4090 D、4080、4080 SUPER、4070 Ti SUPER、4070 Ti、4070 SUPER、4070、4060 Ti、4060，以及 4050 至 4090 笔记本 | 支持 |
| **RTX 30** | 3090 Ti、3090、3080 Ti、3080、3070 Ti、3070、3060 Ti、3060、3050，RTX 2050 及以上的许多笔记本，CMP 90HX | 支持 |
| **RTX 20** | TITAN RTX、2080 Ti、2080、2070、2060（含 SUPER），部分笔记本，Quadro RTX，CMP 40HX 和 50HX | 不支持，请用休眠 |

RTX 50 不支持，目前还没有人找到方法。GTX 16 没有 Tensor 核心，没有可解锁的内容。USB4 或 Thunderbolt 外置显卡盒也不支持。包含所有设备 ID 的完整列表见[技术细节](DETAILS.zh-CN.md#支持的硬件)。

**笔记本**最好在 BIOS 中切换为独立显卡。如果没有这个选项，请在控制面板中开启 **Idle Guard**，否则显卡空闲时可能会失去解锁。使用电池时请关闭它，因为会更耗电。

## 用户实测

这些数据来自 Issues 和 Discussions 中的用户。前后数值都来自同一台电脑，除非另有说明，单位为 FP16 的 TFLOPS。

| 显卡 | 电脑 | 之前 | 之后 | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4090 | MSI X670E Carbon, 7800X3D | 165 | **255** | [@Lizardon1024](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| RTX 4060 Laptop | Monster Tulpar T5 | 28.5 | **53.9** | [@fadedninna](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| RTX 3080 10 GB | ASRock A520M-HVS | 54.8 | **106** | [@KaengiSchmaengi](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| RTX 3070 | ASUS TUF B550M-PLUS, 5600G | 36.9 | **71.9** | [@orouge97](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| RTX 3060 12 GB | Gigabyte B760M D2H | 24.2 | **47.0** | [@henry-richard7](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| RTX 2060 | 172 W | 26.4 | **40.0** | [@SugarFluff-WildHeart](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

<details>
<summary><b>全部 15 个结果和截图</b></summary>

其他结果：

| 显卡 | 电脑 | 之前 | 之后 | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4080 | Gigabyte X870 AORUS ELITE, 9800X3D | | **174** | [@joobadooby](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| RTX 4060 Laptop | ASUS ROG Zephyrus G16 | 32.3 | **53.8** | [@KunalSoude](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| RTX 3090 Ti | ASUS PRIME Z490-P, i7-10700 | 67.5 | **136.6** (BF16) | [@m4ttfx](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| RTX 3090 | Gigabyte TRX40 AORUS MASTER, 3960X | | **117** | [@williarob](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| RTX 3080 Ti | MSI X570-A PRO | 64.5 | **119** | [@Tank-99](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| RTX 3080 Laptop | 155 W | 39.4 | **73.7** | [@offbyoneBB](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| RTX 3060 Ti | MSI PRO Z790-A, i5-14600KF | 30.0 | **61.2** | [@karadeveci](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| RTX 2050 Laptop | ASUS TUF A15 | 15.4 | **26.7** (BF16) | [@Udder664](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| RTX 2080 Ti | SDXL 图片从 42 秒缩短到 33 秒 | | **96.0** | [@tesintest](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="offbyoneBB 的 RTX 3080 Laptop，73.72 TFLOPS" width="620" /></a>

<sub>截图来自 @offbyoneBB：RTX 3080 Laptop，73.72 TFLOPS。</sub>

</details>

没有你的显卡？欢迎通过 [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) 或 [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) 把结果发给我，我会加进来。

## 哪些会变快，哪些不会

提升最大的是图片和视频生成（FLUX、SDXL、ComfyUI），其次是训练，以及本地语言模型读取长文本。输出回答时瓶颈是显存，所以 Q4 模型几乎没有变化。游戏速度和以前完全一样。

你还可以在控制面板中限制频率。在我的 4090 上，长时间运行 MiniMax-H3 时，**Sweetspot** 设置比 70% 功耗限制最多快 66 秒。玩游戏前请点击 **Gaming / Stock**。

## 安全启动与反作弊

最简单的方法是在 BIOS 中关闭 Secure Boot。

如果想保持开启，请在 BIOS 中打开 **Secure Boot → Key Management → Authorized Signatures (db)**，添加 U 盘上的 `AdaUnlock_SecureBoot.cer`。请选择 **Append**（追加），不要删除已有的密钥。

我用 Riot Vanguard（《无畏契约》《英雄联盟》）测试过：开启 Secure Boot，按一次 `I`，拔掉 U 盘，正常启动。EAC、BattlEye 和 Ricochet 我没有系统地测试过。

## 遇到问题时

<details>
<summary><b>屏幕一直黑屏</b></summary>

等待两分钟，然后长按电源键关机，再重新开机。下一次启动会自动跳过解锁，Windows 会正常启动。之后请检查 BIOS 中的 CSM 是否已关闭。

</details>

<details>
<summary><b>启动后显卡没有解锁</b></summary>

如果上次启动被中断，为了安全会跳过一次解锁，再重启一次即可。部分华硕和微星主板需要在 BIOS 中关闭 Fast Boot，`I` 才能生效。

</details>

<details>
<summary><b>还是不行</b></summary>

运行 `Setup.bat`，按 `5`，然后把日志附到 [Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)。没有日志我只能猜测。

</details>

## 安全吗？

不会刷写显卡。解锁只存在于易失性寄存器中，关机后就会消失。使用 `I` 时，启动分区上会多一个驱动，UEFI 中会多一个条目，按 `R` 可以全部移除。

不过，这是我的个人项目，而且会深入启动过程。我无法提供任何保证，使用风险由你自己承担。

## 更多

- [技术细节](DETAILS.zh-CN.md)：全部测试数据、设备 ID 和技术背景
- [睡眠与自动启动](OPERATIONS_AND_PERSISTENCE.md)、[手册](../DOCUMENTATION.md)和[更新日志](../CHANGELOG.md)（英文）
- [自行编译](DETAILS.zh-CN.md#编译测试与文档)

## 致谢

- **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)**：冷启动状态与寄存器的基础研究（[YouTube](https://www.youtube.com/@AblationLab)）
- **Zagitta & WildFlash1st**：Linux 上的 `gpu-unlock` 和 `cmp90hx-unlock`
- **[Ahsan Umair](https://github.com/ahsanumair)**：最早的 Windows 界面
- **TOTORONG & JustAResearcher**：早期的 Windows UEFI 原型
- **Igor Wallossek (Igor'sLAB)**：分析与性能测量
- 以及所有给我发送日志和测试结果的人

如果这个项目帮你节省了时间，欢迎请我喝杯咖啡：

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
