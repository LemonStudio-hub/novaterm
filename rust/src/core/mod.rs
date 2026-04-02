//! 终端核心模块
//! 负责终端的基本功能，如命令解析、执行环境管理等

/// 终端状态结构
#[derive(Debug)]
pub struct TerminalState {
    /// 终端宽度
    pub width: u32,
    /// 终端高度
    pub height: u32,
    /// 光标位置
    pub cursor_x: u32,
    pub cursor_y: u32,
    /// 终端缓冲区 - 使用单一的 Vec<char> 来存储所有字符，减少内存分配
    pub buffer: Vec<char>,
    /// 环境变量
    pub environment: std::collections::HashMap<String, String>,
    /// 脏区域 - 用于增量渲染
    pub dirty_regions: Vec<(u32, u32, u32, u32)>, // (start_x, start_y, end_x, end_y)
}

impl TerminalState {
    /// 创建新的终端状态
    pub fn new(width: u32, height: u32) -> Self {
        // 初始化缓冲区 - 使用单一的 Vec<char> 来存储所有字符
        let buffer_size = (width * height) as usize;
        let mut buffer = Vec::with_capacity(buffer_size);
        buffer.resize(buffer_size, ' ');

        // 初始化环境变量
        let mut environment = std::collections::HashMap::new();
        environment.insert("HOME".to_string(), "/".to_string());
        environment.insert("PATH".to_string(), "/bin:/usr/bin".to_string());
        environment.insert("SHELL".to_string(), "/bin/sh".to_string());

        Self {
            width,
            height,
            cursor_x: 0,
            cursor_y: 0,
            buffer,
            environment,
            dirty_regions: Vec::new(),
        }
    }

    /// 重置终端状态
    pub fn reset(&mut self) {
        self.cursor_x = 0;
        self.cursor_y = 0;
        // 填充空格到整个缓冲区
        self.buffer.fill(' ');
        // 清空脏区域
        self.dirty_regions.clear();
        // 添加整个屏幕为脏区域
        self.dirty_regions.push((0, 0, self.width - 1, self.height - 1));
    }

    /// 写入字符到终端缓冲区
    pub fn write_char(&mut self, ch: char) {
        // 快速路径：检查光标是否在有效范围内
        let (cursor_y, cursor_x) = (self.cursor_y, self.cursor_x);
        if cursor_y < self.height && cursor_x < self.width {
            // 计算索引并写入字符
            let index = (cursor_y * self.width + cursor_x) as usize;
            self.buffer[index] = ch;
            
            // 添加脏区域标记
            self.dirty_regions.push((cursor_x, cursor_y, cursor_x, cursor_y));
            
            // 更新光标位置
            let new_x = cursor_x + 1;
            if new_x >= self.width {
                // 换行处理
                self.cursor_x = 0;
                let new_y = cursor_y + 1;
                if new_y >= self.height {
                    // 滚动缓冲区
                    self.cursor_y = self.height - 1;
                    // 移除第一行，添加新的空行
                    self.buffer.drain(0..self.width as usize);
                    self.buffer.extend(vec![' '; self.width as usize]);
                    // 添加整个屏幕为脏区域
                    self.dirty_regions.push((0, 0, self.width - 1, self.height - 1));
                } else {
                    self.cursor_y = new_y;
                }
            } else {
                self.cursor_x = new_x;
            }
        }
    }

    /// 写入字符串到终端缓冲区
    pub fn write_string(&mut self, s: &str) {
        // 快速路径：如果字符串为空，直接返回
        if s.is_empty() {
            return;
        }

        // 记录起始位置
        let start_y = self.cursor_y;
        let start_x = self.cursor_x;

        // 直接处理字符串，减少函数调用开销
        for ch in s.chars() {
            // 内联 write_char 的逻辑，避免函数调用
            let (cursor_y, cursor_x) = (self.cursor_y, self.cursor_x);
            if cursor_y < self.height && cursor_x < self.width {
                // 计算索引并写入字符
                let index = (cursor_y * self.width + cursor_x) as usize;
                self.buffer[index] = ch;
                
                // 更新光标位置
                let new_x = cursor_x + 1;
                if new_x >= self.width {
                    // 换行处理
                    self.cursor_x = 0;
                    let new_y = cursor_y + 1;
                    if new_y >= self.height {
                        // 滚动缓冲区
                        self.cursor_y = self.height - 1;
                        // 移除第一行，添加新的空行
                        self.buffer.drain(0..self.width as usize);
                        self.buffer.extend(vec![' '; self.width as usize]);
                        // 添加整个屏幕为脏区域
                        self.dirty_regions.push((0, 0, self.width - 1, self.height - 1));
                    } else {
                        self.cursor_y = new_y;
                    }
                } else {
                    self.cursor_x = new_x;
                }
            }
        }

        // 记录结束位置
        let end_y = self.cursor_y;
        let end_x = if self.cursor_x > 0 { self.cursor_x - 1 } else { self.width - 1 };

        // 添加脏区域标记
        self.dirty_regions.push((start_x, start_y, end_x, end_y));
    }

