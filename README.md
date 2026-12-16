<p align="center"><img src="WinGlow.App/src/assets/app-icon.png" width="76" alt="WinGlow"></p>

# WinGlow · Windows 桌面美化

**只想把右键菜单缩短，不必换掉整套桌面。** 可以分别调字体、菜单、任务栏、窗口和壁纸，也可以一次应用推荐组合。修改前先备份，备份失败就停止。

**[下载 Windows x64 版](https://github.com/soberbw-hash/WinGlow/releases/latest)** · [v1.1.21 更新说明](docs/release-1.1.21.md) · [备份与还原](docs/development.md) · [字体许可](字体授权说明.md)

![WinGlow 首页：一键优化与字体、右键菜单、基础美化、还原入口](docs/readme/home.jpg)

<sub>界面图取自浏览器预览，用于辨认入口。预览模式不能把设置应用到 Windows。</sub>

## 下载之前，先看系统版本

- **Windows 10 / 11 x64**：应用依赖 WebView2。日常使用推荐安装版 `Setup.exe`，想免安装则选 `Portable.zip` 并完整解压。请核对同一版本的 `SHA256SUMS.txt`。
- **Windows 11**：可使用任务栏美化。窗口材质需要 **Windows 11 22H2 或更高版本**，具体开关随设备支持情况开放。
- **从旧系列迁移**：新版从 1.0.0 重新编号，第一次手动安装。原有备份不要删除；后续在「设置与还原」检查更新。

[固定版本下载 · v1.1.21](https://github.com/soberbw-hash/WinGlow/releases/tag/v1.1.21) · [安装版](https://github.com/soberbw-hash/WinGlow/releases/download/v1.1.21/WinGlow-1.1.21-Setup.exe) · [便携版](https://github.com/soberbw-hash/WinGlow/releases/download/v1.1.21/WinGlow-1.1.21-Portable.zip) · [校验值](https://github.com/soberbw-hash/WinGlow/releases/download/v1.1.21/SHA256SUMS.txt)

## 第一次用，先改一处

**先保存工作，等文件复制完成。** 字体修改、撤销和部分还原会重启资源管理器，桌面和任务栏可能短暂消失，文件夹窗口可能关闭。

### 文字太细，先看前后对照

在「字体」选 HarmonyOS Sans 标准或粗体、思源黑体或苹方，比较更换前后的显示再点应用。部分程序需要重新打开或注销后才会采用新字体。

### 右键菜单太长，先找到具体位置

1. 进入「右键菜单」，在常用位置、文件类型和其他位置之间切换，按名称或显示状态筛选。
2. 对照程序图标与实际位置，只隐藏不需要的命令。同一命令的重复注册会合并，无法单独开关的动态扩展按组处理。
3. 希望批量减少附加项，再用「一键精简」。它不重新开启手动关闭的项。隐藏扫描或加密菜单入口不等于关闭防护或改变磁盘加密。

菜单识别字典离线可用，随软件更新。部分多余压缩命令通过 Breeze 过滤，关闭 Breeze 后该项过滤不再生效。菜单切换不会主动重启桌面。

### 单独调任务栏、窗口、开始菜单或壁纸

![基础美化页：任务栏、窗口背景、开始菜单和动态壁纸分别控制](docs/readme/appearance.jpg)

| 目标 | 怎么调 | 为什么效果可能不同 |
| --- | --- | --- |
| 任务栏通透一点 | 选择模糊和细线 | 对比桌面、最大化窗口、开始菜单和搜索状态，留意时钟对比度 |
| 窗口背景更柔和 | 选择云母或亚克力 | 通常作用于系统背景或标题栏，自绘、不透明窗口可能没有变化 |
| 调整开始菜单 | 改背景浓度和圆角 | 外观跟随系统明暗主题 |
| 放自己的动态壁纸 | 在「基础美化」另装约 218 MB 的可选引擎，导入视频或动图 | 默认静音。部分内置深色壁纸会调整系统与应用的明暗组合，自定义壁纸保留当前颜色设置 |
| 隐藏桌面快捷方式角标 | 分别检查箭头和盾牌显示 | 盾牌效果取决于 Windows 和图标来源，显示变化不改变系统授权 |

**如果选「一键优化」**，一次会涉及鸿蒙粗体、图标角标、菜单精简、Breeze、任务栏模糊和细线、窗口与开始菜单等设置。动态壁纸引擎可稍后再装，不需要为了改字体下载它。

## 想改回去，先选对还原范围

![还原范围示意：撤销最近修改是回到上一步，分类还原只动一类，一键还原恢复默认字体及最早菜单备份并关闭受管效果](docs/readme/restore-scope.svg)

| 现在想做什么 | 选择 | 结果 |
| --- | --- | --- |
| 刚才改错了一处 | 撤销最近修改 | 回到最近一次操作前，不等于历史版本任选 |
| 只想换回字体或菜单 | 恢复默认字体、还原右键菜单、还原基础美化 | 只处理所选类别。关闭 Breeze 后可能还需注销 |
| 不再使用整套效果 | 一键还原 | 恢复 Windows 默认字体、图标角标和最早可用的菜单备份，关闭受管美化。保留可读字号，不改变显示缩放 |

**一键还原不是系统还原点。** 它不扫描或修复系统文件，也无法倒推从未备份的第三方设置。若普通还原无效，先打开「设置与还原」查看备份；Windows 系统扫描修复是单独的操作，可能联网并要求重启。

## 常见问题

- **点叉以后怎么还在运行？** 叉号只隐藏窗口。单击托盘图标可重新打开，右键选择退出才完全关闭。
- **图标出现黑块？** v1.1.21 修复了部分与隐藏箭头相关的问题。旧版本可先核对版本，在新版重新应用开关并刷新桌面。
- **更新怎么安装？** 启动后检查，下载并验证签名，准备好后提示安装并重新打开。历史记录见 [Releases](https://github.com/soberbw-hash/WinGlow/releases)。

<details>
<summary>开发与验证：从哪个目录开始？</summary>

当前主程序是 [WinGlow.App](WinGlow.App/README.md)，使用 Tauri 2、Rust、React 和 TypeScript。根目录 C# 工程是历史实现，不用于新版打包。

```powershell
cd WinGlow.App
npm ci
npm run tauri dev
```

停止开发进程后运行 `npm run build`、`npm run check:core`。真实 Windows 上的字体写入、资源管理器刷新和恢复需要单独验证。签名与打包流程见[发布说明](docs/release.md)，不要把签名密钥放进仓库。

[既有验证范围](docs/verification-1.1.14.md) · [产品方向](docs/product-direction.md) · [桌面工具评估](docs/visual-integration-proposal.md) · [官方图标](docs/branding/README.md)

</details>

## 许可

应用源码采用 [MIT](LICENSE)。[字体](字体授权说明.md)、Breeze、TranslucentTB、Windhawk、Lively 和 ContextMenuManager 字典各自适用原有许可与声明。请同时核对 [licenses](licenses/) 和字体资源目录。
