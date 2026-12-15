# WinGlow · 桌面应用

当前桌面版在这里开发和构建，使用 Rust、Tauri 2 和 React。实际版本以 [package.json](package.json) 为准，根目录的旧 C# 工程不用于新版打包。

使用说明见仓库 [README](../README.md)，维护约定见 [development.md](../docs/development.md)。

在本目录下先安装依赖，再按需启动开发环境、测试或打包。

```powershell
npm ci
npm run tauri dev
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build -- --bundles nsis
```

浏览器预览只展示界面，应用按钮禁用。真实字体修改需在 Windows 应用中操作，先备份再写入。系统实测不包含在浏览器验证结果中。
