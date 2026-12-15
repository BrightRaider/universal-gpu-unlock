<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md)

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=zh"><img src="images/readme-hero-zh.svg" alt="让 GeForce 显卡跑 AI 更快：RTX 4090 生成一张 FLUX 图片从 25 秒缩短到 15 秒" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=zh"><img src="images/readme-check-zh.svg" alt="检查我的显卡"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="images/readme-download-zh.svg" alt="下载"></a>

</div>

我是一名 PC 玩家，也在同一台电脑上跑 AI。NVIDIA 限制了普通 GeForce 显卡的 AI 计算速度，所以我做了这个工具。它会在 Windows 启动之前解除限制。游戏表现不变，也不会对显卡做任何永久改动。

## 有什么不同？

**据我所知，这是唯一一个在 Windows 睡眠（S3）唤醒后仍然有效的解锁工具。** 让电脑睡眠，唤醒后继续工作，不用重启，也不用 U 盘。

|  | Universal GPU Unlock | 其他 Windows 解锁工具 |
| :--- | :--- | :--- |
| **睡眠之后** | ✅ 保持解锁（RTX 30 和 40） | ❌ 失效或未经测试 |
| **开始使用** | ✅ 下载、双击、按一个键 | 有些需要自行编译 |
| **显卡** | ✅ RTX 20、30、40，笔记本，一台电脑多张显卡 | 通常只支持其中一部分 |
| **Secure Boot** | ✅ 可以保持开启，已通过 Riot Vanguard 测试 | 通常必须关闭 |

<sub>我在 2026 年 12 月对比了其他 18 个 Windows 项目的说明。如有过时内容，请告诉我。</sub>

## 60 秒快速上手

