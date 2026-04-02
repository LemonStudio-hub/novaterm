# Novaterm - 高性能 Android 终端模拟器

Novaterm 是一款基于 Rust + Kotlin 构建的高性能 Android 终端模拟器，致力于突破现有终端的性能瓶颈，提供流畅的终端体验。

## 技术栈

- **前端**：Kotlin + Android SDK
- **后端**：Rust
- **通信**：JNI/NDK
- **构建工具**：Gradle + Cargo

## 功能特性

### 1. 终端设置选项
- 终端尺寸自定义设置（宽度和高度调整）
- 5 种预设颜色主题（默认、暗色、亮色、绿黑、蓝黑）
- 字体类型、大小和粗细的设置选项
- 直观易用的设置界面，具有实时预览功能

### 2. 用户设置持久化存储
- 将用户终端设置保存到 SharedPreferences 中
- 应用启动时自动加载保存的用户设置
- 提供"恢复默认设置"功能

### 3. 多标签页终端管理系统
- 标签页创建、切换、重命名和关闭功能
- 每个标签页对应独立的终端实例，保持各自的会话状态
- 支持标签页拖拽排序功能
- 标签页数量限制机制（最多 8 个）

### 4. 增强命令执行与管理能力
- 支持 15 种常用系统命令的模拟实现
- 命令历史记录功能，支持向上/向下箭头查看历史命令
- 命令历史记录持久化保存到本地存储
- 命令自动补全功能

### 5. 性能优化与渲染改进
- 终端内容的增量渲染机制
- 优化的 ANSI 转义序列解析引擎
- 终端内容滚动优化
- 内存使用监控

## 安装方法

### 前提条件
- Android SDK (API 级别 34)
- Android NDK (r25c 或更高版本)
- Rust 1.70 或更高版本
- Gradle 8.0 或更高版本

### 构建步骤

1. **克隆仓库**
   ```bash
   git clone git@github.com:LemonStudio-hub/novaterm.git
   cd novaterm
   ```

2. **配置环境变量**
   ```bash
   # 设置 Android SDK 和 NDK 路径
   export ANDROID_SDK_ROOT=/path/to/android-sdk
   export ANDROID_NDK_ROOT=/path/to/android-ndk
   
   # 设置 Rust 目标
   rustup target add aarch64-linux-android
   ```

3. **构建 Rust 库**
   ```bash
   cd rust
   cargo build --target aarch64-linux-android
   ```

4. **构建 Android 应用**
   ```bash
   cd ../android
   ./gradlew assembleDebug
   ```

5. **安装到设备**
   ```bash
   ./gradlew installDebug
   ```

## 使用说明

1. **启动应用**：点击 Novaterm 图标启动应用
2. **创建标签页**：点击右下角的 "+" 按钮创建新标签页
3. **执行命令**：在命令输入框中输入命令，按 Enter 键执行
4. **查看历史命令**：使用上下箭头键查看历史命令
5. **自动补全**：按 Tab 键进行命令自动补全
6. **修改设置**：点击右上角的 "Settings" 按钮进入设置界面

## 支持的命令

- `ls`：列出目录内容
- `cd`：切换目录
- `pwd`：显示当前目录
- `mkdir`：创建目录
- `rmdir`：删除目录
- `rm`：删除文件
- `cp`：复制文件
- `mv`：移动文件
- `cat`：查看文件内容
- `grep`：搜索文本
- `find`：查找文件
- `chmod`：修改文件权限
- `echo`：输出文本
- `clear`：清空终端
- `help`：显示帮助信息

## 项目结构

```
novaterm/
├── android/              # Android 应用代码
│   ├── app/             # 应用主目录
│   │   └── src/main/    # 源代码目录
│   │       ├── java/    # Kotlin 代码
│   │       ├── res/     # 资源文件
│   │       └── cpp/     # JNI 代码
│   └── build.gradle     # Gradle 构建文件
├── rust/                # Rust 核心代码
│   ├── src/             # Rust 源代码
│   │   ├── ansi/        # ANSI 转义序列解析
│   │   ├── core/        # 终端核心功能
│   │   ├── executor/    # 命令执行器
│   │   ├── jni/         # JNI 接口
│   │   ├── render/      # 渲染引擎
│   │   └── lib.rs       # 库入口
│   └── Cargo.toml       # Cargo 配置文件
├── .gitignore           # Git 忽略文件
└── README.md            # 项目文档
```

## 性能优化

1. **Rust 核心**：使用 Rust 实现性能关键部分，提供高并发和内存安全
2. **增量渲染**：只更新变化的内容区域，减少渲染开销
3. **ANSI 解析优化**：优化 ANSI 转义序列解析引擎，提高解析速度
4. **内存管理**：使用 Rust 的所有权系统和智能指针，避免内存泄漏

## 未来计划

- 支持更多终端命令
- 添加 SSH 远程连接功能
- 实现终端分屏功能
- 支持更多颜色主题和字体
- 优化触摸交互体验

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License
