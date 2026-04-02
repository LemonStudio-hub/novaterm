//! ANSI 转义序列解析器
//! 负责解析和处理 ANSI 转义序列

use crate::core::TerminalState;

/// ANSI 转义序列类型
#[derive(Debug)]
enum AnsiSequence {
    /// 光标移动
    CursorMove(u32, u32),
    /// 光标上移
    CursorUp(u32),
    /// 光标下移
    CursorDown(u32),
    /// 光标左移
    CursorLeft(u32),
    /// 光标右移
    CursorRight(u32),
    /// 清除屏幕
    ClearScreen,
    /// 清除行
    ClearLine,
    /// 设置颜色
    SetColor(u8, u8, u8),
    /// 重置颜色
    ResetColor,
    /// 其他序列
    Other(Vec<u8>),
}

/// ANSI 解析器状态
#[derive(Debug)]
enum ParseState {
    /// 正常状态
    Normal,
    /// 转义序列开始
    Escape,
    /// 转义序列参数
    Parameter(Vec<u8>),
    /// 转义序列命令
    Command(u8, Vec<u8>),
}

/// ANSI 解析器
pub struct AnsiParser {
    state: ParseState,
}

impl AnsiParser {
    /// 创建新的 ANSI 解析器
    pub fn new() -> Self {
        Self {
            state: ParseState::Normal,
        }
    }

    /// 解析字节流
    pub fn parse(&mut self, data: &[u8], terminal: &mut TerminalState) {
        // 快速路径：如果数据中不包含 ESC 字符，直接写入所有字符
        if !data.contains(&0x1b) {
            // 批量写入，减少函数调用开销
            let s = String::from_utf8_lossy(data);
            terminal.write_string(&s);
            return;
        }

        // 正常解析
        for &byte in data {
            self.parse_byte(byte, terminal);
        }
    }

    /// 解析单个字节
    fn parse_byte(&mut self, byte: u8, terminal: &mut TerminalState) {
        match self.state {
            ParseState::Normal => {
                if byte == 0x1b { // ESC 字符
                    self.state = ParseState::Escape;
                } else {
                    // 普通字符，直接写入终端
                    // 优化：对于 ASCII 字符，直接转换，避免使用 char::from_u32
                    let ch = byte as char;
                    terminal.write_char(ch);
                }
            }
            ParseState::Escape => {
                if byte == b'[' { // CSI 序列
                    self.state = ParseState::Parameter(Vec::new());
                } else {
                    // 其他转义序列
                    self.state = ParseState::Normal;
                }
            }
            ParseState::Parameter(ref mut params) => {
                if byte >= b'0' && byte <= b'9' {
                    params.push(byte);
                } else if byte == b';' {
                    params.push(byte);
                } else {
                    // 命令字符
                    let params_clone = params.clone();
                    self.process_command(byte, &params_clone, terminal);
                    self.state = ParseState::Normal;
                }
            }
            ParseState::Command(_, _) => {
                // 命令处理完成，恢复到正常状态
                self.state = ParseState::Normal;
            }
        }
    }

    /// 处理 ANSI 命令
    fn process_command(&mut self, command: u8, params: &Vec<u8>, terminal: &mut TerminalState) {
        let params_str = String::from_utf8_lossy(params);
        let param_values: Vec<u32> = params_str
            .split(';')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap_or(0))
            .collect();

        match command {
            b'A' => { // 光标上移
                let n = param_values.get(0).unwrap_or(&1);
                terminal.cursor_y = terminal.cursor_y.saturating_sub(*n);
            }
            b'B' => { // 光标下移
                let n = param_values.get(0).unwrap_or(&1);
                terminal.cursor_y = std::cmp::min(terminal.cursor_y + n, terminal.height - 1);
            }
            b'C' => { // 光标右移
                let n = param_values.get(0).unwrap_or(&1);
                terminal.cursor_x = std::cmp::min(terminal.cursor_x + n, terminal.width - 1);
            }
            b'D' => { // 光标左移
                let n = param_values.get(0).unwrap_or(&1);
                terminal.cursor_x = terminal.cursor_x.saturating_sub(*n);
            }
            b'H' | b'f' => { // 光标定位
                if param_values.len() >= 2 {
                    let y = param_values[0].saturating_sub(1);
                    let x = param_values[1].saturating_sub(1);
                    terminal.cursor_y = std::cmp::min(y, terminal.height - 1);
                    terminal.cursor_x = std::cmp::min(x, terminal.width - 1);
                }
            }
            b'J' => { // 清除屏幕
                match param_values.get(0).unwrap_or(&0) {
                    0 => { // 清除从光标到屏幕结束
                        for y in terminal.cursor_y..terminal.height {
                            for x in terminal.cursor_x..terminal.width {
                                let index = (y * terminal.width + x) as usize;
                                if index < terminal.buffer.len() {
                                    terminal.buffer[index] = ' ';
                                }
                            }
                        }
                    }
                    1 => { // 清除从屏幕开始到光标
                        for y in 0..=terminal.cursor_y {
                            for x in 0..=terminal.cursor_x {
                                let index = (y * terminal.width + x) as usize;
                                if index < terminal.buffer.len() {
                                    terminal.buffer[index] = ' ';
                                }
                            }
                        }
                    }
                    2 => { // 清除整个屏幕
                        terminal.reset();
                    }
                    _ => {}
                }
            }
            b'K' => { // 清除行
                match param_values.get(0).unwrap_or(&0) {
                    0 => { // 清除从光标到行结束
                        for x in terminal.cursor_x..terminal.width {
                            let index = (terminal.cursor_y * terminal.width + x) as usize;
                            if index < terminal.buffer.len() {
                                terminal.buffer[index] = ' ';
                            }
                        }
                    }
                    1 => { // 清除从行开始到光标
                        for x in 0..=terminal.cursor_x {
                            let index = (terminal.cursor_y * terminal.width + x) as usize;
                            if index < terminal.buffer.len() {
                                terminal.buffer[index] = ' ';
                            }
                        }
                    }
                    2 => { // 清除整行
                        for x in 0..terminal.width {
                            let index = (terminal.cursor_y * terminal.width + x) as usize;
                            if index < terminal.buffer.len() {
                                terminal.buffer[index] = ' ';
                            }
                        }
                    }
                    _ => {}
                }
            }
            b'm' => { // 设置颜色
                // 简单的颜色处理
                // 这里只处理基本的颜色设置
            }
            _ => {}
        }
    }
}
