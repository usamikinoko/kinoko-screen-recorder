# Kinoko Screen Recorder

轻量 Windows 屏幕录制工具，基于 Tauri 2 与 Windows 原生捕获 / 编码管线（WGC + D3D11 + Media Foundation），不依赖 FFmpeg。

## 功能

- 三种录制模式：全屏、指定窗口、自定义选区
- 原始 / 1080p / 720p 分辨率（保持原比例），30 / 60 fps
- 智能可变码率（Quality VBR，类似 OBS 的 CRF/CQP 思路）：按画面复杂度自动分配码率
- H.264 High + CABAC + AAC 48 kHz，MP4 写入 BT.709 / Limited 色彩标记
- 画面饱和度调节、鼠标指针开关、系统声音与麦克风混音
- 无边框主窗口与自定义标题栏，关闭窗口后隐藏到系统托盘，可从托盘重新打开或退出
- 浅色 / 深色主题，八种主题色（红橙黄绿蓝青紫灰），统一 4px 圆角与素色色板
- 全局录制热键（默认 `Ctrl+Shift+R`），支持在设置页自定义
- 设置页可调节悬浮球尺寸、不透明度、计时显示、位置重置，以及内存刷新间隔
- 可拖拽置顶悬浮球：计时、暂停 / 继续、停止
- 录制历史：播放、定位文件、删除；保存目录可配置
- 底部状态栏显示应用内存占用与 GitHub 仓库入口

## 录制管线

- Windows Graphics Capture (WGC) 采集 BGRA
- D3D11 Pixel Shader 完成色彩空间转换与缩放：sRGB Full → BT.709 Limited，可调饱和度
- Media Foundation H.264 编码器使用 Quality 模式（标准 55 / 高 70 / 极高 85）与 2 秒 GOP
- 固定帧率调度：静态画面复用帧，编码落后时按时间轴丢帧而不拉长/压缩视频时长
- 输出后写入 MP4 `colr` 原子（BT.709 / Limited），保证播放器色彩一致

## 一键脚本

- 开发启动：双击 `run.bat`（自动检查 Node/Rust、安装依赖、启动 Tauri 开发模式）
- 单文件打包：双击 `build.bat`（生成 `release\KinokoScreenRecorder.exe`，前端资源已内嵌，可直接运行；依赖系统 WebView2 Runtime）

也可手动执行：

```sh
npm install
npm run tauri dev
npx tauri build --no-bundle
```

仓库：https://github.com/usamikinoko/kinoko-screen-recorder

## 许可

录制管线部分改编自 `win-native-media`（MIT OR Apache-2.0），详见 `NOTICE.md`。
