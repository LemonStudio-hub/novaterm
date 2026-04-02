# Novaterm 技术文档

## 1. 架构设计

Novaterm 采用 Rust + Kotlin 混合架构，将性能关键部分用 Rust 实现，UI 和用户交互用 Kotlin 实现。这种架构充分发挥了 Rust 的性能优势和 Kotlin 的开发效率。

### 1.1 整体架构

```
+------------------------+
|       Kotlin UI        |
|  (MainActivity,        |
|   SettingsActivity)    |
+------------------------+
            |
            v
+------------------------+
|         JNI/NDK        |
|  (Java Native Interface) |
+------------------------+
            |
            v
+------------------------+
|       Rust Core        |
|  (TerminalCore,        |
|   ANSI Parser,         |
|   Command Executor)    |
+------------------------+
```

### 1.2 模块划分

| 模块 | 语言 | 职责 | 文件位置 |
|------|------|------|----------|
| 主界面 | Kotlin | 处理用户交互，显示终端内容 | `android/app/src/main/java/com/novaterm/MainActivity.kt` |
| 设置界面 | Kotlin | 管理用户设置，提供设置界面 | `android/app/src/main/java/com/novaterm/SettingsActivity.kt` |
| JNI 接口 | Rust | 提供 Java 与 Rust 之间的通信 | `rust/src/jni/mod.rs` |
| 终端核心 | Rust | 管理终端状态，执行命令 | `rust/src/core/mod.rs` |
| ANSI 解析器 | Rust | 解析 ANSI 转义序列 | `rust/src/ansi/mod.rs` |
| 命令执行器 | Rust | 执行系统命令 | `rust/src/executor/mod.rs` |
| 渲染引擎 | Rust | 渲染终端内容 | `rust/src/render/mod.rs` |

## 2. 核心功能实现

### 2.1 多标签页管理

**实现原理**：
- 使用 `TerminalTab` 数据类存储标签页信息
- 每个标签页对应独立的命令历史记录
- 标签页切换时保存当前状态，加载目标标签页状态

**关键代码**：
- `createNewTab()`：创建新标签页
- `switchTab(index)`：切换标签页
- `closeTab(index)`：关闭标签页
- `updateTabStyles()`：更新标签页样式

### 2.2 命令执行与管理

**实现原理**：
- 通过 JNI 调用 Rust 核心执行命令
- 命令历史记录保存在 `SharedPreferences` 中
- 命令自动补全通过 Rust 核心提供的 `autocomplete_command` 方法实现

**关键代码**：
- `executeCommand()`：执行命令
- `navigateHistory(up)`：导航命令历史
- `handleTabComplete()`：处理命令自动补全
- `loadCommandHistory(tabId)`：加载命令历史
- `saveCommandHistory(tabId, history)`：保存命令历史

### 2.3 终端设置

**实现原理**：
- 设置保存在 `SharedPreferences` 中
- 应用启动时加载设置并应用
- 设置变更后实时更新终端外观

**关键代码**：
- `loadAndApplySettings()`：加载并应用设置
- `applyTheme(theme)`：应用颜色主题
- `applyFontSettings(font, fontSize, fontStyle)`：应用字体设置

### 2.4 性能优化

**实现原理**：
- 增量渲染：只更新变化的内容区域
- ANSI 解析优化：快速路径处理，减少不必要的操作
- 内存管理：使用 Rust 的所有权系统和智能指针

**关键代码**：
- `AnsiParser::parse()`：优化的 ANSI 解析
- `TerminalState::write_char()`：添加脏区域标记
- `TerminalState::write_string()`：批量写入，减少函数调用开销

## 3. 技术细节

### 3.1 JNI 通信

**实现原理**：
- 使用 `jni`  crate 提供的接口
- 通过 `#[no_mangle]` 标记暴露 Rust 函数给 Java
- 使用 `CString` 和 `JString` 进行字符串转换

**关键函数**：
- `Java_com_novaterm_MainActivity_initTerminalNative`：初始化终端
- `Java_com_novaterm_MainActivity_executeCommandNative`：执行命令
- `Java_com_novaterm_MainActivity_getTerminalContentNative`：获取终端内容
- `Java_com_novaterm_MainActivity_setTerminalSizeNative`：设置终端大小
- `Java_com_novaterm_MainActivity_autocompleteCommandNative`：命令自动补全

### 3.2 终端状态管理

**实现原理**：
- 使用 `TerminalState` 结构体存储终端状态
- 终端缓冲区使用单一的 `Vec<char>` 来存储所有字符，减少内存分配
- 脏区域标记用于增量渲染

**关键字段**：
- `width`：终端宽度
- `height`：终端高度
- `cursor_x`：光标 X 坐标
- `cursor_y`：光标 Y 坐标
- `buffer`：终端缓冲区
- `dirty_regions`：脏区域标记

### 3.3 命令执行

**实现原理**：
- 内置命令直接在 Rust 中模拟实现
- 外部命令通过 `Command` 执行
- 命令执行结果返回给 Kotlin 显示

