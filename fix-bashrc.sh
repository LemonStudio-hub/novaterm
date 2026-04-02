#!/bin/bash

# 备份当前的 ~/.bashrc 文件
echo "正在备份 ~/.bashrc 文件..."
cp ~/.bashrc ~/.bashrc.bak

# 修复 ~/.bashrc 文件，移除导致无限递归的部分
echo "正在修复 ~/.bashrc 文件..."

# 保留 .bashrc 文件的前部分，移除末尾的重复内容
tail -n +1 ~/.bashrc | head -n -20 > ~/.bashrc.tmp

# 添加正确的环境变量配置
cat >> ~/.bashrc.tmp << "EOF"

# Rust 环境变量
export PATH="$HOME/.cargo/bin:$PATH"

# Android SDK 环境变量
export ANDROID_HOME="$HOME/projects/novaterm/android-sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/34.0.0:$PATH"

# NDK 环境变量
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/26.1.10909125"
export PATH="$ANDROID_NDK_HOME:$PATH"

# Gradle 环境变量
export GRADLE_HOME="$HOME/projects/novaterm/gradle"
export PATH="$GRADLE_HOME/bin:$PATH"
EOF

# 替换原文件
mv ~/.bashrc.tmp ~/.bashrc

# 应用环境变量
echo "正在应用环境变量..."
source ~/.bashrc

echo "修复完成！"
echo "已备份原 ~/.bashrc 文件到 ~/.bashrc.bak"
echo "已修复环境变量配置，移除了导致无限递归的部分"

# 验证修复结果
echo "\n验证修复结果："
echo "PATH 长度: $(echo $PATH | wc -c) 字符"
echo "环境变量数量: $(env | wc -l)"
echo "Rust 版本: $(rustc --version 2>/dev/null || echo '未找到')"
echo "Gradle 版本: $(gradle --version 2>/dev/null || echo '未找到')"
