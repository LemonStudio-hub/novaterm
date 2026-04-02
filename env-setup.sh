#!/bin/bash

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

# 应用环境变量
source ~/.bashrc

echo "环境变量配置完成！"
echo "请将上述环境变量添加到 ~/.bashrc 文件中，或运行：source $HOME/projects/novaterm/env-setup.sh"
