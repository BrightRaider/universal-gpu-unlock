<div align="center">

# Universal GPU Unlock

[English](../README.md) | **简体中文** | [Deutsch](README.de.md)

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=zh"><img src="images/readme-hero-zh.svg" alt="让 GeForce 显卡跑 AI 更快：RTX 4090 生成一张 FLUX 图片从 25 秒缩短到 15 秒" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=zh"><img src="images/readme-check-zh.svg" alt="检查我的显卡"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="images/readme-download-zh.svg" alt="下载"></a>

</div>

NVIDIA 限制了普通 GeForce 显卡的 AI 计算速度。这个工具会在 Windows 启动之前解除限制，游戏表现不变。

## 我的显卡支持吗？

✅ **RTX 40** 和 **RTX 30**<br>
✅ **RTX 20**，需要多做一步<br>
✅ 大部分使用这些显卡的**笔记本**<br>
❌ RTX 50、GTX、AMD、Intel

不确定？[项目主页](https://brightraider.github.io/universal-gpu-unlock/?lang=zh)通常可以自动识别你的显卡，并显示能快多少。

## 三个步骤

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

**满意吗？** 再次从 U 盘启动，按 <kbd>I</kbd>。之后每次开机都会自动解锁，不再需要 U 盘。

**[查看带图片的完整步骤](https://brightraider.github.io/universal-gpu-unlock/?lang=zh#steps)**

<details>
<summary><b>请先检查 BIOS</b></summary>

- 必须关闭 **CSM**，否则屏幕可能一直黑屏。
- 关闭 **Secure Boot（安全启动）**，或者[添加我们的密钥](#安全启动与反作弊)。
- **BitLocker：** 如果硬盘已加密，请先记下恢复密钥。
- **仅 RTX 20：** 右键点击 `tools\Toggle-Turing-GSP.bat`，选择“以管理员身份运行”，然后重启 Windows。
- **启动菜单键：** `F8`（华硕）、`F11`（微星、华擎）、`F12`（技嘉）。

</details>

<details>
<summary><b>遇到问题</b></summary>

- **黑屏：** 等待两分钟，长按电源键直到关机，再重新开机。下一次启动会跳过解锁，Windows 会正常启动。
- **没有解锁：** 请再重启一次。如果上次启动被中断，会跳过一次解锁。
- **睡眠后失效：** 重启电脑。RTX 20 请用休眠代替睡眠。
- **还是不行？** 运行 `Setup.bat`，按 `5`，然后把 `Boot-Logs` 文件夹中的日志附到[新的 Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose)。

</details>

<details>
<summary><b>安全吗？怎样移除？</b></summary>

- 不会向显卡写入任何永久数据，关机后恢复原样。
- **移除：** 从 U 盘启动，按 `R`，输入 `REMOVE`，按 Enter。
- 这是个人开发的免费项目，没有任何保证，风险自负。
- 解锁在操作系统启动之前完成，所以 Linux 也能用。ZIP 中的工具是为 Windows 编写的。

</details>

### 安全启动与反作弊

- **最简单的方法：** 在 BIOS 中关闭 Secure Boot。
- **保持开启：** 在 BIOS 中打开 **Secure Boot → Key Management → Authorized Signatures (db)**，选择 **Append**（追加），再选择 U 盘上的 `AdaUnlock_SecureBoot.cer`。不要删除已有的密钥。
- **《无畏契约》《英雄联盟》（Riot Vanguard）：** 已在开启 Secure Boot 并使用自动解锁（`I`）的情况下测试。EAC、BattlEye 和 Ricochet 没有经过完整测试。

## 更多

[全部测试数据和技术细节](DETAILS.zh-CN.md) · [手册](../DOCUMENTATION.md) · [更新日志](../CHANGELOG.md) · [自行编译](DETAILS.zh-CN.md#编译测试与文档) · [在 Ko-fi 上支持](https://ko-fi.com/brightraider)

<details>
<summary><b>致谢</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)：** 开创性的显卡冷启动状态与寄存器架构研究（[GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)）。
* **Zagitta & WildFlash1st：** Linux `gpu-unlock` 与 `cmp90hx-unlock` 研究工作。
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair)：** 早期 Windows WPF 界面原型（现已由 Python 控制面板与 `gpu-unlock.exe` 接替）。
* **TOTORONG & JustAResearcher：** 早期 Windows UEFI 概念验证实现。
* **Igor Wallossek (Igor'sLAB)：** 技术分析、功耗验证与社区交流。

</details>