**支持的命令**：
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

### 3.4 渲染机制

**实现原理**：
- 增量渲染：只更新标记为脏的区域
- ANSI 转义序列解析：处理颜色、光标移动等指令
- 滚动优化：支持大量输出时的流畅滚动

**关键组件**：
- `AnsiParser`：解析 ANSI 转义序列
- `RenderEngine`：渲染终端内容
- `TerminalState`：管理终端状态和脏区域

## 4. 性能优化策略

### 4.1 Rust 核心优化

1. **内存管理**：
   - 使用 `Vec<char>` 作为终端缓冲区，减少内存分配
   - 脏区域标记避免全屏幕重绘

2. **ANSI 解析优化**：
   - 快速路径处理：对于不含 ESC 字符的纯文本，直接批量写入
   - 减少不必要的操作：避免使用 `char::from_u32` 对 ASCII 字符进行转换

3. **命令执行优化**：
   - 内置命令直接在 Rust 中实现，避免外部进程调用
   - 命令历史记录使用 `Stack` 存储，快速访问最近命令

### 4.2 Kotlin 前端优化

1. **UI 优化**：
   - 使用 `TextView` 显示终端内容，避免复杂的自定义视图
   - 标签页切换时只更新必要的 UI 元素

2. **设置管理**：
   - 设置保存在 `SharedPreferences` 中，快速读取
   - 设置变更后实时应用，避免重启应用

3. **命令历史**：
   - 每个标签页独立的命令历史，避免混淆
   - 历史记录持久化，支持跨会话访问

## 5. 安全性考虑

1. **JNI 安全**：
   - 使用 `unsafe` 块处理 JNI 调用，确保内存安全
   - 避免使用可变静态变量，使用 `Option<TerminalCore>` 存储全局终端核心实例

2. **命令执行安全**：
   - 内置命令在安全的沙箱中执行
   - 避免执行危险的系统命令

3. **内存安全**：
   - Rust 的所有权系统和借用检查器确保内存安全
   - 避免内存泄漏和悬垂指针

## 6. 未来扩展

1. **SSH 远程连接**：
   - 添加 SSH 客户端功能
   - 支持远程服务器连接和管理

2. **终端分屏**：
   - 实现终端分屏功能，支持同时显示多个终端
   - 分屏间可以独立操作

3. **更多命令支持**：
   - 扩展内置命令集
   - 支持更多系统命令的模拟实现

4. **自定义主题**：
   - 支持用户自定义颜色主题
   - 提供主题导入/导出功能

5. **触摸交互优化**：
   - 优化触摸操作，支持手势操作
   - 添加虚拟键盘快捷键

## 7. 构建与部署

### 7.1 构建流程

1. **构建 Rust 库**：
   ```bash
   cd rust
   cargo build --target aarch64-linux-android
   ```

2. **构建 Android 应用**：
   ```bash
   cd ../android
   ./gradlew assembleDebug
   ```

3. **安装到设备**：
   ```bash
   ./gradlew installDebug
   ```

### 7.2 环境配置

- **Android SDK**：API 级别 34
- **Android NDK**：r25c 或更高版本
- **Rust**：1.70 或更高版本
- **Gradle**：8.0 或更高版本

### 7.3 依赖管理

**Rust 依赖**：
- `jni`：JNI 接口
- `serde_json`：JSON 序列化/反序列化

**Kotlin 依赖**：
- Android SDK
- AndroidX

## 8. 故障排除

### 8.1 常见问题

1. **Rust 编译错误**：
   - 确保安装了正确的目标：`rustup target add aarch64-linux-android`
   - 检查 NDK 路径是否正确配置

2. **JNI 链接错误**：
   - 确保 Rust 库编译成功
   - 检查 `System.loadLibrary("novaterm_core")` 是否正确

3. **终端显示问题**：
   - 检查终端尺寸设置是否合理
   - 确保颜色主题配置正确

4. **命令执行失败**：
   - 检查命令是否被支持
   - 确保文件系统权限正确

### 8.2 调试技巧

1. **Rust 调试**：
   - 使用 `cargo build --target aarch64-linux-android --debug` 构建调试版本
   - 使用 `println!` 输出调试信息

2. **Kotlin 调试**：
   - 使用 Android Studio 的调试工具
   - 查看 Logcat 日志

3. **性能分析**：
   - 使用 Android Profiler 分析性能
   - 检查内存使用和 CPU 使用率

## 9. 结论

Novaterm 通过 Rust + Kotlin 混合架构，实现了高性能的 Android 终端模拟器。其核心优势包括：

1. **高性能**：Rust 实现的核心提供了出色的性能
2. **可扩展性**：模块化设计便于添加新功能
3. **用户友好**：直观的界面和丰富的设置选项
4. **安全可靠**：Rust 的内存安全保证

通过不断优化和扩展，Novaterm 有望成为 Android 平台上最强大的终端模拟器之一。