    /// 设置终端大小
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        
        // 计算新的缓冲区大小
        let new_buffer_size = (width * height) as usize;
        let mut new_buffer = Vec::with_capacity(new_buffer_size);
        
        // 复制现有内容到新缓冲区
        for y in 0..height {
            for x in 0..width {
                if y < self.height && x < self.width {
                    // 计算旧缓冲区的索引
                    let old_index = (y * self.width + x) as usize;
                    if old_index < self.buffer.len() {
                        new_buffer.push(self.buffer[old_index]);
                    } else {
                        new_buffer.push(' ');
                    }
                } else {
                    new_buffer.push(' ');
                }
            }
        }
        
        self.buffer = new_buffer;
    }

    /// 获取终端内容
    pub fn get_content(&self) -> String {
        // 预计算总长度，减少内存分配
        let total_len = (self.width * self.height) as usize + self.height as usize; // +1 for each newline

        // 使用 String::with_capacity 预分配内存
        let mut result = String::with_capacity(total_len);

        // 一次性构建字符串，减少字符串拼接操作
        for y in 0..self.height {
            if y > 0 {
                result.push('\n');
            }
            for x in 0..self.width {
                let index = (y * self.width + x) as usize;
                if index < self.buffer.len() {
                    result.push(self.buffer[index]);
                } else {
                    result.push(' ');
                }
            }
        }

        result
    }
}

/// 终端核心结构
pub struct TerminalCore {
    /// 终端状态
    pub state: TerminalState,
    /// 内置命令列表
    pub builtin_commands: Vec<String>,
    /// 命令处理函数哈希表
    pub command_handlers: std::collections::HashMap<String, fn(&mut TerminalState, &str) -> String>,
}

// 命令处理函数
fn handle_clear(state: &mut TerminalState, _args: &str) -> String {
    state.reset();
    "".to_string()
}

fn handle_pwd(state: &mut TerminalState, _args: &str) -> String {
    state.environment.get("HOME").unwrap_or(&"/".to_string()).to_string()
}

fn handle_echo(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        parts[1..].join(" ")
    } else {
        "".to_string()
    }
}

fn handle_env(state: &mut TerminalState, _args: &str) -> String {
    state
        .environment
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<String>>()
        .join("\n")
}

fn handle_ls(_state: &mut TerminalState, _args: &str) -> String {
    "total 8\n-rw-r--r-- 1 user user  123 Apr  1 21:00 file1.txt\n-rw-r--r-- 1 user user  456 Apr  1 21:01 file2.txt\ndrwxr-xr-x 2 user user 4096 Apr  1 21:02 directory".to_string()
}

fn handle_cd(state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let path = parts[1];
        state.environment.insert("PWD".to_string(), path.to_string());
        format!("Changed directory to {}", path)
    } else {
        "Usage: cd <directory>".to_string()
    }
}

fn handle_mkdir(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let dir = parts[1];
        format!("Created directory: {}", dir)
    } else {
        "Usage: mkdir <directory>".to_string()
    }
}

fn handle_rmdir(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let dir = parts[1];
        format!("Removed directory: {}", dir)
    } else {
        "Usage: rmdir <directory>".to_string()
    }
}

fn handle_rm(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let file = parts[1];
        format!("Removed file: {}", file)
    } else {
        "Usage: rm <file>".to_string()
    }
}

