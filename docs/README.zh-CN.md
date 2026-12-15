<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md)

**让 GeForce RTX 20、30 和 40 显卡跑 AI 更快。<br>完全免费，不会对显卡做任何永久改动。**

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

### [从这里开始：检查你的显卡，按步骤操作](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)

<img src="images/dashboard-unlocked.png" alt="控制面板显示一块已解锁的 RTX 4090" width="640" />

</div>

NVIDIA 限制了普通 GeForce 显卡的 AI 计算速度。这个工具会在 Windows 启动之前解除限制。你可以继续使用普通的 NVIDIA 驱动，游戏表现不变。

## 我的显卡支持吗？

| 你的显卡 | |
| :--- | :--- |
| **RTX 40** 和 **RTX 30** | 支持 |
| **RTX 20** | 支持，需要多做一步（见下文） |
| 使用这些显卡的**笔记本** | 大部分支持。完整列表见[项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)。 |
| RTX 50、GTX 16 及更早、AMD、Intel、外置显卡盒 | 不支持 |

## 哪些会变快？

| 例子 | 之前 | 之后 |
| :--- | ---: | ---: |
| 一张 AI 图片（FLUX，RTX 4090） | 25.0 秒 | **15.2 秒** |
| 一段 AI 视频（MiniMax-H3，RTX 4090） | 304 秒 | **223 秒** |
| 一张 AI 图片（SDXL，RTX 2080 Ti） | 42 秒 | **33 秒** |

训练模型和让本地聊天机器人读取长文本也会变快。游戏和大多数本地聊天机器人的输出速度保持不变。

## 开始使用

**先检查：**
- 必须在 BIOS 中关闭 **CSM**，否则屏幕可能一直黑屏。
- 在 BIOS 中关闭 **Secure Boot（安全启动）**，或者[添加我们的密钥](#安全启动与反作弊)。
- 硬盘用 **BitLocker** 加密了吗？请先记下恢复密钥。
- **仅 RTX 20：** 右键点击 `tools\Toggle-Turing-GSP.bat`，选择“以管理员身份运行”，然后重启 Windows。

**然后：**
1. **准备 U 盘：** [下载 ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest) 并解压。插入 U 盘（FAT32），双击 `Setup.bat`，按 `1`。
2. **从 U 盘启动：** 重启电脑，反复按启动菜单键：`F8`（华硕）、`F11`（微星、华擎）或 `F12`（技嘉）。选择带有“USB”的选项。
3. **按 `U`。** 显卡会被解锁，Windows 自动启动。
4. **检查：** 双击 `Check-GPU-Unlock.bat`。看到 `UNLOCKED` 或 `LOG_UNLOCK_OK` 就表示成功。
5. **永久生效：** 再次从 U 盘启动，按 `I`，输入 `INSTALL`，按 Enter。电脑会自动重启。**重启过程中不要关机。** 之后就不再需要 U 盘。

## 遇到问题？

- **黑屏：** 等待两分钟，长按电源键直到关机，再重新开机。下一次启动会跳过解锁，Windows 会正常启动。
- **睡眠后解锁失效：** 重启电脑。RTX 20 请用休眠代替睡眠。
- **更多解答：** [项目主页上的帮助](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#help)。
- **还是不行？** 运行 `Setup.bat`，按 `5`，然后把 `Boot-Logs` 文件夹中的日志附到[新的 Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)。

## 须知

- **不会永久改动显卡：** 关机后显卡恢复原样。
- **移除方法：** 从 U 盘启动，按 `R`，输入 `REMOVE`，按 Enter。
- **风险自负：** 这是个人开发的免费项目，没有任何保证。
- **Linux：** 解锁在操作系统启动之前完成，所以 Linux 也能用。ZIP 中的工具是为 Windows 编写的。

### 安全启动与反作弊

- **最简单的方法：** 在 BIOS 中关闭 Secure Boot。
- **想保持开启：** 在 BIOS 中打开 **Secure Boot → Key Management → Authorized Signatures (db)**，选择 **Append**（追加），再选择 U 盘上的 `AdaUnlock_SecureBoot.cer`。不要删除已有的密钥。
- **《无畏契约》和《英雄联盟》（Riot Vanguard）：** 已在开启 Secure Boot 并使用自动解锁（`I`）的情况下测试。EAC、BattlEye 和 Ricochet 没有经过完整测试。

## 更多

- [全部测试数据、选项和技术细节](DETAILS.zh-CN.md)
- [完整手册](../DOCUMENTATION.md) · [睡眠与自动启动](OPERATIONS_AND_PERSISTENCE.md) · [更新日志](../CHANGELOG.md)（均为英文）
- [自行编译](DETAILS.zh-CN.md#编译测试与文档)

## 致谢

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)：** 开创性的显卡冷启动状态与寄存器架构研究（[GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)）。
* **Zagitta & WildFlash1st：** Linux `gpu-unlock` 与 `cmp90hx-unlock` 研究工作。
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair)：** 早期 Windows WPF 界面原型（现已由 Python 控制面板与 `gpu-unlock.exe` 接替）。
* **TOTORONG & JustAResearcher：** 早期 Windows UEFI 概念验证实现。
* **Igor Wallossek (Igor'sLAB)：** 技术分析、功耗验证与社区交流。

## 支持项目

帮你节省时间了吗？欢迎[在 Ko-fi 上请我喝杯咖啡](https://ko-fi.com/brightraider)，用于后续更新和测试硬件。
