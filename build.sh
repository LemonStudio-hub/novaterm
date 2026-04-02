#!/bin/bash

# 设置 Android NDK 路径
ANDROID_NDK_HOME=/home/dev/projects/novaterm/android-sdk/ndk/25.2.9519653

# 设置目标架构
target_arch="aarch64-linux-android"

# 进入 Rust 目录
cd rust || exit 1

# 安装目标架构的工具链
rustup target add $target_arch

# 设置交叉编译环境变量
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang"

# 构建 Rust 代码
cargo build --target $target_arch --release

# 复制生成的库文件到 Android 项目
cp target/$target_arch/release/libnovaterm_core.so ../android/app/src/main/cpp/

# 进入 Android 目录
cd ../android || exit 1

# 构建 Android 项目
./gradlew build

echo "Build completed successfully!"
