cmake_minimum_required(VERSION 3.22.1)

project("novaterm")

# 添加 Rust 生成的库
add_library(
        novaterm_core
        SHARED
        # 这里会由 build.sh 脚本复制生成的库文件
        IMPORTED
)

# 配置库的导入路径
set_target_properties(
        novaterm_core
        PROPERTIES
        IMPORTED_LOCATION
        ${CMAKE_SOURCE_DIR}/../../../rust/target/aarch64-linux-android/release/libnovaterm_core.so
)

# 包含头文件目录
include_directories(${CMAKE_SOURCE_DIR}/../../../rust/target/include)

# 链接其他必要的库
target_link_libraries(
        novaterm_core
        # 这里可以添加其他需要的库
)