> [!IMPORTANT]
> **请先在 BIOS 中设置：** 关闭 **CSM**，否则屏幕可能一直黑屏。同时关闭 **Secure Boot**，或者[添加我的密钥](#安全启动与反作弊)。硬盘用 BitLocker 加密了吗？请先记下恢复密钥。

<table>
<tr>
<td width="33%" valign="top" align="center">
<img src="images/readme-step1.svg" alt="" width="220"><br>
<b>1. 准备 U 盘</b><br>
下载并解压 ZIP，双击 <code>Setup.bat</code>，按 <kbd>1</kbd>。
</td>
<td width="33%" valign="top" align="center">
<img src="images/readme-step2.svg" alt="" width="220"><br>
<b>2. 从 U 盘启动，按 U</b><br>
重启电脑，在启动菜单中选择 U 盘，按 <kbd>U</kbd>。
</td>
<td width="33%" valign="top" align="center">
<img src="images/readme-step3.svg" alt="" width="220"><br>
<b>3. 检查</b><br>
双击 <code>Check-GPU-Unlock.bat</code>，应显示 <code>UNLOCKED</code>。
</td>
</tr>
</table>

**成功了吗？再按一次 <kbd>I</kbd>。** 再次从 U 盘启动，按 <kbd>I</kbd>，输入 <code>INSTALL</code>。电脑会自动重启，**重启过程中不要关机。** 之后每次开机和睡眠唤醒后，显卡都会保持解锁，U 盘可以收起来了。

| 按键 | 作用 | 不需要 U 盘 | 睡眠之后 |
| :---: | :--- | :---: | :---: |
| <kbd>U</kbd> | 解锁一次，关机后恢复 | 否 | 否 |
| <kbd>P</kbd> | 解锁一次，睡眠后仍然有效 | 否 | ✅ 是 |
| <kbd>I</kbd> | **每次开机自动解锁** | ✅ 是 | ✅ 是 |
| <kbd>R</kbd> | 移除自动解锁 |  |  |
| <kbd>S</kbd> | 正常启动 Windows |  |  |

睡眠保持适用于使用传统睡眠模式（S3）的 RTX 30 和 40 电脑。许多新笔记本只有现代待机：睡眠后请重启，或使用休眠。RTX 20 也请使用休眠。

**[查看带图片的完整步骤](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#steps)**

<details>
<summary><b>RTX 20 和启动菜单键</b></summary>

- **仅 RTX 20：** 右键点击 `tools\Toggle-Turing-GSP.bat`，选择“以管理员身份运行”，然后重启 Windows。
- **启动菜单键：** `F8`（华硕）、`F11`（微星、华擎）、`F12`（技嘉）。

</details>

<details>
<summary><b>遇到问题</b></summary>

- **黑屏：** 等待两分钟，长按电源键直到关机，再重新开机。下一次启动会跳过解锁，Windows 会正常启动。
- **没有解锁：** 请再重启一次。如果上次启动被中断，会跳过一次解锁。
- **睡眠后失效：** 重启电脑，下次请使用 `P` 或 `I`。
- **还是不行？** 运行 `Setup.bat`，按 `5`，然后把 `Boot-Logs` 文件夹中的日志附到[新的 Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)。

</details>

<details>
<summary><b>安全吗？怎样移除？</b></summary>

- 不会向显卡写入任何永久数据，关机后恢复原样。
- **移除：** 从 U 盘启动，按 `R`，输入 `REMOVE`，按 Enter。
- 这是我的个人免费项目，我无法提供任何保证，风险自负。
- 解锁在操作系统启动之前完成，所以 Linux 也能用。ZIP 中的工具是为 Windows 编写的。

</details>

## 我的显卡支持吗？

✅ **RTX 40** 和 **RTX 30**<br>
✅ **RTX 20**，需要多做一步（见上文）<br>
✅ 大部分使用这些显卡的**笔记本**<br>
❌ RTX 50、GTX、AMD、Intel

不确定？[项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)通常可以自动识别你的显卡，并显示能快多少。

## 哪些会变快？

| 例子 | 显卡 | 之前 | 之后 | 提升 |
| :--- | :--- | ---: | ---: | ---: |
| 一张 AI 图片（FLUX） | RTX 4090 | 25.0 秒 | **15.2 秒** | +64% |
| 一段 AI 视频（MiniMax-H3） | RTX 4090 | 304 秒 | **223 秒** | +36% |
| 一张 AI 图片（SDXL） | RTX 2080 Ti | 42 秒 | **33 秒** | +27% |
| 纯 AI 计算 | RTX 3070 | 36.9 TFLOPS | **71.9 TFLOPS** | +95% |
| 纯 AI 计算 | RTX 3060 Ti | 30.0 TFLOPS | **61.2 TFLOPS** | +104% |

训练模型和让本地聊天机器人读取长文本也会变快。游戏和大多数本地聊天机器人的输出速度保持不变。[全部测试数据](DETAILS.zh-CN.md)

## 安全启动与反作弊

- **最简单的方法：** 在 BIOS 中关闭 Secure Boot。
- **保持开启：** 在 BIOS 中打开 **Secure Boot → Key Management → Authorized Signatures (db)**，选择 **Append**（追加），再选择 U 盘上的 `AdaUnlock_SecureBoot.cer`。不要删除已有的密钥。
- **《无畏契约》《英雄联盟》（Riot Vanguard）：** 已在开启 Secure Boot 并使用自动解锁（`I`）的情况下测试。EAC、BattlEye 和 Ricochet 没有经过完整测试。

## 控制面板

显示显卡是否已解锁、测试速度，并在 AI 工作时节省电力。双击 `Launch-Dashboard.bat` 启动。

<div align="center">
<img src="images/dashboard.png" alt="Windows 中的控制面板" width="560">
</div>

## 更多

[全部测试数据和技术细节](DETAILS.zh-CN.md) · [睡眠保持的原理](OPERATIONS_AND_PERSISTENCE.md) · [手册](../DOCUMENTATION.md) · [更新日志](../CHANGELOG.md) · [自行编译](DETAILS.zh-CN.md#编译测试与文档) · [在 Ko-fi 上支持](https://ko-fi.com/brightraider)

<details>
<summary><b>致谢</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)：** 开创性的显卡冷启动状态与寄存器架构研究（[GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)）。
* **Zagitta & WildFlash1st：** Linux `gpu-unlock` 与 `cmp90hx-unlock` 研究工作。
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair)：** 早期 Windows WPF 界面原型（现已由 Python 控制面板与 `gpu-unlock.exe` 接替）。
* **TOTORONG & JustAResearcher：** 早期 Windows UEFI 概念验证实现。
* **Igor Wallossek (Igor'sLAB)：** 技术分析、功耗验证与社区交流。

</details>
