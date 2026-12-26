# Light Screen

轻量 Windows 屏幕录制工具，基于 Tauri 2 与 Windows 原生捕获 / 编码管线（WGC + D3D11 + Media Foundation），不依赖 FFmpeg。

## 功能

- 1080p / 720p，30 / 60 fps，H.264 (MP4) + AAC 音频
- 3 秒倒计时，录制时主窗口可自动隐藏
- 置顶悬浮球：计时、暂停 / 继续、停止；位置、尺寸、不透明度可调
- 系统声音与麦克风混音（可选）
- 录制历史：播放、定位文件、删除；保存目录可配置

## 开发

```sh
npm install
npm run tauri dev
```

## 构建

```sh
npm run tauri build
```

## 许可

录制管线部分改编自 `win-native-media`（MIT OR Apache-2.0），详见 `NOTICE.md`。
