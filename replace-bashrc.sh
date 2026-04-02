#!/bin/bash

# 备份当前的 ~/.bashrc 文件
echo "正在备份 ~/.bashrc 文件..."
cp ~/.bashrc ~/.bashrc.bak.$(date +%Y%m%d%H%M%S)

# 替换 ~/.bashrc 文件
echo "正在替换 ~/.bashrc 文件..."
cp ~/projects/novaterm/new-bashrc.sh ~/.bashrc

# 应用环境变量
echo "正在应用环境变量..."
source ~/.bashrc

echo "替换完成！"
echo "已备份原 ~/.bashrc 文件到 ~/.bashrc.bak.$(date +%Y%m%d%H%M%S)"
echo "已替换为新的 .bashrc 文件，修复了无限递归问题"

# 验证修复结果
echo "\n验证修复结果："
echo "PATH 长度: $(echo $PATH | wc -c) 字符"
echo "环境变量数量: $(env | wc -l)"
echo "Rust 版本: $(rustc --version 2>/dev/null || echo '未找到')"
echo "Gradle 版本: $(gradle --version 2>/dev/null || echo '未找到')"
echo "dircolors 测试: $(dircolors --version 2>/dev/null || echo '未找到')"