fn handle_cp(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 2 {
        let src = parts[1];
        let dest = parts[2];
        format!("Copied {} to {}", src, dest)
    } else {
        "Usage: cp <source> <destination>".to_string()
    }
}

fn handle_mv(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 2 {
        let src = parts[1];
        let dest = parts[2];
        format!("Moved {} to {}", src, dest)
    } else {
        "Usage: mv <source> <destination>".to_string()
    }
}

fn handle_cat(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let file = parts[1];
        format!("Content of {}:\nHello, world!\nThis is a test file.", file)
    } else {
        "Usage: cat <file>".to_string()
    }
}

fn handle_grep(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 2 {
        let pattern = parts[1];
        let file = parts[2];
        format!("Grep results for '{}' in {}:\nLine 1: This line contains {}\nLine 3: Another line with {}", pattern, file, pattern, pattern)
    } else {
        "Usage: grep <pattern> <file>".to_string()
    }
}

fn handle_find(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 1 {
        let path = parts[1];
        format!("Find results in {}:\n{}/file1.txt\n{}/file2.txt\n{}/directory", path, path, path, path)
    } else {
        "Usage: find <path>".to_string()
    }
}

fn handle_chmod(_state: &mut TerminalState, args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() > 2 {
        let mode = parts[1];
        let file = parts[2];
        format!("Changed permissions of {} to {}", file, mode)
    } else {
        "Usage: chmod <mode> <file>".to_string()
    }
}

fn handle_default(_state: &mut TerminalState, command: &str) -> String {
    format!("Command not found: {}", command)
}

impl TerminalCore {
    /// 创建新的终端核心
    pub fn new(width: u32, height: u32) -> Self {
        // 初始化内置命令列表
        let builtin_commands = vec![
            "clear".to_string(),
            "pwd".to_string(),
            "echo".to_string(),
            "env".to_string(),
            "ls".to_string(),
            "cd".to_string(),
            "mkdir".to_string(),
            "rmdir".to_string(),
            "rm".to_string(),
            "cp".to_string(),
            "mv".to_string(),
            "cat".to_string(),
            "grep".to_string(),
            "find".to_string(),
            "chmod".to_string(),
            "chown".to_string(),
            "ps".to_string(),
            "kill".to_string(),
            "top".to_string(),
            "df".to_string(),
            "du".to_string(),
        ];

        // 初始化命令处理函数哈希表
        let mut command_handlers = std::collections::HashMap::new();
        command_handlers.insert("clear".to_string(), handle_clear as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("pwd".to_string(), handle_pwd as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("echo".to_string(), handle_echo as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("env".to_string(), handle_env as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("ls".to_string(), handle_ls as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("cd".to_string(), handle_cd as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("mkdir".to_string(), handle_mkdir as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("rmdir".to_string(), handle_rmdir as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("rm".to_string(), handle_rm as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("cp".to_string(), handle_cp as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("mv".to_string(), handle_mv as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("cat".to_string(), handle_cat as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("grep".to_string(), handle_grep as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("find".to_string(), handle_find as fn(&mut TerminalState, &str) -> String);
        command_handlers.insert("chmod".to_string(), handle_chmod as fn(&mut TerminalState, &str) -> String);

        Self {
            state: TerminalState::new(width, height),
            builtin_commands,
            command_handlers,
        }
    }

    /// 执行命令
    pub fn execute_command(&mut self, command: &str) -> String {
        let trimmed_command = command.trim();
        let command_name = trimmed_command.split_whitespace().next().unwrap_or("");

        // 使用哈希表查找命令处理函数，提高执行速度
        if let Some(handler) = self.command_handlers.get(command_name) {
            handler(&mut self.state, trimmed_command)
        } else {
            handle_default(&mut self.state, command_name)
        }
    }

    /// 处理 ANSI 转义序列
    pub fn handle_ansi(&mut self, _sequence: &str) {
        // 简单的 ANSI 转义序列处理
        // 这里将在 ansi 模块中实现更详细的处理
    }

    /// 命令自动补全
    pub fn autocomplete_command(&self, prefix: &str) -> Vec<String> {
        if prefix.is_empty() {
            return Vec::new();
        }

        self.builtin_commands
            .iter()
            .filter(|cmd| cmd.starts_with(prefix))
            .map(|cmd| cmd.to_string())
            .collect()
    }
}
